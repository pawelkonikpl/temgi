# Sprinty na tablicach

Status: approved

## Cel
Makieta ma w lewym panelu sekcję „Sprints” i nagłówek sprintu („Dec 9 – Dec 20 · 18 of 34 pts completed”), a backend nie zna sprintów. Dodaję sprinty jako dane należące do tablicy, przypisywanie do nich zadań oraz widok tablicy zawężony do jednego sprintu. Kolumny dalej są konfigurowane per tablica.

## Definicje
- **Sprint**: należy do jednej tablicy. `id` (UUID), `name` (niepusty po przycięciu, maks. 100 znaków, np. „Sprint 31”), `start_date` i `end_date` (daty `YYYY-MM-DD`, bez godziny, `end_date >= start_date`, sprint jednodniowy jest poprawny), `state`, `created_at`.
- **Stan sprintu (`state`)**: dokładnie jedna z wartości `planned`, `active`, `closed`. Nowy sprint bez podanego stanu jest `planned`. Etykiety w UI: „Planned”, „Active”, „Closed”.
- **Aktywny sprint**: sprint w stanie `active`. Tablica ma **co najwyżej jeden** aktywny sprint (wymusza to unikalny indeks częściowy w bazie). Przejścia stanów są dowolne (także powrót z `closed`), byle nie powstał drugi aktywny sprint na tej samej tablicy.
- **Zadanie w sprincie**: zadanie ma opcjonalne pole `sprint` (UUID sprintu lub `null`). Sprint musi należeć do tablicy zadania. Zadanie jest w co najwyżej jednym sprincie. Zadanie bez sprintu jest dalej widoczne na zwykłym widoku tablicy.
- **Przypisanie do sprintu**: `PATCH /tasks/{key}` z `"sprint": "<uuid>"` przypisuje, `"sprint": ""` zdejmuje (tak jak `channel: ""` przy tablicy), brak pola nic nie zmienia. Do sprintu `closed` nie da się przypisać zadania (400); zadania już w nim są zostają.
- **Zadanie ukończone (completed)**: zadanie leży w **ostatniej kolumnie** swojej tablicy (największa `position`). Nie ma w kodzie żadnej nazwy kolumny „done”, więc ukończenie wynika wyłącznie z kolejności kolumn.
- **Zadanie aktywne (active ticket)**: zadanie w sprincie, które nie jest ukończone.
- **Nagłówek sprintu**: `<nazwa sprintu> · <nazwa tablicy>` jako `h1`, pod nim `<start> – <koniec> · k of n tickets completed · a active tickets`, gdzie n = liczba zadań w sprincie, k = ukończone, a = aktywne; daty w formacie „Dec 9”, z rokiem tylko gdy sprint przechodzi przez granicę roku. Punktów (story points) nie ma w backendzie, więc liczę zadania, nie punkty (patrz „Poza zakresem”).
- **Widok sprintu**: trasa `#/boards/{slug}/sprints/{id}`. Pokazuje kolumny tablicy, ale tylko zadania z tym sprintem. Chipy filtrów, wyszukiwarka i przenoszenie między kolumnami działają jak na tablicy. „Create ticket” w widoku sprintu tworzy zadanie od razu przypisane do tego sprintu.
- **Sekcja „Sprints” w lewym panelu** (rewizja 2, zgłoszenie „jak klikam inny board to znikają mi sprinty”): sprinty **wszystkich tablic**, zawsze widoczne niezależnie od otwartej tablicy czy kanału. Pogrupowane po tablicy (podtytuł z nazwą tablicy, tablice w kolejności z sekcji „Boards”, pomijane tablice bez sprintów); w grupie kolejność: aktywny, potem `planned` rosnąco po `start_date`, potem `closed` malejąco po `end_date`. Wiersz: „<nazwa> · <Etykieta stanu>”, ikona `view_kanban` dla otwartego sprintu, `schedule` dla pozostałych. Przycisk `+` otwiera formularz nowego sprintu (tablica – domyślnie otwarta, nazwa, start, koniec). Brak sprintów nigdzie → „No sprints yet”.
- **Zmiana stanu w UI**: w nagłówku widoku sprintu przycisk „Start sprint” (gdy `planned`) albo „Close sprint” (gdy `active`). Dla `closed` brak przycisku.

