# Temgi

**Tasks, team chat and video huddles in one place, and an AI that reads all of it.**

Your team talks about a ticket in chat, decides something in a call, then someone has to paste
all of that into the ticket so the next person (or the next LLM) understands what is going on.
Temgi removes that step. Tickets, channels and huddles live in the same app, a chat thread can be
pinned to a ticket, and a built-in [MCP](https://modelcontextprotocol.io) server hands an LLM the
ticket together with every conversation about it.

> Temgi is an early prototype and a great time to join: the codebase is small (a single Rust
> binary and a no-build JS UI), the architecture is settled, and most of the roadmap is still open.
> See [Contributing](#contributing).

![Board with configurable columns](docs/screenshots/board.png)

| Channel with inline ticket previews | Ticket detail with linked chat thread |
|---|---|
| ![Channel](docs/screenshots/channel.png) | ![Ticket detail](docs/screenshots/ticket.png) |

![Huddle with screen sharing](docs/screenshots/huddle.png)

## What it does today

- **Boards with your own columns.** Columns (and so the valid statuses) are data, not code: rename,
  reorder, add or remove them from the UI or the API. Drag tickets between columns.
- **Tickets with real context.** Priority, labels, description, acceptance criteria you can tick off, comments, and
  "linked work": chat threads pinned to the ticket.
- **Team chat.** Channels with threads; mentioning `TEM-3` shows an inline ticket preview. A channel
  can be linked to a board.
- **Huddles.** One-click video calls per channel with camera, microphone and screen sharing over
  WebRTC (peer-to-peer, up to 6 people).
- **Presence.** A dot on every avatar shows who is online, and "Squad online" in the left rail
  lists them. Click your avatar to pick Online, In focus or Away and add a short note; idle tabs turn
  Away after 10 minutes and a huddle shows as In huddle.
- **MCP server.** Claude, or any MCP client, can list boards and tasks, read a task's full context
  as Markdown, post to chat and pin threads.

## Quick start

You need Docker (and `jq` for the demo seed).

```bash
git clone https://github.com/pawelkonikpl/temgi && cd temgi
docker compose up --build        # Postgres 16, Keycloak on :8080 and the app on http://localhost:3000
./scripts/seed-demo.sh           # optional: #general with a conversation and three tickets
open http://localhost:3000/      # sign in as ala/ala (or bartek/bartek, celina/celina)
```

Connect an LLM through MCP:

```bash
claude mcp add --transport http temgi http://localhost:3000/mcp \
  --header "Authorization: Bearer $(./scripts/dev-token.sh ala)"   # dev token, valid 8 h
# then ask: "What is the full context of TEM-1?"
```

### Everyday commands with `make`

The `Makefile` wraps the commands below; `make` alone lists every target.

```bash
make setup   # checks Rust (1.94+), .env from .env.example, UI packages, Rust crates
make dev     # Postgres + Keycloak in Docker, then UI watch and the server together (Ctrl+C stops both)
make seed    # demo data, once the app runs
make check   # what CI runs: rustfmt, clippy, UI type check, lint and build, API tests
```

Other targets: `up` / `down` / `logs` / `reset` (Docker; `reset` deletes the data), `stack` (everything
in Docker), `run` (build the UI once, then the server), `web`, `watch`, `test`, `e2e-install`, `e2e`,
`fmt`, `lint`, `rust` (checks that `rustc` is new enough; if not, `rustup update stable`), `token` (`make token USER_NAME=bartek`) and `clean`. `cargo run` does not read `.env`,
so the targets load it for you.

### Developing without the app container

```bash
docker compose up -d db keycloak # Postgres and Keycloak
cp .env.example .env
cd web && bun install && bun run watch   # rebuilds web/dist on every change (keep it running)
cargo run                        # in another terminal; migrations run on start, serves web/dist
```

The UI is React + TypeScript built by Vite with [Bun](https://bun.com) (1.4 or newer). `bun run watch`
rebuilds `web/dist` whenever a file in `web/src` changes; reload the browser to see it. The server
serves the built files, so sign-in through Keycloak works exactly as in production. Before a pull
request, run `bun run typecheck && bun run lint && bun run build` in `web/`.

### Tests

```bash
docker compose up -d db                       # any Postgres 16 whose user may create databases
DATABASE_URL=postgres://temgi:temgi@localhost:5432/temgi cargo test
```

`tests/` holds the API integration tests: each test gets a fresh, migrated database and a server on a
random port, and signs in through a fake identity provider, so they need Postgres but not Keycloak.

The Playwright UI tests in `e2e/` drive the real app and sign in through the dev Keycloak:

```bash
docker compose up -d db keycloak
(cd web && bun install && bun run build) && cargo run  # app on :3000, Keycloak on :8080
cd e2e && npm ci && npx playwright install chromium && npx playwright test
```

The transcription UI tests run only when Temgi uses the fake speech server from `e2e/`
(otherwise they are skipped): start `node e2e/fake-speech.mjs` and run Temgi with
`STT_URL=http://localhost:8099/v1 OLLAMA_URL=http://localhost:8099 TRANSCRIPT_GRACE_SECS=1`.
The TURN UI test runs only when Temgi has `TURN_SECRET` and `TURN_PUBLIC_IP` set to the
machine's own non-loopback address (`hostname -I`): once camera access is granted, Chrome
sends from that address, so a TURN server announced on `127.0.0.1` never answers it.

CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, `cargo clippy`, the UI's type check, lint and
build, and both test suites on every pull request. The older `scripts/smoke-*.sh` checks still work against a running stack (they get a token
with `scripts/dev-token.sh`, so Keycloak must be running).

## Architecture

```
 browser (web/, React + TypeScript)      LLM client (Claude, ...)
        │  REST + WebSocket                     │  MCP over streamable HTTP
        ▼                                       ▼
 ┌──────────────── src/api ─────────────────────────────┐
 │  rest/  (axum handlers, huddle signaling socket)  mcp/ │
 └───────────────────────┬──────────────────────────────┘
                         ▼
               src/service  (use cases shared by REST and MCP)
                         ▼
               src/domain   (types, validation, repository traits; no I/O)
                         ▲  implemented by
               src/infra    (postgres/ via sqlx, memory/ for live call rooms)
                         ▼
                    PostgreSQL 16
```

- **One binary** serves the REST API, the MCP endpoint, the huddle WebSocket and the static UI.
- **Ports and adapters.** `domain` owns the contracts (`ports.rs`), `infra` implements them, `api`
  only translates HTTP/MCP to service calls. REST and MCP share the same services, so a feature
  added once is available to both humans and LLMs.
- **React + TypeScript UI, built by Vite into `web/dist`.** `web/src/api/` is the only HTTP client
  (typed endpoints, TanStack Query hooks and cache keys); server data lives in the TanStack Query cache,
  client-only state (filters, huddle, presence) in small Zustand stores under `web/src/store/`.
  `web/src/features/` has one folder per area (board, task, channel, call, presence), `web/src/lib/call/`
  is the huddle client (signaling, media, WebRTC mesh) and `web/src/styles/` the global CSS.
  Addresses are hash routes (`#/boards/<slug>`, `#/tasks/<key>`, ...), so the server needs no SPA fallback.
- **Huddles are peer-to-peer.** The server only relays signaling and keeps rooms in memory; media
  never touches it.
- **Migrations** in `migrations/` run automatically on start.

| Path | What lives there |
|---|---|
| `src/domain` | types, validation, repository contracts (no I/O) |
| `src/service` | use cases shared by REST and MCP, Markdown rendering |
| `src/infra/postgres`, `src/infra/memory` | sqlx implementations, in-memory call rooms |
| `src/api/rest`, `src/api/mcp` | inbound adapters |
| `web/` | browser UI (React + TypeScript); its build `web/dist` is served at `/` from `WEB_DIR` |
| `migrations/` | SQL migrations |
| `.github/task/` | plans with acceptance criteria, one per feature, plus reference mockups |

## Contributing

Contributions of any size are welcome: code, design, docs, bug reports or ideas. Read
[CONTRIBUTING.md](CONTRIBUTING.md) for the workflow (every feature starts as a short plan in
`.github/task/`) and the code rules.

### Good first issues

| Area | Idea | Where to start |
|---|---|---|
| Tests | Unit tests for the pure validation in `src/domain/validate*.rs`, property tests for column replacement | `tests/` has the integration-test harness |
| Tickets | Board filter chips for priority and labels, sorting a column by priority | `web/src/lib/filters.ts`, `web/src/features/task/fields.tsx` |
| Huddles | TURN over TCP/TLS on port 443 for networks that block UDP | `src/infra/turn/` |
| Tests | Playwright tests for huddles (two browser contexts) and presence | `e2e/tests/` |
| Chat | Live updates of channel messages (huddle notes appear only after a reload today) | `web/src/features/channel/`, `src/api/rest/presence_ws.rs` |

### Roadmap

- **Per-board permissions**: board access is all or nothing today (no read-only members), and chat channels are open to everyone
- **Assignees as users**: `assignee` is still free text, not a user id
- **An SFU** for huddles larger than 6
- **Notifications and search** across tickets and chat
- **More MCP tools**: create and update tasks, summarize a channel

Pick anything above, open an issue to say you are on it, and we will help you get started.

## Reference

### Configuration

Environment variables (see `.env.example`):

| Variable | Default | Meaning |
|---|---|---|
| `DATABASE_URL` | required | Postgres connection string |
| `PORT` | `3000` | HTTP port |
| `MCP_ALLOWED_HOSTS` | `localhost,127.0.0.1,::1` | host names MCP clients may use to reach the server |
| `WEB_DIR` | `web/dist` | directory with the built UI (`bun run build` in `web/`) |
| `ICE_SERVERS` | `stun:stun.l.google.com:19302` | comma-separated STUN URLs handed to browsers |
| `TURN_SECRET` / `TURN_PUBLIC_IP` | off | turn on the embedded TURN server (both required; secret ≥ 32 characters, public IPv4, see [docs/turn.md](docs/turn.md)) |
| `TURN_PORT` | `3478` | UDP port of the TURN listener |
| `TURN_RELAY_PORTS` | `49160-49200` | UDP relay port range (at most 1000 ports) |
| `TURN_TTL` | `3600` | lifetime of TURN credentials in seconds (60-86400) |
| `TURN_REALM` | `temgi` | TURN realm |
| `TURN_URLS` | `turn:<TURN_PUBLIC_IP>:<TURN_PORT>?transport=udp` | TURN URLs handed to browsers, e.g. with a domain |
| `RUST_LOG` | | tracing filter, e.g. `info` |
| `APP_ORIGIN` | required | origin of the web UI, e.g. `http://localhost:3000`; the login callback is `<origin>/auth/callback` |
| `OIDC_ISSUER` | required | public issuer URL, must equal the tokens' `iss`, e.g. `http://localhost:8080/realms/temgi` |
| `OIDC_INTERNAL_URL` | the issuer | where the server itself reaches the provider, e.g. `http://keycloak:8080/realms/temgi` in compose |
| `OIDC_CLIENT_ID` / `OIDC_CLIENT_SECRET` | required | the confidential client (`temgi-web` in the dev realm) |
| `OIDC_AUDIENCE` | `temgi` | audience every Bearer access token must carry |
| `COOKIE_SECURE` | `true` | `false` only for plain `http://localhost` |
| `ADMIN_ROLE` | `admin` | Keycloak realm role that opens the admin panel |
| `KEYCLOAK_ADMIN_CLIENT_ID` / `KEYCLOAK_ADMIN_CLIENT_SECRET` | off | read-only service account (`temgi-admin-directory` in the dev realm) the admin panel searches Keycloak groups and users with; without it admins type group paths by hand |
| `STT_URL` | off | OpenAI-compatible speech-to-text base URL, e.g. `http://localhost:8000/v1` (speaches); transcription is on only when this and `OLLAMA_URL` are set |
| `STT_MODEL` | `Systran/faster-whisper-small.en` | speech-to-text model |
| `STT_LANGUAGE` | | spoken language hint, e.g. `en` |
| `OLLAMA_URL` | off | Ollama base URL for huddle notes, e.g. `http://localhost:11434` |
| `SUMMARY_MODEL` | `llama3.2` | Ollama model that writes the notes |
| `TRANSCRIPT_GRACE_SECS` | `20` (max 120) | wait after transcription stops for the last audio chunks |

### MCP

Streamable HTTP endpoint: `http://localhost:3000/mcp`. It needs `Authorization: Bearer <access token>`
from Keycloak with audience `temgi` (`scripts/dev-token.sh` in development); without one it answers 401
pointing at `/.well-known/oauth-protected-resource`. `post_message` posts as the token's user.

Tools: `list_boards`, `list_sprints(board)`, `list_tasks(board?, status?, sprint?, priority?, label?)`, `get_task_context`, `post_message`, `pin_thread`.
If clients reach the server by a host name other than localhost, add it to `MCP_ALLOWED_HOSTS`.

### REST

| Method | Path | Body |
|---|---|---|
| GET | `/health` | returns `ok` |
| POST / GET | `/boards` | `{slug, name, channel?, columns: [{key, name}]}` (POST: admins only; GET lists the boards you may open) |
| GET / PATCH | `/boards/{slug}` | `{name?, channel?}` (`channel: ""` unlinks; PATCH: admins only) |
| PUT | `/boards/{slug}/columns` | `[{key, name}, …]` – full list, left to right |
| GET | `/sprints` | sprints of every board, grouped by board |
| POST / GET | `/boards/{slug}/sprints` | `{name, start_date, end_date, state?}` (dates `YYYY-MM-DD`) |
| GET / PATCH | `/sprints/{id}` | `{name?, start_date?, end_date?, state?}` |
| POST / GET | `/tasks` (`?board=&status=&sprint=&priority=&label=`; `status` and `sprint` need `board`) | `{board, title, description?, assignee?, status?, sprint?, priority?, labels?}` |
| GET / PATCH | `/tasks/{key}` | `{title?, description?, status?, assignee?, sprint?, priority?, labels?}` (`sprint: ""` removes, `labels` replaces the list) |
| GET / POST | `/tasks/{key}/criteria` | `{text}` – acceptance criteria, max 50 per task |
| PATCH / DELETE | `/tasks/{key}/criteria/{id}` | `{text?, done?}` |
| GET / POST | `/tasks/{key}/comments` | `{body}` (the author is the signed-in user) |
| POST | `/tasks/{key}/pins` | `{message_id}` |
| GET | `/tasks/{key}/context` | |
| POST / GET | `/channels` | `{name}` |
| POST / GET | `/channels/{name}/messages` | `{body, parent_id?}` (the author is the signed-in user) |
| GET | `/channels/{name}/call` | participants of the channel's huddle |
| GET | `/calls` | `[{channel, participants}]` of every active huddle |
| GET | `/call-config` | ICE servers for browsers |
| GET (WebSocket) | `/channels/{name}/call/ws` | huddle signaling, see below |
| GET | `/presence` | `[{id, name, status, text, since}]` of everyone online |
| GET (WebSocket) | `/presence/ws` | presence, see below |

#### Priority and labels

`priority` is `low`, `medium` (default), `high` or `urgent`. `labels` is a list of up to 10 tags of
`a-z`, `0-9` and `-` (1-30 characters); they are trimmed and lower-cased, and duplicates merge, so
`["Bug", "bug "]` is stored as `["bug"]`. `?label=` matches a whole label (`bug`, not `bugfix`).

#### Board columns

`PUT /boards/{slug}/columns` replaces the whole column list: a key present before and after keeps
its column (rename / reorder, tasks stay), a new key adds a column, a missing key removes one. A
column that still holds tasks cannot be removed (409). A task's `status` is a column key of its
board; a new task without `status` lands in the first column. Migration `0002` moves existing tasks
to a seeded `default` board whose columns mirror the old statuses; it is ordinary, editable data.

#### Sprints

A sprint belongs to a board and has a name, start and end dates and a state: `planned` (default),
`active` or `closed`. A board has at most one active sprint (a second one gives 409). A task can be
in one sprint of its own board; closed sprints accept no new tasks. A sprint's `completed_count`
counts its tasks in the board's last column, so "done" follows the column order, not a name.
Smoke check: `scripts/smoke-sprints.sh` (creates its own boards).

### Web UI routes

Two panes: channels and boards on the left, and in the center a board (`#/boards/{slug}`:
drag-and-drop between its columns, "Configure columns" edits them), a channel
(`#/channels/{name}`: messages with inline ticket previews and a composer), a sprint
(`#/boards/{slug}/sprints/{id}`: the board's columns with only that sprint's tickets, its dates,
progress and Start / Close sprint; the left rail lists the sprints of every board, grouped by board), a ticket
(`#/tasks/{key}`: description, acceptance criteria, pinned threads as linked work, comments, and a
Details card with status and sprint selects) or a huddle (`#/channels/{name}/call`).
Everything needs a signed-in user: see [Login](#login).

### Huddles (video calls)

Every channel can have one live call, opened at `#/channels/<name>/call` or with "Start huddle" in
the channel view. Media goes peer-to-peer over WebRTC between every pair of participants (mesh, at
most 6 per huddle); the server only relays signaling over the WebSocket and keeps rooms in memory,
so a restart ends every call.

Socket protocol (JSON, `type` field): the client sends `join` first (the server knows who joins from the session), then `signal {to, data}`
and `state {mic, cam, sharing}`; the server sends `welcome {peer_id, peers}`, `peer_joined`,
`peer_left`, `signal {from, data}`, `state` and `error {code}` (`room_full`, `not_found`,
`validation`, `bad_request`, `too_large`; messages are limited to 64 KB).

- Browsers allow camera and microphone only on `localhost` or over HTTPS.
- **Transcription** (optional, local, no paid API): any participant presses "Transcribe" and
  everyone in the huddle sees a banner. Each browser records only its own microphone while it is
  unmuted and uploads 15-second chunks; the server sends them to a Whisper server (`STT_URL`).
  When transcription stops or the huddle ends, Ollama (`OLLAMA_URL`) writes notes (summary,
  decisions, action items) that are posted to the channel by "Huddle notes" with an "Open
  transcript" link. Finished transcripts can be pinned to a ticket, which adds them to its
  context for MCP (`list_transcripts`, `get_transcript`, `pin_transcript`). The socket sends
  `transcription {on, by, transcript_id}` to everyone when it is switched and on join.

  ```bash
  docker compose --profile transcription up -d speaches ollama
  curl -X POST http://localhost:8000/v1/models/Systran/faster-whisper-small.en  # download the STT model
  docker compose exec ollama ollama pull llama3.2                               # download the notes model
  # then set STT_URL=http://localhost:8000/v1 and OLLAMA_URL=http://localhost:11434 and restart Temgi
  ```
- **TURN** (optional): with `TURN_SECRET` and `TURN_PUBLIC_IP` set, Temgi runs a TURN server
  over UDP in the same process, so calls also work behind strict NATs. `/call-config` hands each
  signed-in user short-lived credentials (`<expiry>:<user id>`, HMAC-SHA1, coturn's
  `use-auth-secret` format). The relay never talks to loopback, private, link-local or
  multicast addresses, nor to the server itself outside its relay ports. Setup and firewall:
  [docs/turn.md](docs/turn.md).

### Presence

Who has Temgi open right now, keyed by the signed-in user's id, so several tabs of one user are one
user. State lives in memory; after a restart
clients reconnect by themselves (backing off from 2 s to 30 s).

Statuses: `online`, `focus` and `away` are chosen by the user (kept in `localStorage`); `huddle` is
shown while any of the user's tabs is in a call. A tab idle for 10 minutes sends `away` until the next
input. When tabs disagree, the one that changed its status last wins.

Socket protocol (`/presence/ws`, JSON, `type` field): the client sends `hello {status, text?,
in_huddle?}` first, then `status {status, text?, in_huddle?}` and `ping` every 25 s; the server sends
`snapshot {users}` after hello, `presence {user}` when someone comes online or changes status (a
`status` change is echoed to its sender too), `offline {id, name}` when a user's last tab closes,
`pong` and `error {code}` (`bad_request`, `validation`, `too_large`; messages are limited to 4 KB,
`text` to 80 characters). A socket silent for 60 s is closed.

### Login

Temgi signs users in through Keycloak (any OpenID Connect provider works), ported from the BFF in
the software factory: the Temgi server is the confidential OIDC client (Authorization Code + PKCE,
`state`, `nonce`, issuer check), tokens never reach the browser, and the browser holds only an
`HttpOnly`, `SameSite=Strict` session cookie. Sessions live in memory (a restart signs everyone
out) and end after 30 minutes without activity or 8 hours after sign-in.

| Method | Path | |
|---|---|---|
| GET | `/auth/login?return_to=/path` | redirects to Keycloak; `return_to` must be a path on this origin |
| GET | `/auth/callback` | Keycloak returns here; sets the session cookie |
| GET | `/auth/me` | `{id, name, username, is_admin}` of the signed-in user, or 401 |
| POST | `/auth/logout` | ends the session; answers `{logout_url}` (Keycloak's logout page) |
| GET | `/.well-known/oauth-protected-resource` | RFC 9728 metadata for MCP clients |

Every other route but `/health` and the static UI needs the session cookie or
`Authorization: Bearer <access token>`. With the cookie, state-changing requests must send
`X-CSRF: 1` and WebSocket upgrades must come from `APP_ORIGIN`; otherwise 403. Authors of messages
and comments, huddle participants and presence come from the signed-in user, never from the request.

The dev realm (`keycloak/realm-temgi.json`) has the users `ala`, `bartek` and `celina` (password =
user name), the client `temgi-web` for the UI and `temgi-cli`, a public client that allows the
password grant for scripts and MCP. Both are for development only.

### Board access

A board is open to everyone signed in (the default, also for boards that existed before) or
restricted to the Keycloak groups and users on its list. Users with the realm role `admin`
(`ADMIN_ROLE`) see every board and alone create boards, rename them and set their access, in
**Board settings** in the user menu. Anyone who may open a board may still change its columns
and sprints. A board someone may not open, with its tasks, sprints, comments and pins, answers
404 to them over REST and MCP alike.

Groups come from the token's `groups` claim (full paths such as `/developers`) and roles from
`realm_access.roles`, read at sign-in: a membership change in Keycloak counts from the next
sign-in, a change in Board settings at once. In the dev realm Ala is an admin in `/developers`,
Bartek is in `/developers` and Celina in `/design`.

| Method | Path | Body |
|---|---|---|
| GET | `/admin/boards` | every board with `access` (`everyone` or `restricted`) and `rules` |
| POST | `/admin/boards` | `{slug, name, channel?, columns, access?, rules?}` |
| PATCH | `/admin/boards/{slug}` | `{name?, channel?, access?, rules?}`; `rules` replaces the list |
| GET | `/admin/directory/groups?q=` | Keycloak groups `[{path}]` (503 without the service account) |
| GET | `/admin/directory/users?q=` | Keycloak users `[{id, username, name}]` |

A rule is `{"kind": "group", "value": "/design"}` or `{"kind": "user", "value": "<Keycloak user id>",
"label": "celina"}`; at most 100 per board, matched exactly. Non-admins get 403 on these routes.

## License

Temgi is released under the [MIT License](LICENSE). By contributing you agree that your
contributions are licensed under the same terms.
