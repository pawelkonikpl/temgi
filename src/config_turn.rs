//! TURN settings (`TURN_*`). TURN is on only when both `TURN_SECRET` and `TURN_PUBLIC_IP`
//! are set; every other variable has a default. Bad values stop the server at start.

use std::net::IpAddr;
use std::time::Duration;

use anyhow::{Context, bail};

use crate::infra::turn::{TurnSecret, TurnServerSettings};

const MIN_SECRET_CHARS: usize = 32;
const DEFAULT_PORT: u16 = 3478;
const DEFAULT_RELAY_PORTS: (u16, u16) = (49160, 49200);
const MAX_RELAY_PORTS: u32 = 1000;
const DEFAULT_TTL_SECS: u64 = 3600;
const TTL_SECS: std::ops::RangeInclusive<u64> = 60..=86_400;

#[derive(Debug, Clone)]
pub struct TurnConfig {
    pub server: TurnServerSettings,
    pub ttl: Duration,
    /// URLs handed to browsers.
    pub urls: Vec<String>,
}

impl TurnConfig {
    pub fn from_env() -> anyhow::Result<Option<Self>> {
        Self::from_lookup(|name| {
            std::env::var(name)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        })
    }

    /// `from_env` over any variable source, so it can be tested without the process env.
    pub fn from_lookup(var: impl Fn(&str) -> Option<String>) -> anyhow::Result<Option<Self>> {
        let (secret, public_ip) = match (var("TURN_SECRET"), var("TURN_PUBLIC_IP")) {
            (None, None) => return Ok(None),
            (Some(_), None) => bail!("TURN_PUBLIC_IP must be set when TURN_SECRET is set"),
            (None, Some(_)) => bail!("TURN_SECRET must be set when TURN_PUBLIC_IP is set"),
            (Some(s), Some(ip)) => (s, ip),
        };
        if secret.chars().count() < MIN_SECRET_CHARS {
            bail!("TURN_SECRET must have at least {MIN_SECRET_CHARS} characters");
        }
        let public_ip: IpAddr = public_ip
            .parse()
            .with_context(|| format!("TURN_PUBLIC_IP is not an IP address: {public_ip:?}"))?;
        if !public_ip.is_ipv4() {
            bail!("TURN_PUBLIC_IP must be an IPv4 address (IPv6 relays are not supported)");
        }
        let port = match var("TURN_PORT") {
            None => DEFAULT_PORT,
            Some(p) => p
                .parse()
                .ok()
                .filter(|p| *p > 0)
                .with_context(|| format!("TURN_PORT must be 1-65535, not {p:?}"))?,
        };
        let relay_ports = match var("TURN_RELAY_PORTS") {
            None => DEFAULT_RELAY_PORTS,
            Some(r) => parse_range(&r)?,
        };
        let ttl = match var("TURN_TTL") {
            None => DEFAULT_TTL_SECS,
            Some(t) => t
                .parse()
                .ok()
                .filter(|t| TTL_SECS.contains(t))
                .with_context(|| format!("TURN_TTL must be 60-86400 seconds, not {t:?}"))?,
        };
        let urls = match var("TURN_URLS") {
            Some(list) => list
                .split(',')
                .map(|u| u.trim().to_string())
                .filter(|u| !u.is_empty())
                .collect(),
            None => vec![format!("turn:{public_ip}:{port}?transport=udp")],
        };
        Ok(Some(Self {
            server: TurnServerSettings {
                secret: TurnSecret::new(&secret),
                public_ip,
                bind_ip: IpAddr::from([0, 0, 0, 0]),
                port,
                relay_ports,
                realm: var("TURN_REALM").unwrap_or_else(|| "temgi".into()),
            },
            ttl: Duration::from_secs(ttl),
            urls,
        }))
    }
}

/// `"49160-49200"`: both ends 1-65535, start ≤ end, at most 1000 ports.
fn parse_range(value: &str) -> anyhow::Result<(u16, u16)> {
    let bad = || {
        format!(
            "TURN_RELAY_PORTS must look like 49160-49200 (at most {MAX_RELAY_PORTS} ports), not {value:?}"
        )
    };
    let (a, b) = value.split_once('-').with_context(bad)?;
    let a: u16 = a.trim().parse().ok().filter(|p| *p > 0).with_context(bad)?;
    let b: u16 = b.trim().parse().ok().filter(|p| *p > 0).with_context(bad)?;
    if a > b || u32::from(b - a) + 1 > MAX_RELAY_PORTS {
        bail!(bad());
    }
    Ok((a, b))
}

#[cfg(test)]
#[path = "config_turn_tests.rs"]
mod tests;
