# Prototyp serwera MCP Temgi w Rust

Status: approved

## Cel
Sprawdzić rdzeń wartości Temgi: zadania i czat w jednym miejscu, a LLM czyta przez MCP pełny "kontekst zadania" (zadanie + przypięte do niego wątki z czatu). Bez UI, bez wideo, bez logowania.

## Definicje
- **Zadanie (task)**: `id` (UUID), `key` w formacie `TEM-<n>` nadawany kolejno od 1, `title` (niepusty po przycięciu, maks. 200 znaków), `description` (może być pusty), `status` ∈ {`todo`, `in_progress`, `done`}, domyślnie `todo`, `assignee` (opcjonalny tekst), `created_at`, `updated_at`.
- **Kanał (channel)**: `id`, `name` – unikalny, pasuje do `^[a-z0-9][a-z0-9-]{0,49}$` (np. `backend`, `team-1`).
- **Wiadomość (message)**: `id`, `channel_id`, `author` (niepusty tekst; w prototypie bez uwierzytelniania), `body` (niepusty po przycięciu, maks. 4000 znaków), `parent_id` (opcjonalny), `created_at`.
- **Wątek (thread)**: wiadomość główna (`parent_id = NULL`) plus wszystkie wiadomości z `parent_id` = jej id. Odpowiedź może wskazywać tylko wiadomość główną z tego samego kanału (bez zagnieżdżania).
- **Przypięcie (pin)**: para (zadanie, wiadomość główna wątku). Para jest unikalna; przypięcie tej samej pary drugi raz nic nie zmienia (idempotentne).
- **Kontekst zadania**: dane zadania + lista przypiętych wątków (każdy: kanał, wiadomość główna, odpowiedzi rosnąco po `created_at`), wątki rosnąco po czasie przypięcia. Zwracany jako JSON i jako czytelny Markdown dla LLM.

## Założenia i gwarancje
- Baza: PostgreSQL 16 przez sqlx, migracje uruchamiane przy starcie. Połączenie z `DATABASE_URL` (wymagane).
- Uruchomienie: `docker compose up` startuje dwa kontenery, `db` (postgres:16) i `app` (obraz z wieloetapowego `Dockerfile`), aplikacja czeka na gotowość bazy (healthcheck) i słucha na porcie 3000.
- Numeracja kluczy `TEM-<n>` z sekwencji Postgresa, więc równoległe tworzenie zadań nie daje duplikatów.
- Logika domenowa nie zależy od sqlx ani axum: definiuje kontrakty (`TaskRepo`, `ChatRepo`), a warstwa Postgres je implementuje.
- REST i MCP korzystają z tych samych serwisów domenowych, więc dają te same wyniki i te same błędy walidacji.
- Błędy: walidacja → HTTP 400 / błąd narzędzia MCP z komunikatem; brak obiektu → HTTP 404 / błąd narzędzia MCP.

## Interfejsy
REST (JSON):
- `POST /tasks`, `GET /tasks?status=`, `GET /tasks/{key}`, `PATCH /tasks/{key}` (title, description, status, assignee)
- `POST /channels`, `GET /channels`
- `POST /channels/{name}/messages` (author, body, opcjonalnie parent_id), `GET /channels/{name}/messages`
- `POST /tasks/{key}/pins` (message_id), `GET /tasks/{key}/context`

MCP (rmcp, transport streamable HTTP pod `/mcp` na tym samym serwerze):
- `list_tasks(status?)` – lista zadań (key, title, status, assignee)
- `get_task_context(task_key)` – kontekst zadania w Markdown
- `post_message(channel, author, body, parent_id?)` – zwraca id wiadomości
- `pin_thread(task_key, message_id)` – przypina wątek do zadania

