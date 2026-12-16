//! Keeps the TURN relay away from internal networks: relayed sockets drop traffic to and
//! from loopback, private, link-local, multicast and unspecified addresses and the server's
//! own public IP, so TURN cannot reach Postgres, Keycloak or cloud metadata on the host.
//! The one exception is the server's own relay ports: when both people in a call go through
//! TURN, each allocation sends to the other's relayed address on this same server.

use std::any::Any;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;

use async_trait::async_trait;
use turn::relay::RelayAddressGenerator;
use webrtc_util::Conn;

/// Which peers the relay may talk to.
#[derive(Debug, Clone, Copy)]
pub enum PeerPolicy {
    /// Public addresses, plus the relay ports of this server itself (production).
    PublicOnly {
        server_ip: IpAddr,
        relay_ports: (u16, u16),
    },
    /// Any address; only for tests where every peer is on loopback.
    AllowAllForTests,
}

impl PeerPolicy {
    pub fn denies(self, peer: SocketAddr) -> bool {
        match self {
            Self::AllowAllForTests => false,
            Self::PublicOnly {
                server_ip,
                relay_ports: (min, max),
            } => {
                let ip = peer.ip().to_canonical();
                if ip == server_ip.to_canonical() {
                    return !(min..=max).contains(&peer.port());
                }
                is_internal(ip)
            }
        }
    }
}

/// Addresses no relay may reach.
pub fn is_internal(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => is_internal_v4(v4),
        IpAddr::V6(v6) => is_internal_v6(v6),
    }
}

fn is_internal_v4(ip: Ipv4Addr) -> bool {
    ip.octets()[0] == 0
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_broadcast()
}

fn is_internal_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_multicast()
        || (first & 0xfe00) == 0xfc00 // unique local fc00::/7
        || (first & 0xffc0) == 0xfe80 // link-local fe80::/10
}

/// A relayed socket that silently drops packets to or from denied peers.
pub struct FilteredConn {
    inner: Arc<dyn Conn + Send + Sync>,
    policy: PeerPolicy,
}

#[async_trait]
impl Conn for FilteredConn {
    async fn connect(&self, addr: SocketAddr) -> webrtc_util::Result<()> {
        self.inner.connect(addr).await
    }

    async fn recv(&self, buf: &mut [u8]) -> webrtc_util::Result<usize> {
        self.inner.recv(buf).await
    }

    async fn recv_from(&self, buf: &mut [u8]) -> webrtc_util::Result<(usize, SocketAddr)> {
        loop {
            let (n, from) = self.inner.recv_from(buf).await?;
            if !self.policy.denies(from) {
                return Ok((n, from));
            }
            tracing::warn!(peer = %from, "TURN peer denied (inbound)");
        }
    }

    async fn send(&self, buf: &[u8]) -> webrtc_util::Result<usize> {
        self.inner.send(buf).await
    }

    async fn send_to(&self, buf: &[u8], target: SocketAddr) -> webrtc_util::Result<usize> {
        if self.policy.denies(target) {
            tracing::warn!(peer = %target, "TURN peer denied");
            return Ok(buf.len());
        }
        self.inner.send_to(buf, target).await
    }

    fn local_addr(&self) -> webrtc_util::Result<SocketAddr> {
        self.inner.local_addr()
    }

    fn remote_addr(&self) -> Option<SocketAddr> {
        self.inner.remote_addr()
    }

    async fn close(&self) -> webrtc_util::Result<()> {
        self.inner.close().await
    }

    fn as_any(&self) -> &(dyn Any + Send + Sync) {
        self
    }
}

/// Wraps another generator so every relayed socket it creates is a [`FilteredConn`].
pub struct FilteredRelay<G> {
    pub inner: G,
    pub policy: PeerPolicy,
}

#[async_trait]
impl<G: RelayAddressGenerator + Send + Sync> RelayAddressGenerator for FilteredRelay<G> {
    fn validate(&self) -> Result<(), turn::Error> {
        self.inner.validate()
    }

    fn supports_family(&self, use_ipv4: bool) -> bool {
        self.inner.supports_family(use_ipv4)
    }

    async fn allocate_conn(
        &self,
        use_ipv4: bool,
        requested_port: u16,
    ) -> Result<(Arc<dyn Conn + Send + Sync>, SocketAddr), turn::Error> {
        let (inner, addr) = self.inner.allocate_conn(use_ipv4, requested_port).await?;
        let conn = FilteredConn {
            inner,
            policy: self.policy,
        };
        Ok((Arc::new(conn), addr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn denied(ip: &str, port: u16) -> bool {
        let policy = PeerPolicy::PublicOnly {
            server_ip: "203.0.113.7".parse().unwrap(),
            relay_ports: (49160, 49200),
        };
        policy.denies(SocketAddr::new(ip.parse().unwrap(), port))
    }

    /// T10 at the address level.
    #[test]
    fn internal_addresses_are_denied() {
        for ip in [
            "127.0.0.1",
            "10.0.0.5",
            "172.16.3.4",
            "192.168.1.1",
            "169.254.169.254",
            "0.0.0.0",
            "224.0.0.1",
            "255.255.255.255",
            "::1",
            "::",
            "fc00::1",
            "fd12::1",
            "fe80::1",
            "ff02::1",
            "::ffff:127.0.0.1",
            "::ffff:10.1.2.3",
        ] {
            assert!(denied(ip, 5432), "{ip} must be denied");
        }
    }

    #[test]
    fn the_server_itself_is_reachable_only_on_its_relay_ports() {
        assert!(denied("203.0.113.7", 5432));
        assert!(denied("203.0.113.7", 3478));
        assert!(denied("203.0.113.7", 49159));
        assert!(denied("203.0.113.7", 49201));
        assert!(!denied("203.0.113.7", 49160));
        assert!(!denied("203.0.113.7", 49200));
        assert!(!denied("::ffff:203.0.113.7", 49180));
    }

    #[test]
    fn public_addresses_are_allowed() {
        for ip in [
            "8.8.8.8",
            "198.51.100.20",
            "172.32.0.1",
            "2001:db8::1",
            "::ffff:8.8.4.4",
        ] {
            assert!(!denied(ip, 443), "{ip} must be allowed");
        }
    }

    #[test]
    fn the_test_policy_allows_loopback() {
        let peer = SocketAddr::from(([127, 0, 0, 1], 5432));
        assert!(!PeerPolicy::AllowAllForTests.denies(peer));
    }
}
