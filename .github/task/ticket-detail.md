# Widok szczegółów zadania (pełna strona)

Status: approved

## Cel
Kliknięcie zadania otwiera pełny widok szczegółów w środkowym panelu według makiety `.github/task/ticket-detail-mockup.html`. Zastępuje on obecne okno modalne. Status w tym widoku pochodzi z kolumn tablicy zadania, nie z listy w makiecie.

## Definicje
- **Widok zadania**: trasa `#/tasks/{key}` (np. `#/tasks/TEM-3`), `store.view = 'task'`. Klik karty na tablicy, klucza `TEM-n` w czacie albo „Open ticket” prowadzi do tej trasy. Okno modalne znika.
- **Kryterium akceptacji (criterion)**: `id` (UUID), `text` (niepusty po przycięciu, maks. 300 znaków), `done` (bool, domyślnie `false`), `position` (kolejność dodania). Należy do jednego zadania, a jedno zadanie ma maks. 50 kryteriów. „Postęp” to „k of n done”, gdzie k to liczba kryteriów z `done = true`.
- **Komentarz (comment)**: `id`, `author` (niepusty, maks. 200 znaków, tak jak autor wiadomości), `body` (niepusty po przycięciu, maks. 4000 znaków), `created_at`. Należy do jednego zadania, a komentarze są posortowane rosnąco po czasie. Komentarz to nie to samo co wiadomość na kanale: nie trafia na żaden kanał.
- **Powiązana praca (linked work)**: wątki czatu przypięte do zadania (już istnieją, `task_pins`). Każdy wątek pokazuje `#kanał`, liczbę odpowiedzi i link „Open” do kanału. PR-y nie istnieją w backendzie, więc nie są pokazywane.
- **Link do zadania**: `<origin>/#/tasks/{key}`. „Copy link” kopiuje go do schowka.