## Interfejsy
REST (nowe / zmienione):
- `GET /sprints` → sprinty wszystkich tablic, po tablicach (kolejność tworzenia tablic), w tablicy jak niżej.
- `GET /boards/{slug}/sprints` → lista w kolejności z sekcji nawigacji; każdy sprint ma też `task_count` i `completed_count`.
- `POST /boards/{slug}/sprints` `{name, start_date, end_date, state?}` → 201.
- `PATCH /sprints/{id}` `{name?, start_date?, end_date?, state?}` → 200.
- `GET /tasks?board=…&sprint=<id>` → zadania sprintu (sprint musi należeć do tej tablicy, inaczej 400).
- `Task` dostaje pole `sprint: uuid | null`; `NewTask` i `TaskPatch` dostają `sprint?`.

MCP: nowe narzędzie `list_sprints(board)`; `list_tasks` dostaje argument `sprint?`; Markdown z `get_task_context` pokazuje „Sprint: <nazwa>” gdy jest.

Migracja `0004_sprints.sql` (numer 0003 rezerwuje zmiana „ticket detail”): tabela `sprints` (FK do `boards`, `CHECK` na stan i daty, unikalny indeks częściowy `(board_id) WHERE state = 'active'`), kolumna `tasks.sprint_id` z FK złożonym `(board_id, sprint_id)` → `sprints(board_id, id)`, żeby baza sama pilnowała, że sprint jest z tej samej tablicy.

## Warunki wstępne i gwarancje
- Serwis waliduje wejście przed repozytorium; repozytorium zamienia naruszenie unikalnego indeksu aktywnego sprintu na `Conflict` (409).
- Po każdej operacji: na tablicy jest ≤ 1 aktywny sprint; każde zadanie ze sprintem ma sprint z własnej tablicy.
- Istniejące zadania po migracji mają `sprint = null`; istniejące endpointy zwracają to samo co wcześniej plus pole `sprint`.

## Kryteria akceptacji

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| S1 | `POST /boards/default/sprints` `{"name":"Sprint 31","start_date":"2026-12-09","end_date":"2026-12-20"}` | 201, `state = "planned"` | pozytywny |
| S2 | `name` = `"  "`, 101 znaków, `end_date` przed `start_date`, data `"2026-13-01"`, `state` = `"done"` | 400 dla każdego, nic nie zapisane | negatywny |
| S3 | `start_date = end_date` | 201 | brzegowy |
| S4 | `POST /boards/nope/sprints` | 404 | negatywny |
| S5 | `PATCH /sprints/{id}` `{"state":"active"}`, gdy tablica nie ma aktywnego | 200, `state = "active"` | pozytywny |
| S6 | Drugi sprint tej samej tablicy → `active` | 409, stan bez zmian | negatywny |
| S7 | Aktywny sprint na tablicy A i drugi aktywny na tablicy B | oba 200 (limit jest per tablica) | brzegowy |
| S8 | `PATCH /tasks/TEM-n` `{"sprint":"<id sprintu z tej tablicy>"}` | 200, `sprint` = id | pozytywny |
| S9 | `PATCH` z id sprintu innej tablicy / nieistniejącym / `"abc"` | 400 / 404 / 400 | negatywny |
| S10 | `PATCH` z `{"sprint":""}` | 200, `sprint = null` | pozytywny |
| S11 | Przypisanie do sprintu `closed` | 400 | negatywny |
| S12 | `GET /tasks?board=default&sprint=<id>` | tylko zadania tego sprintu; `[]` gdy brak | pozytywny |
| S13 | `GET /tasks?sprint=<id>` bez `board` albo z innym `board` | 400 | negatywny |
| S14 | Sprint z 3 zadaniami, 1 w ostatniej kolumnie; potem `PUT …/columns` dodaje nową kolumnę na końcu | `completed_count` 1, po zmianie kolumn 0 (ukończenie liczone z kolejności, nie z nazwy) | brzegowy |
| S15 | `GET /boards/default/sprints` | kolejność: active, planned po `start_date` rosnąco, closed po `end_date` malejąco | pozytywny |
| S16 | `POST /tasks` `{"board":"default","title":"X","sprint":"<id>"}` | 201, zadanie w sprincie | pozytywny |
| S17 | UI: tablica z 2 sprintami (active, planned) | lewy panel ma sekcję „Sprints” z „Sprint 31 · Active” i „Sprint 32 · Planned”; klik → `#/boards/default/sprints/{id}` | pozytywny |
| S18 | UI: widok sprintu 9–20 grudnia, 3 zadania, 1 ukończone | `h1` „Sprint 31 · Default board”, podtytuł „Dec 9 – Dec 20 · 1 of 3 tickets completed · 2 active tickets”; kolumny tablicy, tylko zadania sprintu | pozytywny |
| S19 | UI: „Create ticket” w widoku sprintu | nowe zadanie ma `sprint` = otwarty sprint i pojawia się w widoku | pozytywny |
| S20 | UI: „Start sprint” przy innym aktywnym sprincie | toast z błędem 409, nic się nie zmienia | negatywny |
| S21 | UI: sprint bez zadań | podtytuł „… · 0 of 0 tickets completed · 0 active tickets”, puste kolumny, bez wyjątku w konsoli | brzegowy |
| S22 | UI: `#/boards/default/sprints/<nieistniejący id>` | „Sprint not found” w środku, bez wyjątku | negatywny |
| S23 | UI: przypisanie zadania do sprintu z widoku zadania (select „Sprint”: „— none —” + sprinty tablicy bez `closed`) | zapis przez `PATCH`, zadanie pojawia się w widoku sprintu | pozytywny |
| S24 | MCP `list_sprints(board:"default")`; `list_tasks(board, sprint)` | lista sprintów; tylko zadania sprintu | pozytywny |
| S27 | Sprinty na tablicach A i B; klik tablicy B, potem kanału | sekcja „Sprints” dalej pokazuje grupy A i B; podświetlony jest tylko otwarty sprint | pozytywny |
| S28 | `GET /sprints` przy dwóch tablicach ze sprintami | 200, sprinty obu tablic, najpierw całej pierwszej tablicy | pozytywny |
| S25 | `grep -rn "pts\|Story points" web/js` | brak trafień | negatywny |
| S26 | `cargo clippy -- -D warnings`, `scripts/smoke-rest.sh` rozszerzony o S1–S16 | bez błędów | pozytywny |

