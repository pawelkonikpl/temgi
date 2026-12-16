//! Embedded TURN server and `/call-config` credentials (`.github/task/turn.md`, T1-T12).

mod common;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use chrono::Utc;
use common::TestApp;
use hmac::{Hmac, KeyInit, Mac};
use reqwest::StatusCode;
use serde_json::Value;
use sha1::Sha1;
use sqlx::PgPool;
use temgi::domain::{Clock, SystemClock};
use temgi::infra::turn::{
    ConfiguredIce, PeerPolicy, TurnIssuer, TurnSecret, TurnServer, TurnServerSettings,
};
use tokio::net::UdpSocket;
use tokio::time::timeout;
use turn::client::{Client, ClientConfig};
use webrtc_util::Conn;

const SECRET: &str = "test-secret-0123456789abcdef-0123456789";
const REALM: &str = "temgi";

fn clock() -> Arc<dyn Clock> {
    Arc::new(SystemClock)
}

fn turn_ice(urls: &str) -> ConfiguredIce {
    ConfiguredIce {
        stun: vec!["stun:stun.example:3478".into()],
        turn: Some(TurnIssuer {
            secret: TurnSecret::new(SECRET),
            urls: vec![urls.into()],
            ttl: Duration::from_secs(3600),
            clock: clock(),
        }),
    }
}

async fn start_server(policy: PeerPolicy) -> TurnServer {
    let settings = TurnServerSettings {
        secret: TurnSecret::new(SECRET),
        public_ip: "127.0.0.1".parse().unwrap(),
        bind_ip: "127.0.0.1".parse().unwrap(),
        port: 0,
        relay_ports: (50000, 50999),
        realm: REALM.into(),
    };
    TurnServer::start(settings, policy, clock()).await.unwrap()
}

/// Username and credential of the TURN entry of `/call-config`.
async fn credentials(app: &TestApp) -> (String, String) {
    let reply = app.get("/call-config").await;
    assert_eq!(reply.status, StatusCode::OK);
    let turn = &reply.body["ice_servers"][1];
    let field = |name: &str| turn[name].as_str().unwrap().to_string();
    (field("username"), field("credential"))
}

fn independent_hmac(username: &str) -> String {
    let mut mac = Hmac::<Sha1>::new_from_slice(SECRET.as_bytes()).unwrap();
    mac.update(username.as_bytes());
    BASE64_STANDARD.encode(mac.finalize().into_bytes())
}

async fn client(server: SocketAddr, username: &str, password: &str) -> Client {
    let conn = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let client = Client::new(ClientConfig {
        stun_serv_addr: server.to_string(),
        turn_serv_addr: server.to_string(),
        username: username.into(),
        password: password.into(),
        realm: REALM.into(),
        software: String::new(),
        rto_in_ms: 0,
        conn: Arc::new(conn),
        vnet: None,
    })
    .await
    .unwrap();
    client.listen().await.unwrap();
    client
}

/// T1: without TURN only STUN is offered.
#[sqlx::test]
async fn without_turn_call_config_offers_stun_only(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = app.get("/call-config").await.body;
    let servers = body["ice_servers"].as_array().unwrap();
    assert_eq!(servers.len(), 1);
    assert_eq!(
        servers[0],
        serde_json::json!({ "urls": ["stun:stun.example:3478"] })
    );
}

/// T2 and T7: `<expiry>:<user id>` and an HMAC computed independently.
#[sqlx::test]
async fn call_config_issues_per_user_turn_credentials(pool: PgPool) {
    let app = common::spawn_with_ice(pool, turn_ice("turn:203.0.113.7:3478?transport=udp")).await;
    let body: Value = app.get("/call-config").await.body;
    assert_eq!(
        body["ice_servers"][1]["urls"][0],
        "turn:203.0.113.7:3478?transport=udp"
    );
    let (username, credential) = credentials(&app).await;
    let (expiry, user) = username.split_once(':').unwrap();
    let expected = Utc::now().timestamp() + 3600;
    assert!(
        (expiry.parse::<i64>().unwrap() - expected).abs() <= 5,
        "{username}"
    );
    assert_eq!(user, "ala-id");
    assert_eq!(credential, independent_hmac(&username));

    let (bartek, _) = credentials(&app.as_user(Some("bartek"))).await;
    assert!(bartek.ends_with(":bartek-id"), "{bartek}");
}

/// T6: no credentials without a signed-in user.
#[sqlx::test]
async fn anonymous_users_get_no_credentials(pool: PgPool) {
    let app = common::spawn_with_ice(pool, turn_ice("turn:203.0.113.7:3478")).await;
    let reply = app.as_user(None).get("/call-config").await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert!(!reply.body.to_string().contains("credential"));
}

/// T8: credentials from `/call-config` allocate a relay that carries packets both ways.
#[sqlx::test]
async fn a_relay_carries_packets_both_ways(pool: PgPool) {
    let server = start_server(PeerPolicy::AllowAllForTests).await;
    let app = common::spawn_with_ice(pool, turn_ice("turn:127.0.0.1")).await;
    let (username, credential) = credentials(&app).await;
    let client = client(server.local_addr(), &username, &credential).await;
    let relay = client.allocate().await.expect("allocation");
    let relay_addr = relay.local_addr().unwrap();

    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    relay
        .send_to(b"ping", peer.local_addr().unwrap())
        .await
        .unwrap();
    let mut buf = [0u8; 64];
    let (n, from) = timeout(Duration::from_secs(5), peer.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&buf[..n], b"ping");
    assert_eq!(from.port(), relay_addr.port());

    peer.send_to(b"pong", relay_addr).await.unwrap();
    let (n, _) = timeout(Duration::from_secs(5), relay.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&buf[..n], b"pong");
    client.close().await.unwrap();
    server.close().await;
}