## Co dodaję, a co ukrywam (pola z makiety)
| Element makiety | Decyzja | Źródło |
|---|---|---|
| Powrót „← <tablica> board”, klucz, pill statusu | pokazuję | `task.board`, `task.status_name` |
| Copy link | pokazuję | `location` |
| Start huddle | pokazuję, gdy tablica zadania ma podpięty kanał; prowadzi do `#/channels/{kanał}/call` (huddle z PR #1) | `board.channel` |
| Tytuł, „Opened <data> · Updated <względnie> · Linked to #kanał” | pokazuję bez „by <osoba>” (zadanie nie ma autora) | `created_at`, `updated_at`, `board.channel` |
| Opis | pokazuję (tylko odczyt) | `description` |
| Kryteria akceptacji z checkboxami | **dodaję do backendu**: lista, dodawanie, odhaczanie, usuwanie | nowa tabela |
| Linked work | pokazuję przypięte wątki; PR-y ukryte | `/tasks/{key}/context` |
| Komentarze + composer „Post comment” | **dodaję do backendu** | nowa tabela |
| Details → Status | select z kolumn tablicy, zapis przez `PATCH /tasks/{key}` | `board.columns` |
| Details → Assignee | pokazuję + edycja w miejscu (pusty = Unassigned) | `assignee` |
| Details → Sprint | zastępuję polem „Board” (nazwa tablicy, link) | `board` |
| Details → Channel | pokazuję, gdy jest | `board.channel` |
| Priority, Story points, Labels | **ukrywam** (nie ma ich w backendzie; mogę dodać osobną zmianą) | – |

## Interfejsy
REST (nowe):
- `GET /tasks/{key}/criteria` → lista; `POST /tasks/{key}/criteria` `{text}` → 201
- `PATCH /tasks/{key}/criteria/{id}` `{text?, done?}` → 200; `DELETE /tasks/{key}/criteria/{id}` → 204
- `GET /tasks/{key}/comments` → lista; `POST /tasks/{key}/comments` `{author, body}` → 201

MCP: bez nowych narzędzi, ale Markdown z `get_task_context` dostaje sekcje „Acceptance criteria” (`- [x] …`) i „Comments”, żeby LLM widział pełny kontekst.

Migracja `0003_task_details.sql`: tabele `task_criteria` i `task_comments` (FK do `tasks`, indeksy po `task_id`).

## Kryteria akceptacji

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| D1 | `POST /tasks/TEM-1/criteria` `{"text":"Benchmark ok"}` | 201, `done=false`; `GET` zwraca je na końcu listy | pozytywny |
| D2 | `text` = `"  "` albo 301 znaków | 400 | negatywny |
| D3 | 51. kryterium dla zadania | 400 | brzegowy |
| D4 | `PATCH …/criteria/{id}` `{"done":true}` | 200, `done=true` | pozytywny |
| D5 | `PATCH`/`DELETE` z id kryterium innego zadania albo nieistniejącym | 404 | negatywny |
| D6 | `POST /tasks/TEM-999/criteria` albo `/comments` | 404 | negatywny |
| D7 | `POST /tasks/TEM-1/comments` `{"author":"ann","body":"hi"}` | 201; `GET` zwraca komentarze rosnąco po czasie | pozytywny |
| D8 | Komentarz z pustym `author` lub `body` | 400 | negatywny |
| D9 | MCP `get_task_context` zadania z 1 kryterium (done) i 1 komentarzem | Markdown zawiera `- [x] …` i treść komentarza | pozytywny |
| D10 | Klik karty na tablicy | adres `#/tasks/TEM-n`, środek pokazuje widok zadania w układzie z makiety (treść + karta Details 320 px) | pozytywny |
| D11 | Select statusu w Details | opcje = kolumny tablicy zadania w ich kolejności; zmiana zapisuje się, pill w nagłówku się aktualizuje | pozytywny |
| D12 | Odhaczenie kryterium / dodanie / usunięcie | zapis w API, licznik „k of n done” się aktualizuje, po przeładowaniu stan zostaje | pozytywny |
| D13 | „Post comment” bez nazwy użytkownika w pasku | przycisk nieaktywny z podpowiedzią; z nazwą komentarz pojawia się na liście | brzegowy |
| D14 | Tablica zadania bez kanału | brak „Start huddle”, „Linked to” i wiersza „Channel” | brzegowy |
| D15 | `#/tasks/TEM-9999` | „Ticket TEM-9999 not found” w środku, bez wyjątku w konsoli | negatywny |
| D16 | „← <tablica> board” | wraca do `#/boards/{slug}` | pozytywny |
| D17 | `grep` w `web/` dla `Priority`, `Story points`, `LAT-`, `PR #` | brak trafień | negatywny |
| D18 | `cargo clippy -D warnings`, smoke REST/MCP rozszerzone o D1–D9 | bez błędów | pozytywny |

## Poza zakresem
Edycja tytułu i opisu, priorytet, punkty, etykiety, sprinty, PR-y, edycja i usuwanie komentarzy, @wzmianki, zmiana kolejności kryteriów, odświeżanie na żywo.

## Uwagi do implementacji
1. `migrations/0003_task_details.sql`.
2. `src/domain/details.rs` (typy `Criterion`, `NewCriterion`, `CriterionPatch`, `Comment`, `NewComment`) + walidacja w `validate_details.rs`, kontrakt `TaskDetailsRepo` w `ports.rs`.
3. `src/service/details.rs` (`TaskDetailsService`, rozwiązuje klucz zadania przez `TaskRepo`, pilnuje limitu 50), rozszerzenie `ContextService` i `markdown.rs`.
4. `src/infra/postgres/details.rs`, `src/api/rest/details.rs` + trasy.
5. `web/`: `views/task-view.js` (układ i nagłówek), `views/task-criteria.js`, `views/task-comments.js`, `views/task-details-card.js`; usunięcie `task-modal.js`; trasa w `main.js`; `api.js` + akcje; CSS `task.css`.
6. Smoke testy, README.
