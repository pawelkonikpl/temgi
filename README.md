# Temgi (prototype)

Tasks + team chat in one place, with an MCP server that lets an LLM read a task's
full context: the task itself plus every chat thread pinned to it.

Tasks live on boards. Each board's columns (and therefore the valid task statuses)
are data in the database, configured through the API or the web UI, not code.

## Run

```bash
docker compose up --build        # Postgres 16 + app on http://localhost:3000
curl localhost:3000/health       # -> ok
open http://localhost:3000/      # web UI
./scripts/seed-demo.sh           # optional: demo channel #general with a conversation and tickets
```

Locally without the app container: `docker compose up -d db`, copy `.env.example` to `.env`, then `cargo run`.

## MCP

Streamable HTTP endpoint: `http://localhost:3000/mcp`

```bash
claude mcp add --transport http temgi http://localhost:3000/mcp
```

Tools: `list_boards`, `list_sprints(board)`, `list_tasks(board?, status?, sprint?)`, `get_task_context`, `post_message`, `pin_thread`.
If clients reach the server by a host name other than localhost, add it to `MCP_ALLOWED_HOSTS`.

## REST

| Method | Path | Body |
|---|---|---|
| POST / GET | `/boards` | `{slug, name, channel?, columns: [{key, name}]}` |
| GET / PATCH | `/boards/{slug}` | `{name?, channel?}` (`channel: ""` unlinks) |
| PUT | `/boards/{slug}/columns` | `[{key, name}, …]` – full list, left to right |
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

### Board columns

`PUT /boards/{slug}/columns` replaces the whole column list: a key present before and after keeps
its column (rename / reorder, tasks stay), a new key adds a column, a missing key removes one. A
column that still holds tasks cannot be removed (409). A task's `status` is a column key of its
board; a new task without `status` lands in the first column. Migration `0002` moves existing tasks
to a seeded `default` board whose columns mirror the old statuses; it is ordinary, editable data.

### Sprints

A sprint belongs to a board and has a name, start and end dates and a state: `planned` (default),
`active` or `closed`. A board has at most one active sprint (a second one gives 409). A task can be
in one sprint of its own board; closed sprints accept no new tasks. A sprint's `completed_count`
counts its tasks in the board's last column, so "done" follows the column order, not a name.
Smoke check: `scripts/smoke-sprints.sh` (creates its own boards).

## Web UI

Static files in `web/` (plain ES modules + CSS, no build step), served by the same binary at `/`
from `WEB_DIR` (default `web`). Two panes after the reference mockup: channels and boards on the
left, and in the center either a board (`#/boards/{slug}`: drag-and-drop between its configured
columns, "Configure columns" edits them) or a channel (`#/channels/{name}`: messages with inline
ticket previews and a composer). The left rail lists the open board's sprints; a sprint
(`#/boards/{slug}/sprints/{id}`) shows the board's columns with only that sprint's tickets, its dates
and progress, and Start / Close sprint. Clicking a ticket opens its detail page (`#/tasks/{key}`):
description, acceptance criteria, pinned threads as linked work, comments, and a Details card whose
status select lists the board's configured columns and a Sprint select. There is no login: the name typed
in the top bar is used as message author.

## Huddles (video calls)

Every channel can have one live call ("huddle"), opened at `#/channels/<name>/call` or with
"Start huddle" in the channel view. Media (camera, microphone, screen share) goes peer-to-peer over
WebRTC between every pair of participants (mesh, at most 6 per huddle); the server only relays
signaling over the WebSocket and keeps rooms in memory, so a restart ends every call.

Socket protocol (JSON, `type` field): the client sends `join {name}` first, then `signal {to, data}`
and `state {mic, cam, sharing}`; the server sends `welcome {peer_id, peers}`, `peer_joined`,
`peer_left`, `signal {from, data}`, `state` and `error {code}` (`room_full`, `not_found`,
`validation`, `bad_request`, `too_large`; messages are limited to 64 KB).

- Browsers allow camera and microphone only on `localhost` or over HTTPS.
- `ICE_SERVERS` (comma-separated URLs, default `stun:stun.l.google.com:19302`) is handed to browsers.
  There is no TURN server, so peers behind strict NATs may fail to connect.

## Layout

- `src/domain` – types, validation, repository contracts (no I/O)
- `src/service` – use cases shared by REST and MCP, Markdown rendering
- `src/infra/postgres` – sqlx implementations of the contracts
- `src/api/rest`, `src/api/mcp` – inbound adapters
- `web/` – browser UI (`js/api.js` is its only HTTP client, `js/views/` one file per pane or dialog,
  `js/call/` the huddle client: signaling socket, local media, WebRTC mesh)
- `migrations/` – run automatically on start
- `.github/task/` – plans and acceptance criteria (`board-ui.md`, with the reference mockups)
