//! The TURN server (UDP) running inside the Temgi process.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use tokio::net::UdpSocket;
use turn::relay::relay_range::RelayAddressGeneratorRanges;
use turn::server::Server;
use turn::server::config::{ConnConfig, ServerConfig};
use webrtc_util::vnet::net::Net;

use super::auth::EphemeralAuth;
use super::credentials::TurnSecret;
use super::peer_filter::{FilteredRelay, PeerPolicy};
use crate::domain::Clock;

/// Where and how the TURN server listens.
#[derive(Debug, Clone)]
pub struct TurnServerSettings {
    pub secret: TurnSecret,
    /// Announced to browsers as the relay address.
    pub public_ip: IpAddr,
    /// Local address the listener and relays bind to (`0.0.0.0` in production).
    pub bind_ip: IpAddr,
    /// UDP port of the listener; 0 picks a free one (tests).
    pub port: u16,
    /// Inclusive range of relay ports.
    pub relay_ports: (u16, u16),
    pub realm: String,
}

pub struct TurnServer {
    server: Server,
    addr: SocketAddr,
}

impl TurnServer {
    /// Binds the UDP listener and starts serving; fails with a readable error when the port
    /// is taken.
    pub async fn start(
        settings: TurnServerSettings,
        policy: PeerPolicy,
        clock: Arc<dyn Clock>,
    ) -> anyhow::Result<Self> {
        let socket = UdpSocket::bind((settings.bind_ip, settings.port))
            .await
            .with_context(|| {
                format!(
                    "TURN cannot listen on UDP {}:{}",
                    settings.bind_ip, settings.port
                )
            })?;
        let addr = socket.local_addr()?;
        let (min_port, max_port) = settings.relay_ports;
        let relay = RelayAddressGeneratorRanges {
            relay_address: settings.public_ip,
            min_port,
            max_port,
            max_retries: 0,
            address: settings.bind_ip.to_string(),
            net: Arc::new(Net::new(None)),
        };
        let server = Server::new(ServerConfig {
            conn_configs: vec![ConnConfig {
                conn: Arc::new(socket),
                relay_addr_generator: Box::new(FilteredRelay {
                    inner: relay,
                    policy,
                }),
            }],
            realm: settings.realm.clone(),
            auth_handler: Arc::new(EphemeralAuth {
                secret: settings.secret,
                clock,
            }),
            channel_bind_timeout: Duration::from_secs(600),
            alloc_close_notify: None,
        })
        .await
        .context("TURN server did not start")?;
        tracing::info!(%addr, min_port, max_port, realm = settings.realm, "TURN listening (UDP)");
        Ok(Self { server, addr })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Closes the listener and every allocation.
    pub async fn close(&self) {
        if let Err(e) = self.server.close().await {
            tracing::warn!(error = %e, "TURN server did not close cleanly");
        }
    }
}
