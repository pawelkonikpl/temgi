# Logowanie przez Keycloak

Status: approved

## Cel
Dziś autorem wiadomości, komentarza i uczestnikiem huddle'a jest dowolne imię wpisane w górnym pasku (i w polu `author` w body), więc każdy może pisać jako ktokolwiek, a REST, WebSocket i MCP są otwarte dla każdego. Przenoszę logowanie z `agent-factory` (Keycloak + serwerowy klient OIDC w modelu BFF, tokeny nie trafiają do przeglądarki, sesja w ciasteczku HttpOnly, nagłówek `X-CSRF`, weryfikacja JWT przez JWKS) do Temgi: bez zalogowania nic nie działa, a autor zawsze pochodzi z tożsamości zalogowanego użytkownika.

## Co przenoszę z agent-factory, a co zmieniam
- **Przenoszę 1:1 (logikę, przepisaną na Rust):** Authorization Code + PKCE S256 + `state` + `nonce`; serwer jako klient poufny (`client_secret_post`); discovery z kontrolą `issuer`; walidacja ID tokena (podpis z JWKS, tylko RS256/PS256/ES256, `iss`, `aud`, `exp`, `iat`, `nonce`, `azp` przy wielu audiencjach, 30 s tolerancji zegara, ponowne pobranie JWKS przy nieznanym `kid`, najwyżej raz na 60 s); sprawdzanie `iss` w odpowiedzi autoryzacji (RFC 9207); `return_to` tylko jako ścieżka na własnym originie; ciasteczko sesji `HttpOnly`, `SameSite=Strict`, `__Host-` gdy `Secure`; ciasteczko logowania `SameSite=Lax`; CSRF: nagłówek `X-CSRF: 1` + kontrola `Origin` i `Sec-Fetch-Site`; wylogowanie RP-initiated (`end_session_endpoint` z `id_token_hint`) i odwołanie refresh tokena; weryfikacja access tokenów Bearer (`iss`, `aud`, `exp`) dla klientów nieprzeglądarkowych; realm z `defaultLocale: pl`, krótkim access tokenem, `revokeRefreshToken`.
- **Zmieniam:** nie ma osobnego BFF ani API. Temgi to jeden binarny plik Rust, więc te same trasy (`/auth/*`) i weryfikator JWT siedzą w nim. Sesje w pamięci procesu (jak w agent-factory), za kontraktem, więc później da się je przenieść do Postgresa.
- **Nie przenoszę:** ról `admin`/`user` (Temgi nie ma dziś akcji tylko dla admina), metryk, wielu tenantów.