## Kryteria akceptacji

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| 1 | `POST /tasks` `{"title":"Login"}` na pustej bazie | 201, `key = TEM-1`, `status = todo` | pozytywny |
| 2 | Drugie zadanie | `key = TEM-2` | pozytywny |
| 3 | `POST /tasks` z `title` = `"   "` albo bez `title` | 400, nic nie zapisane | negatywny |
| 4 | `title` dłuższy niż 200 znaków | 400 | brzegowy |
| 5 | `PATCH /tasks/TEM-1` `{"status":"blocked"}` | 400 (nieznany status) | negatywny |
| 6 | `GET /tasks/TEM-999` | 404 | negatywny |
| 7 | `GET /tasks?status=done` gdy brak takich | 200, `[]` | brzegowy |
| 8 | `POST /channels` `{"name":"backend"}`, potem drugi raz to samo | 201, potem 409 | negatywny |
| 9 | Kanał o nazwie `Backend` albo `a b` | 400 | negatywny |
| 10 | Wiadomość do nieistniejącego kanału | 404 | negatywny |
| 11 | Odpowiedź z `parent_id` wskazującym odpowiedź (nie wiadomość główną) albo wiadomość z innego kanału | 400 | negatywny |
| 12 | `POST /tasks/TEM-1/pins` z id wiadomości głównej | 201; drugie takie samo wywołanie → 200, nadal jedno przypięcie | brzegowy |
| 13 | Przypięcie id odpowiedzi (nie wiadomości głównej) | 400 | negatywny |
| 14 | `GET /tasks/TEM-1/context` z jednym przypiętym wątkiem (1 główna + 2 odpowiedzi) | JSON z zadaniem i 1 wątkiem z 2 odpowiedziami w kolejności czasu | pozytywny |
| 15 | Kontekst zadania bez przypięć | zadanie + pusta lista wątków, Markdown mówi „brak przypiętych wątków” | brzegowy |
| 16 | Klient MCP: `tools/list` | dokładnie 4 narzędzia: `list_tasks`, `get_task_context`, `post_message`, `pin_thread` ze schematami wejścia | pozytywny |
| 17 | MCP `post_message` → `pin_thread` → `get_task_context` | Markdown zawiera tytuł zadania i treść wysłanej wiadomości | pozytywny |
| 18 | MCP `get_task_context("TEM-999")` | wynik z `isError: true` i komunikatem „task not found” | negatywny |
| 19 | 20 równoległych `POST /tasks` | 20 zadań, 20 różnych kluczy | brzegowy |
| 20 | `docker compose up --build` na czystej maszynie | oba kontenery działają, `GET /health` → 200, migracje wykonane | pozytywny |
| 21 | Restart `docker compose down && up` (bez `-v`) | dane zadań zachowane (wolumen) | brzegowy |
| 22 | `cargo build`, `cargo clippy -- -D warnings`, `cargo test` (testy na Postgresie z compose) | bez błędów i ostrzeżeń | pozytywny |

## Poza zakresem
UI, wideo (LiveKit), konta i uwierzytelnianie, uprawnienia, SQLite, deployment poza lokalnym Dockerem, WebSockety/real-time, wyszukiwanie, edycja i usuwanie wiadomości, odpinanie, transport stdio.

## Uwagi do implementacji
Rust 1.97, axum 0.8, sqlx 0.9 (Postgres), rmcp 3.x (serwer, streamable HTTP), tokio, serde, uuid, chrono, thiserror. Układ modułów (każdy plik < 300 linii):
1. `src/domain/` – typy, walidacja, błędy, kontrakty `TaskRepo` / `ChatRepo` (traity)
2. `src/service/` – `TaskService`, `ChatService`, `ContextService` (logika, w tym budowa kontekstu i Markdown)
3. `src/infra/postgres/` – implementacje repozytoriów + `migrations/`
4. `src/api/rest/` – handlery axum, mapowanie błędów na HTTP
5. `src/api/mcp/` – serwer rmcp z 4 narzędziami
6. `src/main.rs` – składanie zależności, start serwera na `PORT` (domyślnie 3000), `GET /health`
7. `Dockerfile` (wieloetapowy: build `rust:1.97`, runtime `debian:bookworm-slim`), `docker-compose.yml` (app + db + wolumen), `.env.example`

Ryzyko: API rmcp 3.x mogło się zmienić względem znanych przykładów; sprawdzę je w źródłach crate przed implementacją. Otwarte pytanie: czy klucz zadania ma mieć prefiks konfigurowalny per projekt (teraz stały `TEM`).