/// T9: expired, forged and malformed credentials allocate nothing.
#[tokio::test]
async fn bad_credentials_are_refused() {
    let server = start_server(PeerPolicy::AllowAllForTests).await;
    let past = format!("{}:ala-id", Utc::now().timestamp() - 10);
    let future = format!("{}:ala-id", Utc::now().timestamp() + 600);
    let cases = [
        (past.clone(), independent_hmac(&past)),
        (future.clone(), "forged-password".to_string()),
        ("ala-id".to_string(), independent_hmac("ala-id")),
    ];
    for (username, password) in cases {
        let client = client(server.local_addr(), &username, &password).await;
        let result = timeout(Duration::from_secs(10), client.allocate())
            .await
            .unwrap();
        assert!(result.is_err(), "{username} must be refused");
        client.close().await.unwrap();
    }
    server.close().await;
}

/// T10: with the production policy the relay neither reaches nor hears internal peers.
#[sqlx::test]
async fn internal_peers_are_denied(pool: PgPool) {
    let policy = PeerPolicy::PublicOnly {
        server_ip: "203.0.113.7".parse().unwrap(),
        relay_ports: (50000, 50999),
    };
    let server = start_server(policy).await;
    let app = common::spawn_with_ice(pool, turn_ice("turn:127.0.0.1")).await;
    let (username, credential) = credentials(&app).await;
    let client = client(server.local_addr(), &username, &credential).await;
    let relay = client.allocate().await.expect("allocation");

    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    relay
        .send_to(b"to-postgres", peer.local_addr().unwrap())
        .await
        .unwrap();
    let mut buf = [0u8; 64];
    let outbound = timeout(Duration::from_secs(1), peer.recv_from(&mut buf)).await;
    assert!(
        outbound.is_err(),
        "a loopback peer must not receive relayed data"
    );

    peer.send_to(b"from-inside", relay.local_addr().unwrap())
        .await
        .unwrap();
    let inbound = timeout(Duration::from_secs(1), relay.recv_from(&mut buf)).await;
    assert!(
        inbound.is_err(),
        "a loopback peer must not reach the client"
    );
    client.close().await.unwrap();
    server.close().await;
}

const RELAY_PORTS: (u16, u16) = (50000, 50999);

/// A local UDP socket whose port is outside `range`: an ephemeral port may land inside the relay
/// range, where the policy rightly allows traffic, which would make the "stays closed" check flaky.
async fn bind_outside(range: (u16, u16)) -> UdpSocket {
    loop {
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let port = socket.local_addr().unwrap().port();
        if port < range.0 || port > range.1 {
            return socket;
        }
    }
}

/// Two people who both go through TURN: each relay sends to the other's relayed address on
/// this same server, which the production policy allows (only on relay ports).
#[sqlx::test]
async fn relay_to_relay_on_the_same_server_is_allowed(pool: PgPool) {
    let policy = PeerPolicy::PublicOnly {
        server_ip: "127.0.0.1".parse().unwrap(),
        relay_ports: RELAY_PORTS,
    };
    let server = start_server(policy).await;
    let app = common::spawn_with_ice(pool, turn_ice("turn:127.0.0.1")).await;
    let (user_a, pass_a) = credentials(&app).await;
    let (user_b, pass_b) = credentials(&app.as_user(Some("bartek"))).await;
    let (a, b) = (
        client(server.local_addr(), &user_a, &pass_a).await,
        client(server.local_addr(), &user_b, &pass_b).await,
    );
    let (relay_a, relay_b) = (a.allocate().await.unwrap(), b.allocate().await.unwrap());
    let addr_a = relay_a.local_addr().unwrap();
    let addr_b = relay_b.local_addr().unwrap();
    // Each side permits the other before data flows, as browsers do with ICE checks.
    relay_b.send_to(b"hello-a", addr_a).await.unwrap();
    relay_a.send_to(b"hello-b", addr_b).await.unwrap();
    let mut buf = [0u8; 64];
    let (n, from) = timeout(Duration::from_secs(5), relay_b.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!((&buf[..n], from.port()), (&b"hello-b"[..], addr_a.port()));

    let other = bind_outside(RELAY_PORTS).await;
    relay_a
        .send_to(b"to-a-local-service", other.local_addr().unwrap())
        .await
        .unwrap();
    let denied = timeout(Duration::from_secs(1), other.recv_from(&mut buf)).await;
    assert!(
        denied.is_err(),
        "the server's own IP outside the relay ports stays closed"
    );
    a.close().await.unwrap();
    b.close().await.unwrap();
    server.close().await;
}

/// T12: a taken port is a readable error, not a panic.
#[tokio::test]
async fn a_taken_port_is_a_readable_error() {
    let taken = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let settings = TurnServerSettings {
        secret: TurnSecret::new(SECRET),
        public_ip: "127.0.0.1".parse().unwrap(),
        bind_ip: "127.0.0.1".parse().unwrap(),
        port: taken.local_addr().unwrap().port(),
        relay_ports: (50000, 50999),
        realm: REALM.into(),
    };
    let err = TurnServer::start(settings, PeerPolicy::AllowAllForTests, clock())
        .await
        .err()
        .expect("must fail");
    assert!(
        err.to_string().contains("TURN cannot listen on UDP"),
        "{err}"
    );
}