## Definicje
- **Użytkownik (`CurrentUser`)**: `{ id, name, username }`. `id` = claim `sub` z Keycloaka (stały, jedyny identyfikator). `username` = `preferred_username`. `name` = claim `name`, a gdy pusty: `preferred_username`; przycięty do 40 znaków (limit nazwy uczestnika huddle'a i obecności). `name` służy tylko do wyświetlania.
- **Sesja**: rekord po stronie serwera `{ session_id, user, id_token, refresh_token, created_at, last_seen_at }`, identyfikowany losowym `session_id` (32 bajty, base64url) w ciasteczku. Ważna, gdy od `last_seen_at` minęło < 30 min (bezczynność) i od `created_at` < 8 h (limit bezwzględny), tak jak `ssoSessionIdleTimeout`/`ssoSessionMaxLifespan` realmu. Każde uwierzytelnione żądanie przesuwa `last_seen_at`. Restart serwera kasuje wszystkie sesje (trzeba zalogować się ponownie).
- **Transakcja logowania**: `{ state, nonce, code_verifier, return_to }` w pamięci, ważna 10 min, identyfikowana ciasteczkiem `temgi-login`; zużywana jednorazowo przez callback.
- **Żądanie uwierzytelnione**: ma ważną sesję (ciasteczko) **albo** nagłówek `Authorization: Bearer <access token>` z poprawnym podpisem, `iss` = skonfigurowany issuer, `aud` zawiera `temgi`, nieprzeterminowany. Bearer ma pierwszeństwo, gdy są oba.
- **Żądanie zmieniające stan**: metoda inna niż `GET`/`HEAD`/`OPTIONS`. Gdy uwierzytelnione **ciasteczkiem**, wymaga `X-CSRF: 1`, `Origin` (jeśli jest) równego `APP_ORIGIN` i `Sec-Fetch-Site` (jeśli jest) równego `same-origin`; inaczej 403. Żądania z Bearer nie potrzebują CSRF.
- **Trasa publiczna**: `GET /health`, `GET /auth/login`, `GET /auth/callback`, `POST /auth/logout`, `GET /.well-known/oauth-protected-resource`, pliki statyczne UI. Wszystko inne (REST, `/channels/{name}/call/ws`, `/mcp`) wymaga uwierzytelnienia; bez niego 401 z `{"error":"not authenticated"}` (i nagłówkiem `WWW-Authenticate: Bearer resource_metadata=...` na `/mcp`).
- **Autor**: serwer ustawia `author` (nazwa do wyświetlania) i nowe `author_id` (`sub`) wiadomości i komentarza z `CurrentUser`. Pole `author` w body REST i argument `author` narzędzia MCP `post_message` są **usuwane z kontraktu**; jeśli klient je przyśle, serwer je ignoruje (nie 400, żeby stare skrypty nie padały na samym polu).
- **Uczestnik huddle'a**: `name` uczestnika = `CurrentUser.name` z uwierzytelnionego upgrade'u WebSocketu. Wiadomość `join` traci pole `name` (przysłane jest ignorowane). Upgrade wymaga też `Origin` równego `APP_ORIGIN`, gdy uwierzytelnia go ciasteczko (ochrona przed cross-site WebSocket hijacking).
- **Użytkownicy demo** (realm `temgi`, tylko dev): `ala`/`ala` („Ala”), `bartek`/`bartek` („Bartek”), `celina`/`celina` („Celina”), czyli osoby z `seed-demo.sh`.
- **Klienci Keycloaka**:
  - `temgi-web`: poufny, Authorization Code + PKCE S256, redirect `http://localhost:3000/auth/callback`, post-logout `http://localhost:3000/`, mapper audiencji `temgi`.
  - `temgi-cli`: publiczny, tylko dev, Direct Access Grants (hasło) i Device Authorization Grant, mapper audiencji `temgi`, access token 8 h. Służy skryptom `scripts/*.sh` i klientom MCP.

## Interfejsy
REST (nowe):
- `GET /auth/login?return_to=/ścieżka` → 302 do Keycloaka, ustawia ciasteczko logowania.
- `GET /auth/callback?code&state&iss` → 302 na `return_to`, ustawia ciasteczko sesji; przy błędzie 302 na `/?login_error=<kod>`.
- `GET /auth/me` → 200 `{id, name, username}` albo 401.
- `POST /auth/logout` (CSRF) → 200 `{logout_url}` (URL wylogowania w Keycloaku albo `/`), kasuje sesję i ciasteczko, odwołuje refresh token.
- `GET /.well-known/oauth-protected-resource` → RFC 9728 `{resource, authorization_servers:[issuer]}`.

REST (zmienione): `POST /channels/{name}/messages` i `POST /tasks/{key}/comments` bez `author` w body; `Message` i `Comment` w odpowiedziach dostają `author_id: string | null` (`null` dla wpisów sprzed migracji).

MCP: `post_message` bez argumentu `author`; autor = właściciel Bearer tokena.

Konfiguracja (env): `OIDC_ISSUER` (np. `http://localhost:8080/realms/temgi`, publiczny, musi równać się `iss`), `OIDC_INTERNAL_URL` (opcjonalny adres, pod którym serwer sam sięga Keycloaka, w compose `http://keycloak:8080/realms/temgi`), `OIDC_CLIENT_ID`, `OIDC_CLIENT_SECRET`, `OIDC_AUDIENCE` (domyślnie `temgi`), `APP_ORIGIN` (np. `http://localhost:3000`), `COOKIE_SECURE` (domyślnie `true`; w `.env.example` i compose `false` dla http://localhost). Brak `OIDC_ISSUER`/`OIDC_CLIENT_ID`/`OIDC_CLIENT_SECRET`/`APP_ORIGIN` → serwer nie startuje z czytelnym błędem.

Migracja `0005_authors.sql`: `messages.author_id TEXT NULL`, `task_comments.author_id TEXT NULL`.

docker-compose: serwis `keycloak` (`quay.io/keycloak/keycloak:26.7.5`, ta sama wersja co w agent-factory, `start-dev --import-realm`, `KC_HOSTNAME=http://localhost:8080`, `KC_HOSTNAME_BACKCHANNEL_DYNAMIC=true`, port `127.0.0.1:8080`, admin/admin), plik `keycloak/realm-temgi.json`; `app` zależy od niego i dostaje zmienne OIDC. Dzięki backchannel dynamic serwer pobiera JWKS i tokeny z `keycloak:8080`, a `iss` dalej jest `http://localhost:8080/...`, więc przeglądarka i serwer zgadzają się co do issuera (agent-factory rozwiązuje to wspólną siecią `network_mode`; tu to nie wystarcza, bo `app` publikuje własny port).

UI: przy starcie `GET /auth/me`; 401 → ekran „Zaloguj się” z przyciskiem do `/auth/login?return_to=<bieżący hash>`. Górny pasek pokazuje imię i awatar z inicjałami zalogowanego, bez pola do wpisania; menu z „Wyloguj”. `store.user` staje się obiektem `{id, name, username}`; filtr „Assigned to me” i domyślny assignee używają `user.name`. `api.js` dokłada `X-CSRF: 1` do żądań zmieniających stan, a 401 w trakcie pracy (wygasła sesja) przełącza na ekran logowania. `localStorage['temgi.user']` przestaje być używane.

Skrypty: `scripts/dev-token.sh <user>` drukuje access token z `temgi-cli` (hasło demo). `smoke-*.sh` i `seed-demo.sh` wysyłają `Authorization: Bearer`; seed pisze każdą wiadomość tokenem właściwej osoby (Ala, Bartek, Celina). README: `claude mcp add --transport http temgi http://localhost:3000/mcp --header "Authorization: Bearer $(scripts/dev-token.sh ala)"`.

## Warunki wstępne i gwarancje
- Keycloak odpowiada przy pierwszym logowaniu lub pierwszej weryfikacji tokena (discovery jest leniwe, więc serwer startuje także, gdy Keycloak jeszcze się podnosi); gdy nie odpowiada, `/auth/login` i Bearer dają 503 `{"error":"identity provider unavailable"}`, nie 500.
- Po zmianie żadna trasa poza publicznymi nie zwraca danych bez uwierzytelnienia.
- Żaden token (access, refresh, ID) nie trafia do przeglądarki ani do logów.
- Istniejące wiadomości i komentarze zachowują `author`, dostają `author_id = null`.
- Warstwy jak w CONTRIBUTING: `domain` dostaje `CurrentUser` i kontrakty `SessionStore`, `TokenVerifier`, `IdentityProvider` (porty); `infra/oidc` implementuje je (reqwest + jsonwebtoken), `infra/memory` trzyma sesje; `service/auth` ma przypadki użycia (start logowania, callback, sesja, wylogowanie); `api/rest/auth*` i ekstraktor `CurrentUser` tylko adaptują HTTP.

## Kryteria akceptacji
| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| A1 | `docker compose up --build` na czystych wolumenach | Keycloak na :8080 z realmem `temgi`, Temgi na :3000; `GET /health` 200 | pozytywny |
| A2 | Niezalogowany otwiera `http://localhost:3000/` | Ekran „Zaloguj się”; żadne `GET /boards` itp. nie zwraca danych (401) | pozytywny |
| A3 | Klik „Zaloguj się”, `ala`/`ala` na stronie Keycloaka (po polsku) | Powrót do Temgi, górny pasek „Ala” i awatar „A”, tablica się ładuje | pozytywny |
| A4 | Zalogowana Ala wysyła wiadomość w #general | Wiadomość z `author: "Ala"` i `author_id` = jej `sub`; drugi użytkownik (`bartek`, inna przeglądarka) widzi ją jako od „Ala” | pozytywny |
| A5 | `curl -X POST /channels/general/messages` z ciasteczkiem Ali i `{"author":"Bartek","body":"x"}` + `X-CSRF: 1` | 201, `author` = „Ala” (pole z body zignorowane) | negatywny |
| A6 | Ten sam POST z ciasteczkiem, bez `X-CSRF` | 403, nic nie zapisane | negatywny |
| A7 | POST z ciasteczkiem i `X-CSRF: 1`, ale `Origin: http://evil.example` | 403 | negatywny |
| A8 | `GET /boards` bez ciasteczka i bez nagłówka | 401 `{"error":"not authenticated"}` | negatywny |
| A9 | `GET /boards` z `Authorization: Bearer $(scripts/dev-token.sh bartek)` | 200 | pozytywny |
| A10 | Bearer: token z innego realmu / podpisany HS256 / z `aud` bez `temgi` / przeterminowany / ze zmienionym bajtem podpisu | każdy 401 | negatywny |
| A11 | `/auth/callback` z `state` innym niż w transakcji, albo drugi raz z tym samym `code`/`state` | 302 na `/?login_error=...`, brak sesji | negatywny |
| A12 | `/auth/login?return_to=//evil.example` oraz `return_to=https://evil.example` oraz `return_to=/\evil` | po zalogowaniu przekierowanie na `/` | negatywny |
| A13 | Huddle: Ala i Bartek dołączają do huddle'a #general | Kafelki „Ala” i „Bartek”; wiadomość `join` z `{"name":"X"}` nie zmienia nazwy | pozytywny |
| A14 | Upgrade WebSocketu `/channels/general/call/ws` bez sesji, oraz z sesją, ale `Origin: http://evil.example` | 401 / 403 przed upgrade'em | negatywny |
| A15 | `scripts/smoke-mcp.sh` z Bearer; `post_message` przez MCP tokenem `celina` | Wiadomość od „Celina” | pozytywny |
| A16 | `POST /mcp` bez tokena | 401 z `WWW-Authenticate: Bearer resource_metadata="http://localhost:3000/.well-known/oauth-protected-resource"` | negatywny |
| A17 | „Wyloguj” w menu | Sesja usunięta, przejście przez wylogowanie Keycloaka, powrót na `/` z ekranem „Zaloguj się”; stare ciasteczko daje 401 | pozytywny |
| A18 | Sesja bez aktywności 31 min (test z wstrzykniętym zegarem) | Następne żądanie 401, UI pokazuje ekran logowania | przypadek brzegowy |
| A19 | Sesja aktywna, ale 8 h od zalogowania | 401 | przypadek brzegowy |
| A20 | Keycloak zatrzymany, klik „Zaloguj się” | 503 `identity provider unavailable`, serwer działa dalej | przypadek brzegowy |
| A21 | Użytkownik bez claimu `name` (tylko `preferred_username: "zed"`) | `name` = „zed” | przypadek brzegowy |
| A22 | Claim `name` o długości 300 znaków | `name` przycięte do 40 znaków | przypadek brzegowy |
| A23 | Brak `OIDC_CLIENT_SECRET` w env | Serwer kończy start z błędem nazywającym zmienną | negatywny |
| A24 | Stare wiadomości z bazy sprzed migracji | Wyświetlają się jak dotąd, `author_id: null` | przypadek brzegowy |
| A25 | `scripts/seed-demo.sh`, potem `smoke-rest.sh`, `smoke-details.sh`, `smoke-sprints.sh`, `smoke-mcp.sh` na świeżej bazie | Przechodzą (z tokenami); seed pokazuje rozmowę Ala/Bartek/Celina | pozytywny |
| A26 | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` | Czyste | pozytywny |

## Zmiany w trakcie implementacji
- `name` przycinane do 40 znaków, nie 100: tyle przyjmuje nazwa uczestnika huddle'a i obecności.
- Użytkownicy demo mają nazwiska („Ala Nowak”, „Bartek Wiśniewski”, „Celina Kowalska”): Keycloak 26 bez nazwiska odrzuca logowanie („Account is not fully set up”).
- W UI `store.user` zostaje napisem (nazwa zalogowanego), a pełny obiekt `{id, name, username}` jest w `store.me`; dzięki temu filtry, kompozytor i huddle działają bez zmian.
- A20: 503 przy logowaniu, gdy serwer jeszcze nie pobrał discovery z Keycloaka. Gdy discovery jest już w pamięci, `/auth/login` przekierowuje do Keycloaka, a przeglądarka pokazuje, że Keycloak nie odpowiada. Bearer przy niedostępnych kluczach: 503.
- Obecność (uzgodnione z wątkiem obecności): `PresenceUser` ma `id`, `offline` niesie `{id, name}`, rejestr kluczuje po `id`.

## Poza zakresem
- Role i uprawnienia (kto może tworzyć tablice, kanały). Każdy zalogowany może wszystko, co dziś może każdy.
- Pełny OAuth dla klientów MCP (dynamiczna rejestracja klienta w Keycloaku). Wystawiam tylko metadane RFC 9728; dziś klient MCP podaje token w nagłówku.
- Zamiana `assignee` na identyfikator użytkownika i lista użytkowników do wyboru. `assignee` zostaje wolnym tekstem.
- Trwałe sesje w Postgresie i natychmiastowe wylogowanie, gdy admin wyłączy konto w Keycloaku (sesja Temgi wygasa najpóźniej po 30 min bezczynności / 8 h).
- Konfiguracja produkcyjna Keycloaka (HTTPS, prawdziwa baza Keycloaka). Compose jest deweloperski, jak w agent-factory.

## Uwagi do implementacji
1. `Cargo.toml`: `reqwest` (rustls, json), `jsonwebtoken`, `rand`, `sha2`, `base64`, `axum-extra` (cookies). Najnowsze wersje sprawdzone przy implementacji.
2. `src/domain/auth.rs` (`CurrentUser`, błędy), porty w nowym `src/domain/auth_ports.rs` (`ports.rs` ma 90 linii, nie rozdmuchuję go).
3. `src/infra/oidc/` (`discovery.rs`, `jwks.rs`, `client.rs`), `src/infra/memory/sessions.rs`.
4. `src/service/auth.rs` + `sanitize_return_to`.
5. `src/api/rest/auth.rs` (trasy), `src/api/rest/auth_extract.rs` (ekstraktor `CurrentUser`, CSRF), middleware na routerze REST i na `/mcp`; przekazanie `CurrentUser` do `chat.post`, `details.add_comment`, `calls.join`. W MCP użytkownik z rozszerzeń żądania HTTP (rmcp udostępnia `http::request::Parts` w kontekście; sprawdzę przy implementacji).
6. Migracja, `keycloak/realm-temgi.json`, compose, `.env.example`, README (Quick start: logowanie `ala`/`ala`).
7. UI: `web/js/auth.js` (me, login, logout), ekran logowania, `topbar.js`, `api.js`, `store.js`, `actions.js`, `call/session.js` (join bez nazwy).
8. Skrypty i testy (`cargo test` dla `sanitize_return_to`, walidacji tokenów na kluczu testowym, wygasania sesji z fałszywym zegarem, CSRF).

**Ryzyka / koordynacja:**
- Wątek „Pokazać status online użytkowników” buduje obecność (`GET /presence/ws`, `GET /presence`) na imieniu z wiadomości `hello`, czytanym tylko w `src/api/rest/presence_ws.rs`. Uzgodnione: kto zmerguje drugi, ten robi zamianę: `upgrade()` przyjmuje ekstraktor `CurrentUser` (z tą samą kontrolą `Origin` co huddle), `hello` traci `name`, `PresenceRegistry` kluczuje po `user.id`, a `PresenceUser` dostaje pole `id`.
- `rmcp` i nagłówki: jeśli rmcp nie przekazuje rozszerzeń żądania do narzędzi, uwierzytelnienie MCP robi warstwa tower przed `/mcp`, a autor trafia przez task-local; opiszę wybór w PR.
