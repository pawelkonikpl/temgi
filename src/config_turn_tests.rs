//! T1, T3, T4 and T5 of `.github/task/turn.md`.

use std::collections::HashMap;

use super::*;

const SECRET: &str = "0123456789abcdef0123456789abcdef";

fn load(vars: &[(&str, &str)]) -> anyhow::Result<Option<TurnConfig>> {
    let map: HashMap<String, String> = vars
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    TurnConfig::from_lookup(|name| map.get(name).cloned())
}

fn with(extra: &[(&str, &str)]) -> anyhow::Result<Option<TurnConfig>> {
    let mut vars = vec![("TURN_SECRET", SECRET), ("TURN_PUBLIC_IP", "203.0.113.7")];
    vars.extend_from_slice(extra);
    load(&vars)
}

fn error_of(result: anyhow::Result<Option<TurnConfig>>) -> String {
    result.expect_err("must fail").to_string()
}

#[test]
fn without_secret_and_ip_turn_is_off() {
    assert!(load(&[]).unwrap().is_none());
}

#[test]
fn defaults() {
    let c = with(&[]).unwrap().unwrap();
    assert_eq!(c.server.port, 3478);
    assert_eq!(c.server.relay_ports, (49160, 49200));
    assert_eq!(c.server.realm, "temgi");
    assert_eq!(c.ttl, Duration::from_secs(3600));
    assert_eq!(c.urls, vec!["turn:203.0.113.7:3478?transport=udp"]);
}

#[test]
fn turn_urls_override_the_derived_url() {
    let c = with(&[(
        "TURN_URLS",
        "turn:turn.example.com:3478, turns:turn.example.com:5349",
    )]);
    assert_eq!(
        c.unwrap().unwrap().urls,
        vec!["turn:turn.example.com:3478", "turns:turn.example.com:5349"]
    );
}

#[test]
fn one_of_the_two_required_variables_is_an_error() {
    assert!(error_of(load(&[("TURN_SECRET", SECRET)])).contains("TURN_PUBLIC_IP"));
    assert!(error_of(load(&[("TURN_PUBLIC_IP", "203.0.113.7")])).contains("TURN_SECRET"));
}

#[test]
fn short_secret_or_bad_ip_is_an_error() {
    let short = load(&[
        ("TURN_SECRET", "too-short"),
        ("TURN_PUBLIC_IP", "203.0.113.7"),
    ]);
    assert!(error_of(short).contains("at least 32"));
    let bad_ip = load(&[("TURN_SECRET", SECRET), ("TURN_PUBLIC_IP", "vps.example")]);
    assert!(error_of(bad_ip).contains("TURN_PUBLIC_IP"));
    let v6 = load(&[("TURN_SECRET", SECRET), ("TURN_PUBLIC_IP", "2001:db8::1")]);
    assert!(error_of(v6).contains("IPv4"));
}

#[test]
fn ttl_outside_60_to_86400_is_an_error() {
    for ttl in ["0", "59", "86401", "abc", "-5"] {
        assert!(
            error_of(with(&[("TURN_TTL", ttl)])).contains("TURN_TTL"),
            "{ttl}"
        );
    }
}

#[test]
fn ttl_bounds_are_accepted() {
    for (ttl, secs) in [("60", 60), ("86400", 86_400)] {
        assert_eq!(
            with(&[("TURN_TTL", ttl)]).unwrap().unwrap().ttl,
            Duration::from_secs(secs)
        );
    }
}

#[test]
fn bad_relay_ranges_are_errors() {
    for range in [
        "5000-4000",
        "1-70000",
        "40000-41000",
        "0-10",
        "49160",
        "a-b",
    ] {
        assert!(
            error_of(with(&[("TURN_RELAY_PORTS", range)])).contains("TURN_RELAY_PORTS"),
            "{range}"
        );
    }
}

#[test]
fn relay_range_edges() {
    let one = with(&[("TURN_RELAY_PORTS", "50000-50000")])
        .unwrap()
        .unwrap();
    assert_eq!(one.server.relay_ports, (50000, 50000));
    let max = with(&[("TURN_RELAY_PORTS", "40000-40999")])
        .unwrap()
        .unwrap();
    assert_eq!(max.server.relay_ports, (40000, 40999));
}

#[test]
fn bad_port_is_an_error() {
    for port in ["0", "70000", "x"] {
        assert!(
            error_of(with(&[("TURN_PORT", port)])).contains("TURN_PORT"),
            "{port}"
        );
    }
}
