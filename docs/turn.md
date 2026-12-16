# TURN for huddles

Huddles connect browsers peer-to-peer. Behind strict NATs (company networks, some mobile
networks) a direct connection fails, and media has to go through a relay: a TURN server. Temgi
has one built in (the Rust [`turn`](https://crates.io/crates/turn) crate from webrtc-rs), so no
extra service is needed. Media stays end-to-end encrypted (DTLS-SRTP); the relay only forwards
packets.

## Turning it on

Set both variables and restart Temgi:

```bash
TURN_SECRET=$(openssl rand -hex 32)   # at least 32 characters, never shared with browsers
TURN_PUBLIC_IP=203.0.113.7            # the server's public IPv4
```

Optional: `TURN_PORT` (3478), `TURN_RELAY_PORTS` (49160-49200, at most 1000 ports), `TURN_TTL`
(3600 seconds, 60-86400), `TURN_REALM` (temgi) and `TURN_URLS` (defaults to
`turn:<TURN_PUBLIC_IP>:<TURN_PORT>?transport=udp`; set it to use a domain name). With only one
of the two required variables, or a bad value, Temgi refuses to start and names the problem.
Without them nothing changes and no UDP port is opened.

`TURN_PUBLIC_IP` must be the address browsers reach the server at. `127.0.0.1` does not work
even on a laptop: once a page has camera access, Chrome sends from the machine's network
address, and the replies from a server announced on loopback never match. Use the address
`hostname -I` prints for local tests.

## Firewall (OVH VPS and others)

Open UDP, inbound, from anywhere:

- `3478/udp`, the TURN listener
- `49160-49200/udp`, the relay ports (or your `TURN_RELAY_PORTS`)

On OVH that means the VPS firewall (Network > IP > Firewall, if enabled) and the system one,
for example `ufw allow 3478/udp && ufw allow 49160:49200/udp`. `docker-compose.yml` already
publishes both on the `app` service.

## Credentials

`GET /call-config` hands each signed-in user a TURN entry:

```json
{ "urls": ["turn:203.0.113.7:3478?transport=udp"],
  "username": "1765900000:<user id>",
  "credential": "base64(HMAC-SHA1(TURN_SECRET, username))" }
```

The username holds the expiry (unix time, now + `TURN_TTL`) and the user id, so relayed traffic
can be tied to a person. This is coturn's `use-auth-secret` format: switching to coturn later
is a configuration change (`static-auth-secret` = `TURN_SECRET`, `TURN_URLS` pointing at it).

## What the relay refuses

A TURN server relays to any address a client asks for, which could expose the host's internal
services. Temgi's relay drops traffic to and from loopback, private (10/8, 172.16/12,
192.168/16, fc00::/7), link-local (169.254/16 including cloud metadata, fe80::/10), multicast
and unspecified addresses, and the server's own IP outside the relay port range. The relay
ports themselves stay reachable, because when both people go through TURN each relay sends to
the other's relayed address on the same server. Refused packets are logged as
`TURN peer denied`.

## Checking it

1. Open the [Trickle ICE](https://webrtc.github.io/samples/src/content/peerconnection/trickle-ice/)
   page, add `turn:<TURN_PUBLIC_IP>:3478` with a username and credential from `/call-config`
   (signed in), and gather candidates. A `relay` candidate means TURN works.
2. In Temgi, `chrome://webrtc-internals` during a huddle shows the selected candidate pair; a
   `relay` local candidate means media goes through TURN.

## Not supported yet

TURN over TCP or TLS on port 443 (networks that block UDP), IPv6 relays, bandwidth limits.
