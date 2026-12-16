# Serwer TURN dla huddli (wbudowany w Temgi, Rust)

Status: approved

## Cel
Huddle łączą się dziś peer-to-peer tylko przez STUN. Za restrykcyjnym NAT-em (sieci firmowe, część sieci komórkowych) połączenie się nie zestawia. Dodaję serwer TURN **wbudowany w proces Temgi** (crate [`turn`](https://crates.io/crates/turn) z webrtc-rs, wersja 0.17.x, aktualizowany 14.12.2026), który przekazuje media, gdy bezpośrednie połączenie jest niemożliwe. Hasła są krótkotrwałe i wydawane tylko zalogowanym. Jeden proces, jeden obraz Dockera, działa lokalnie i na VPS-ie w OVH.

## Decyzja: wbudowany `turn` zamiast coturna (16.12.2026, na Twoją prośbę „zostańmy na Rust”)
- Plus: zero dodatkowych usług, konfiguracja w tych samych zmiennych co reszta, testy integracyjne w `cargo test`.
- Minus: mniej sprawdzony w produkcji niż coturn; crate nie filtruje adresów docelowych, więc filtr dopisujemy sami (niżej); w tym kroku tylko TURN po UDP (bez TCP/TLS na 443).
- Wyjście awaryjne: kontrakt `IceCredentials` i format haseł są zgodne z coturnem (`use-auth-secret`), więc przejście na coturn to zmiana konfiguracji, nie kodu.

## Definicje
- **TURN**: serwer pośredniczący (RFC 8656). Przeglądarka używa go tylko wtedy, gdy kandydaci bezpośredni i STUN zawiodą; media idą wtedy przez serwer, nadal szyfrowane end-to-end (DTLS-SRTP), więc serwer nie widzi treści.
- **Wspólny sekret (`TURN_SECRET`)**: losowy napis, min. 32 znaki. Nigdy nie trafia do przeglądarki ani do logów.
- **Poświadczenie tymczasowe**: `username = "<unix_expiry>:<user_id>"`, `credential = base64(HMAC-SHA1(TURN_SECRET, username))`, ważne `TURN_TTL` sekund (domyślnie 3600). Własny `AuthHandler`, bo wbudowany `LongTermAuthHandler` przyjmuje tylko sam znacznik czasu bez `user_id`.
- **Odrzucone poświadczenie**: zły format, `expiry` w przeszłości, zły HMAC → alokacja odrzucona (401 w STUN).
- **Adres zabroniony (peer)**: adres, do którego TURN nie wyśle ani od którego nie przyjmie ruchu: loopback (`127.0.0.0/8`, `::1`), prywatne (`10/8`, `172.16/12`, `192.168/16`, `fc00::/7`), link-local (`169.254/16`, `fe80::/10`), `0.0.0.0/8`, multicast, oraz adres publiczny samego serwera. Bez tego TURN byłby furtką do Postgresa i Keycloaka na VPS-ie. Filtr to opakowanie gniazda przekaźnika (własny `RelayAddressGenerator` zwracający gniazdo, które odrzuca `send_to` do adresów zabronionych i porzuca pakiety od nich).
- **TURN włączony**: ustawione `TURN_SECRET` i `TURN_PUBLIC_IP`. Tylko jedno z nich → błąd startu z nazwą brakującej zmiennej.

## Interfejsy
- Zmienne: `TURN_SECRET`, `TURN_PUBLIC_IP` (publiczny IP VPS-a, ogłaszany jako adres przekaźnika), `TURN_PORT` (domyślnie 3478/udp), `TURN_RELAY_PORTS` (domyślnie `49160-49200`, maks. 1000 portów), `TURN_REALM` (domyślnie `temgi`), `TURN_TTL` (60–86400, domyślnie 3600), `TURN_URLS` (opcjonalnie, nadpisuje wyliczony `turn:<TURN_PUBLIC_IP>:<TURN_PORT>?transport=udp`, np. gdy jest domena).
- `GET /call-config` (wymaga zalogowania, jak dziś): `{"ice_servers": [{"urls": [<ICE_SERVERS>]}, {"urls": [<TURN_URLS>], "username": "...", "credential": "..."}]}`; drugi wpis tylko gdy TURN włączony. Klient już przekazuje `ice_servers` do `RTCPeerConnection` (do sprawdzenia w `web/js/call`).
- `docker-compose.yml`: usługa `app` publikuje `3478/udp` i `49160-49200/udp`; `.env.example` z opisem. `docs/turn.md`: firewall OVH (otwarte UDP 3478 i zakres przekaźnika), ustawienie `TURN_PUBLIC_IP`, test przez stronę Trickle ICE.
- Logi: start serwera TURN z portami; każda alokacja z `user_id` i adresem klienta (bez hasła); odrzucony peer z adresem.

## Warunki wstępne i gwarancje
- Hasło wydaje się tylko zalogowanemu użytkownikowi; `user_id` w nazwie wiąże ruch z osobą.
- Bez `TURN_*` zachowanie jest identyczne jak dziś, żaden port UDP nie jest otwierany.
- Zamknięcie Temgi zamyka serwer TURN (graceful shutdown).

## Kryteria akceptacji

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| T1 | Brak `TURN_SECRET` i `TURN_PUBLIC_IP` | `/call-config` jak dziś (tylko STUN), port 3478 nie nasłuchuje | pozytywny |
| T2 | Oba ustawione, zegar = 1 000 000, TTL 3600, użytkownik `ala-id` | wpis TURN z `username = "1003600:ala-id"` i `credential` równym HMAC-SHA1 policzonemu niezależnie (`openssl dgst -sha1 -hmac … -binary \| base64`) | pozytywny |
| T3 | Ustawione tylko jedno z dwóch; `TURN_SECRET` krótszy niż 32 znaki | serwer nie startuje, komunikat nazywa problem | negatywny |
| T4 | `TURN_TTL` = `0`, `59`, `86401`, `abc`; `TURN_RELAY_PORTS` = `5000-4000`, `1-70000`, zakres > 1000 portów | błąd startu | negatywny |
| T5 | `TURN_TTL` = `60` i `86400` | start OK | brzegowy |
| T6 | `/call-config` bez logowania | 401, żadnego hasła | negatywny |
| T7 | Dwóch użytkowników | różne `username`, każde z własnym `user_id` | pozytywny |
| T8 | Test integracyjny: klient `turn::client` z hasłem z `/call-config` robi alokację, a drugi gniazdo UDP (publiczny adres testowy) wymienia przez przekaźnik pakiet w obie strony | pakiet dochodzi w obie strony | pozytywny |
| T9 | Hasło po `expiry`, zły HMAC, `username` bez dwukropka | alokacja odrzucona | negatywny |
| T10 | `CreatePermission`/wysyłka do `127.0.0.1:5432`, `10.0.0.5`, `169.254.169.254`, `[::1]` | pakiet nie wychodzi, log „peer denied” | negatywny |
| T11 | Huddle w dwóch przeglądarkach z `iceTransportPolicy: "relay"` (wymuszony TURN; Playwright z fałszywymi urządzeniami) | wideo drugiej osoby gra (`videoWidth > 0`) w ciągu 15 s | pozytywny |
| T12 | Port 3478 zajęty przy starcie | czytelny błąd startu, nie panika | brzegowy |
| T13 | CI | testy T1–T10 w `tests/`, T11 w `e2e/`, wszystko zielone | pozytywny |

## Poza zakresem
TURN po TCP i TLS (port 443) dla sieci blokujących UDP, SFU i pokoje powyżej 6 osób, limity przepustowości per użytkownik, IPv6 dla przekaźnika, wdrożenie na VPS (osobny krok „demo”).

## Uwagi do implementacji
Każdy plik < 300 linii (R1), kontrakty w domenie (R2).
1. `src/config_turn.rs`: `TurnConfig::from_env` z walidacją T3–T5.
2. Domena: kontrakt `IceCredentials` (`fn ice_servers(&self, user: &CurrentUser) -> Vec<IceServer>`); `CallService` dostaje go zamiast `Vec<String>`.
3. `src/infra/turn/`: `credentials.rs` (HMAC-SHA1, wstrzykiwany `Clock`, zależności `hmac` + `sha1`), `auth.rs` (`AuthHandler` dla `expiry:user_id`), `peer_filter.rs` (gniazdo odrzucające adresy zabronione + `RelayAddressGenerator`), `server.rs` (start/stop `turn::server::Server`).
4. `main.rs`: start TURN obok HTTP, wspólne zamknięcie.
5. `api/rest/calls.rs::config` bierze `CurrentUser`.
6. `docker-compose.yml`, `.env.example`, README (konfiguracja), `docs/turn.md`.

## Notatki z implementacji
- **Poprawka definicji „adres zabroniony”**: własny IP serwera jest zabroniony **poza zakresem portów przekaźnika**. Gdy obie osoby idą przez TURN, przekaźnik A wysyła na adres przekaźnika B, czyli na własny IP serwera i port z `TURN_RELAY_PORTS`; całkowita blokada własnego IP zepsułaby takie rozmowy. Inne porty własnego IP (Postgres, Keycloak, 3478) zostają zablokowane. Testy: `peer_filter.rs` (jednostkowe) i `tests/turn.rs::relay_to_relay_on_the_same_server_is_allowed`.
- **`TURN_PUBLIC_IP` nie może być loopbackiem w przeglądarce**: po zgodzie na kamerę Chrome wysyła z adresu sieciowego maszyny, więc odpowiedź serwera ogłoszonego jako `127.0.0.1` nie pasuje. W CI i lokalnie test T11 używa adresu z `hostname -I`. Opisane w `docs/turn.md`.
- `TURN_PUBLIC_IP` musi być IPv4 (relay IPv6 jest poza zakresem).
- T2 sprawdza test jednostkowy w `credentials.rs` z zegarem 1 000 000 (wartość policzona `openssl`); test integracyjny sprawdza format i HMAC przy zegarze systemowym.
- T8 i T10 w `tests/turn.rs` używają klienta `turn::client`; T8 z polityką `AllowAllForTests` (wszystko na loopbacku), T10 z polityką produkcyjną.
- Kontrakt `IceCredentials` w domenie, implementacja `ConfiguredIce` w `src/infra/turn/credentials.rs`; `ServerOptions.ice` zamiast listy URL-i.
