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
- **Tickets with real context.** Description, acceptance criteria you can tick off, comments, and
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
docker compose up --build        # Postgres 16 + app on http://localhost:3000
./scripts/seed-demo.sh           # optional: #general with a conversation and three tickets
open http://localhost:3000/      # type your name in the top bar and start posting
```

Connect an LLM through MCP:

```bash
claude mcp add --transport http temgi http://localhost:3000/mcp
# then ask: "What is the full context of TEM-1?"
```

### Developing without the app container

```bash
docker compose up -d db          # only Postgres
cp .env.example .env
cargo run                        # migrations run on start; edit web/ and just reload the browser
```

Smoke checks against a fresh database live in `scripts/` (`smoke-rest.sh`, then `smoke-mcp.sh`
`smoke-details.sh` and `smoke-sprints.sh`; `node scripts/smoke-presence.mjs` checks the presence socket).

## Architecture

```
 browser (web/, plain ES modules)        LLM client (Claude, ...)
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
- **No build step for the UI.** `web/js/api.js` is the only HTTP client, `web/js/views/` has one
  file per pane or dialog, `web/js/call/` is the huddle client (signaling, media, WebRTC mesh).
- **Huddles are peer-to-peer.** The server only relays signaling and keeps rooms in memory; media
  never touches it.
- **Migrations** in `migrations/` run automatically on start.

| Path | What lives there |
|---|---|
| `src/domain` | types, validation, repository contracts (no I/O) |
| `src/service` | use cases shared by REST and MCP, Markdown rendering |
| `src/infra/postgres`, `src/infra/memory` | sqlx implementations, in-memory call rooms |
| `src/api/rest`, `src/api/mcp` | inbound adapters |
| `web/` | browser UI, served at `/` from `WEB_DIR` |
| `migrations/` | SQL migrations |
| `.github/task/` | plans with acceptance criteria, one per feature, plus reference mockups |

## Contributing

Contributions of any size are welcome: code, design, docs, bug reports or ideas. Read
[CONTRIBUTING.md](CONTRIBUTING.md) for the workflow (every feature starts as a short plan in
`.github/task/`) and the code rules.

### Good first issues

| Area | Idea | Where to start |
|---|---|---|
| Tests | Turn the `scripts/smoke-*.sh` checks into `cargo test` integration tests; there are no Rust tests yet | `src/domain/validate*.rs` is pure and easy to unit-test |
| Tickets | Priority and story points on tickets (sprint progress counts tickets today) | `migrations/`, `src/domain/model.rs`, `web/js/views/task-details-card.js` |
| Huddles | TURN server support so calls work behind strict NATs | `ICE_SERVERS`, `src/api/rest/calls.rs`, `docker-compose.yml` |
| Dev experience | CI workflow: `cargo fmt --check`, `cargo clippy`, build, smoke scripts against Postgres | `.github/workflows/` (does not exist yet) |

### Roadmap

- **Users and authentication**: today the name typed in the top bar is the author
- **Huddle transcripts** attached to the ticket context, so the MCP server can read decisions made in calls
- **TURN server** and an SFU for huddles larger than 6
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
| `WEB_DIR` | `web` | directory with the static UI |
| `ICE_SERVERS` | `stun:stun.l.google.com:19302` | comma-separated STUN/TURN URLs handed to browsers |
| `RUST_LOG` | | tracing filter, e.g. `info` |

### MCP

Streamable HTTP endpoint: `http://localhost:3000/mcp`

Tools: `list_boards`, `list_sprints(board)`, `list_tasks(board?, status?, sprint?)`, `get_task_context`, `post_message`, `pin_thread`.
If clients reach the server by a host name other than localhost, add it to `MCP_ALLOWED_HOSTS`.

### REST