## Poza zakresem
Story points i priorytety, usuwanie sprintów, przenoszenie niedokończonych zadań przy zamykaniu sprintu, „Sprint insights”, burndown, widok backlogu (zadania bez sprintu jako osobna lista), automatyczne zmiany stanu po datach, przenoszenie zadań między tablicami.

## Uwagi do implementacji
Każdy plik < 300 linii, nowy kod w nowych modułach (R1, R2).
1. `migrations/0004_sprints.sql`.
2. `src/domain/sprint.rs` (`Sprint`, `SprintState`, `NewSprint`, `SprintPatch`) + `validate_sprint.rs`; kontrakt `SprintRepo` w `ports.rs`; `sprint` w `Task`, `NewTask`, `TaskPatch`, `TaskFilter`.
3. `src/service/sprints.rs` (`SprintService`); `TaskService` sprawdza sprint przez `SprintRepo` (ta sama tablica, nie `closed`).
4. `src/infra/postgres/sprints.rs`, zmiany w `infra/postgres/tasks.rs`; `src/api/rest/sprints.rs` + trasy; MCP `list_sprints` i argument `sprint`.
5. `web/`: `api.js`, `store.js` (`sprints`, `sprint`), `actions.js` (lub nowy `sprint-actions.js`), `views/sprint-nav.js` (sekcja w lewym panelu), `views/sprint-header.js` (nagłówek i Start/Close), `views/sprint-select.js` (select do widoku zadania), trasa w `main.js`, filtr zadań w `views/board.js`.
6. Smoke testy, README.

Ryzyko konfliktów: równolegle powstaje widok zadania (`#/tasks/TEM-n`, plan `ticket-detail.md`) i skrypt z danymi demo. Select „Sprint” (S23) jest osobnym komponentem `sprint-select.js`, który podpinam do karty „Details” widoku zadania, jeśli ta zmiana wejdzie do `main` przede mną, a w przeciwnym razie do obecnego okna modalnego. Migracja ma numer 0004.