| Method | Path | Body |
|---|---|---|
| GET | `/health` | returns `ok` |
| POST / GET | `/boards` | `{slug, name, channel?, columns: [{key, name}]}` |
| GET / PATCH | `/boards/{slug}` | `{name?, channel?}` (`channel: ""` unlinks) |
| PUT | `/boards/{slug}/columns` | `[{key, name}, …]` – full list, left to right |
| GET | `/sprints` | sprints of every board, grouped by board |
| POST / GET | `/boards/{slug}/sprints` | `{name, start_date, end_date, state?}` (dates `YYYY-MM-DD`) |
| GET / PATCH | `/sprints/{id}` | `{name?, start_date?, end_date?, state?}` |
| POST / GET | `/tasks` (`?board=&status=&sprint=`; `status` and `sprint` need `board`) | `{board, title, description?, assignee?, status?, sprint?}` |
| GET / PATCH | `/tasks/{key}` | `{title?, description?, status?, assignee?, sprint?}` (`sprint: ""` removes) |
| GET / POST | `/tasks/{key}/criteria` | `{text}` – acceptance criteria, max 50 per task |
| PATCH / DELETE | `/tasks/{key}/criteria/{id}` | `{text?, done?}` |
| GET / POST | `/tasks/{key}/comments` | `{author, body}` |
| POST | `/tasks/{key}/pins` | `{message_id}` |
| GET | `/tasks/{key}/context` | |
| POST / GET | `/channels` | `{name}` |
| POST / GET | `/channels/{name}/messages` | `{author, body, parent_id?}` |
| GET | `/channels/{name}/call` | participants of the channel's huddle |
| GET | `/calls` | `[{channel, participants}]` of every active huddle |
| GET | `/call-config` | ICE servers for browsers |
| GET (WebSocket) | `/channels/{name}/call/ws` | huddle signaling, see below |
| GET | `/presence` | `[{name, status, text, since}]` of everyone online |
| GET (WebSocket) | `/presence/ws` | presence, see below |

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
There is no login: the name typed in the top bar is used as message author.

### Huddles (video calls)

Every channel can have one live call, opened at `#/channels/<name>/call` or with "Start huddle" in
the channel view. Media goes peer-to-peer over WebRTC between every pair of participants (mesh, at
most 6 per huddle); the server only relays signaling over the WebSocket and keeps rooms in memory,
so a restart ends every call.

Socket protocol (JSON, `type` field): the client sends `join {name}` first, then `signal {to, data}`
and `state {mic, cam, sharing}`; the server sends `welcome {peer_id, peers}`, `peer_joined`,
`peer_left`, `signal {from, data}`, `state` and `error {code}` (`room_full`, `not_found`,
`validation`, `bad_request`, `too_large`; messages are limited to 64 KB).

- Browsers allow camera and microphone only on `localhost` or over HTTPS.
- There is no TURN server yet, so peers behind strict NATs may fail to connect.

### Presence

Who has Temgi open right now. Like everything else it is keyed by the name typed in the top bar (no
accounts yet), so several tabs with one name are one user. State lives in memory; after a restart
clients reconnect by themselves (backing off from 2 s to 30 s).

Statuses: `online`, `focus` and `away` are chosen by the user (kept in `localStorage`); `huddle` is
shown while any of the user's tabs is in a call. A tab idle for 10 minutes sends `away` until the next
input. When tabs disagree, the one that changed its status last wins.

Socket protocol (`/presence/ws`, JSON, `type` field): the client sends `hello {name, status, text?,
in_huddle?}` first, then `status {status, text?, in_huddle?}` and `ping` every 25 s; the server sends
`snapshot {users}` after hello, `presence {user}` when someone comes online or changes status (a
`status` change is echoed to its sender too), `offline {name}` when a user's last tab closes,
`pong` and `error {code}` (`bad_request`, `validation`, `too_large`; messages are limited to 4 KB,
`text` to 80 characters). A socket silent for 60 s is closed.

## License

No license has been chosen yet. Until one is added, please open an issue before contributing so we
can agree on terms.
