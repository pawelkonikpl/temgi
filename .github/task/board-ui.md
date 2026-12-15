# Konfigurowalna tablica (kolumny z bazy) + web UI według makiety

Status: approved

## Cel
Statusy zadań przestają być zaszytą w kodzie listą (`todo` / `in_progress` / `done`). Każda tablica ma własne, edytowalne kolumny zapisane w bazie i dostępne przez API. Na tym powstaje web UI w układzie z makiety (`.github/task/board-ui-mockup.html`): lewy panel nawigacji, środkowa tablica kanban, prawy panel czatu.

## Definicje
- **Tablica (board)**: `id` (UUID), `slug` – unikalny, `^[a-z0-9][a-z0-9-]{0,49}$` (np. `sprint-31`), `name` (niepusty po przycięciu, maks. 100 znaków), `channel` – opcjonalna nazwa istniejącego kanału, którego czat pokazuje się obok tablicy, `columns` – uporządkowana lista kolumn, `created_at`.
- **Kolumna (column)**: należy do jednej tablicy. `key` – `^[a-z0-9][a-z0-9_-]{0,49}$`, unikalny w obrębie tablicy (np. `in_review`), `name` (niepusty po przycięciu, maks. 50 znaków, np. „In Review”), `position` – kolejność od lewej, nadawana z kolejności na liście (0, 1, 2…). Tablica ma od 1 do 20 kolumn.
- **Status zadania**: klucz kolumny, w której zadanie leży, na jego tablicy. Poprawny status to wyłącznie klucz istniejącej kolumny tej tablicy. W kodzie nie ma żadnej listy dozwolonych statusów.
- **Zadanie (task)**: jak dotąd, plus `board` (slug tablicy, wymagany, niezmienny po utworzeniu). `status` jak wyżej. Nowe zadanie bez podanego statusu trafia do pierwszej kolumny (najmniejsza `position`).
- **Konfiguracja kolumn**: zastąpienie całej listy kolumn tablicy nową listą `[{key, name}]`. Klucz obecny na starej i nowej liście = ta sama kolumna (zmiana nazwy i/lub pozycji, zadania zostają). Klucz tylko na nowej liście = nowa kolumna. Klucz tylko na starej liście = usunięcie kolumny, dozwolone tylko gdy nie ma w niej zadań.
- **Domyślna tablica z migracji**: migracja tworzy tablicę `default` („Default board”) z kolumnami `todo`/„To Do”, `in_progress`/„In Progress”, `done`/„Done” tylko po to, żeby przenieść istniejące zadania z obecnej kolumny `status`. To dane w bazie, nie wartości w kodzie: można je zmienić przez API jak każdą inną tablicę. Kod aplikacji nie odwołuje się do slugu `default` ani do tych kluczy.

## Założenia i gwarancje
- Migracja `0002_boards.sql` działa na bazie z danymi z `0001`: każde istniejące zadanie dostaje tablicę `default` i kolumnę o kluczu równym jego starej wartości `status`. Po migracji znika `CHECK (status IN …)`.
- Integralność w bazie: zadanie wskazuje kolumnę przez klucz obcy (`column_id`), a kolumna musi należeć do tablicy zadania. Usunięcie kolumny z zadaniami blokuje też baza (FK `ON DELETE RESTRICT`), nie tylko walidacja.
- Zamiana kolumn jest atomowa (jedna transakcja): albo cała nowa lista, albo nic.
- Warstwy jak dotąd: domena (typy, walidacja, kontrakt `BoardRepo`) bez I/O, serwis `BoardService`, implementacja Postgres, REST i MCP korzystają z tych samych serwisów.
- Błędy: walidacja → 400, brak obiektu → 404, konflikt (zajęty slug, kolumna z zadaniami) → 409, w MCP odpowiednio błąd narzędzia.
- UI to statyczne pliki serwowane przez ten sam serwer pod `/` (stos opisany niżej). Wszystko, co UI pokazuje, pochodzi z API; w kodzie UI nie ma nazw kolumn, tablic ani kanałów.

## Interfejsy
REST (nowe i zmienione):
- `GET /boards` – lista tablic (slug, name, channel, columns)
- `POST /boards` `{slug, name, channel?, columns:[{key,name}]}` – 201
- `GET /boards/{slug}` – tablica z kolumnami w kolejności
- `PATCH /boards/{slug}` `{name?, channel?}` – zmiana nazwy / podpiętego kanału (`channel: ""` odpina)
- `PUT /boards/{slug}/columns` `[{key,name}, …]` – zastąpienie konfiguracji kolumn (definicja wyżej), zwraca tablicę
- `GET /tasks?board=&status=` – filtr po tablicy i kluczu kolumny; `status` bez `board` → 400 (klucz ma sens tylko w obrębie tablicy)
- `POST /tasks` `{board, title, description?, assignee?, status?}`
- `PATCH /tasks/{key}` – `status` walidowany względem kolumn tablicy zadania
- Zadanie w JSON: dodatkowe pole `board` (slug); `status` = klucz kolumny.

MCP:
- `list_tasks(board?, status?)` – jak REST; w wyniku `[status]` to nazwa kolumny
- nowe narzędzie `list_boards()` – tablice z kolumnami (klucz i nazwa), żeby LLM wiedział, jakie statusy istnieją
- Markdown kontekstu zadania pokazuje tablicę i nazwę kolumny.

## Web UI
Stos: czysty JavaScript (moduły ES, bez kroku budowania) + własny CSS z kolorami i odstępami przejętymi z makiety, serwowany przez axum (`tower-http` `ServeDir`) z katalogu `web/`. Powód: zero Node/npm w Dockerze i w dev, jeden proces, a moduły ES pozwalają trzymać małe pliki. Tailwind z CDN z makiety odpada, bo to skrypt z zewnątrz i nie jest do użytku poza prototypowaniem.

Układ (jak w makiecie, bez elementów, których backend nie ma):
- Pasek górny: nazwa aplikacji, pole nazwy użytkownika (zapisywane w `localStorage`, używane jako `author` wiadomości, bo nie ma logowania).
- Lewy panel: lista kanałów (`GET /channels`) z przyciskiem „+”, lista tablic (`GET /boards`) z przyciskiem „+”. Klik zmienia aktywną tablicę/kanał; aktywna tablica w adresie (`#/boards/{slug}`).
- Środek: nagłówek tablicy (nazwa, etykieta „Synced with #kanał” gdy jest podpięty, licznik zadań), przyciski „Create ticket” i „Configure columns”; filtry „All tickets (n)” i „Unassigned (n)”; kolumny generowane z `board.columns` z licznikiem i przyciskiem „+” (nowe zadanie w tej kolumnie). Karta: klucz `TEM-n`, tytuł, pierwsza linia opisu, assignee. Przeciągnięcie karty do innej kolumny → `PATCH /tasks/{key}` `{status}`; przy błędzie karta wraca i pokazuje się komunikat.
- Okno „Configure columns”: lista kolumn z edycją nazwy, dodawaniem (klucz + nazwa), usuwaniem i przesuwaniem w górę/dół; „Save” → `PUT /boards/{slug}/columns`; błąd 409/400 wyświetlany w oknie bez utraty edycji.
- Prawy panel: czat kanału podpiętego do tablicy (albo wybranego w lewym panelu): wiadomości główne z liczbą odpowiedzi, pole wysyłki. Klucze `TEM-n` w treści podświetlone; klik otwiera szczegóły zadania (tytuł, opis, kolumna, assignee) w panelu bocznym.
- Pominięte, bo nie ma ich w backendzie: huddle/wideo, priorytety, punkty, sprinty z datami, powiadomienia, wyszukiwarka, obecność online, awatary ze zdjęć (zamiast nich inicjały).

## Rewizja 2: wygląd 1:1 z makietą

Poprawka po przeglądzie: UI ma wyglądać jak makieta, nie tylko mieć jej układ. Backend się nie zmienia, kolumny nadal pochodzą z API.

### Definicje
- **Zgodność z makietą**: te same tokeny co w konfiguracji Tailwinda makiety, czyli kolory (`light-*`, `accent-*`, `border-subtle`), promienie (4/6/8/12 px), odstępy (`gutter-xs…xl`, `panel-pad`), skala typografii (`headline-lg/md/sm`, `body-md/sm`, `label-lg/md/sm`, `mono-sm` z rozmiarem, interlinią, wagą i odstępem liter) i czasy przejść (100 ms ease-out). Do tego te same fonty (Plus Jakarta Sans, Instrument Sans, Spline Sans Mono) i ikony Material Symbols Outlined, ładowane z Google Fonts jak w makiecie. Bez sieci UI spada na fonty systemowe, a ikony mają tekstowy zapas (`aria-label`).
- **Element makiety bez danych w backendzie** jest ukryty, nigdy nie jest wypełniany zmyśloną wartością. Ukryte są: priorytet, punkty, huddle, liczba członków, powiadomienia, „Squad online”, „Unified inbox”, „Active huddles”, „Sprint insights”, przycisk „Convert to ticket” i zdjęcia w awatarach (zamiast nich kółko z inicjałami w tym samym rozmiarze).
- **„Discussed in #kanał”** na karcie: klucz zadania występuje w treści którejś z wczytanych wiadomości kanału podpiętego do tablicy.
- **Podgląd zadania w wiadomości** (karta pod treścią jak w makiecie): wiadomość zawiera klucz zadania z bieżącej tablicy. Karta pokazuje klucz, tytuł, nazwę kolumny jako chip, „Assigned to …” i „Open ticket”. Dla kluczy spoza bieżącej tablicy jest tylko podświetlony klucz bez karty.

### Elementy i ich źródło danych
- **Pasek górny**: znak z czterema kwadratami, „Temgi”, „/”, nazwa aktywnej tablicy; pole wyszukiwania „Search tickets…” z `⌘K` filtrujące karty bieżącej tablicy po kluczu i tytule (`⌘K`/`Ctrl+K` daje fokus); po prawej pole „You are” jako pigułka i awatar z inicjałami.
- **Lewy panel**: „My tickets” z licznikiem (ustawia filtr „Assigned to me”); sekcja „Channels” (`#` w kolorze primary dla aktywnego); sekcja „Boards” z ikoną `view_kanban` dla aktywnej i `schedule` dla pozostałych (odpowiednik „Sprints”).
- **Środek**: `h1` w `headline-lg`, etykieta „Synced with #kanał”, podtytuł „n tickets · k columns” (`tabular-nums`); przyciski secondary („Link channel”, „Configure columns”) i primary („Create ticket”) z klasami z makiety; chipy filtrów (aktywny wypełniony primary, nieaktywne z obramowaniem); kolumny w stylu makiety (tło `surface-container-low`, `rounded-md`, licznik w pigułce, `+`); karta `card-elevated` z kluczem (mono, secondary), tytułem `headline-sm`, opisem `body-sm`, opcjonalnym „Discussed in”, stopką z obramowaniem górnym (lewa strona: „Updated <data>”, prawa: awatar i skrócone imię „Elena V.”).
- **Prawy panel**: nagłówek `headline-md` z `#kanał` i podtytułem „n messages · m threads”; wiadomości jak w makiecie (awatar 32 px, nazwa `label-lg`, czas `label-md`, treść `body-md`); composer jako zaokrąglone pole z `textarea` (Enter wysyła, Shift+Enter nowa linia) i paskiem z przyciskiem „Send” z ikoną.
- **Szerokości**: siatka `232px | 1fr | 368px` jak w makiecie. Kolumny tablicy mają równą szerokość, gdy się mieszczą (jak `grid-cols-3`), a przy większej liczbie przewijają się poziomo z minimalną szerokością 240 px.

### Stos
Bez zmian: czysty JS + CSS bez budowania. Klasy Tailwinda z makiety są przepisane na własne klasy CSS z tymi samymi wartościami. Odrzuciłem Tailwind CDN (skrypt z zewnątrz, nie do produkcji) i Tailwind z npm (wymaga Node w Dockerze).

### Kryteria akceptacji (rewizja 2)

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| V1 | Zrzut UI z danymi jak w makiecie (tablica z 3 kolumnami, karty, kanał z wiadomościami) obok zrzutu makiety, 1440 px | te same proporcje paneli, kolory, fonty, kształty kart, chipów i przycisków; różnice tylko w ukrytych elementach z definicji | pozytywny |
| V2 | `getComputedStyle` dla `h1`, tytułu karty, klucza karty, aktywnego chipa, przycisku primary | 24px/700 Plus Jakarta; 15px/600; 12px Spline Sans Mono `#0051D5`; tło `#780026`; tło `#780026` + biały tekst | pozytywny |
| V3 | Tablica z 7 kolumnami | kolumny w jednym rzędzie z poziomym przewijaniem, karty czytelne (≥ 240 px) | brzegowy |
| V4 | Wiadomość z `TEM-n` z bieżącej tablicy | pod treścią karta podglądu z nazwą kolumny; „Open ticket” otwiera szczegóły | pozytywny |
| V5 | Wiadomość z kluczem nieistniejącego zadania (`TEM-9999`) | tylko podświetlony klucz, bez karty; klik pokazuje błąd 404 w komunikacie, bez wyjątku w konsoli | negatywny |
| V6 | Zadanie wspomniane w kanale tablicy | na karcie „Discussed in #kanał”; niewspomniane bez tego paska | pozytywny |
| V7 | Wpisanie „cache” w wyszukiwarce | widać tylko karty z „cache” w tytule lub kluczu; liczniki kolumn liczą widoczne | pozytywny |
| V8 | `grep` po `web/` dla nazw i liczb z makiety (`LAT-`, `Maya`, `pts`, `High`, `Huddle`) | brak trafień: żadnych zmyślonych danych | negatywny |
| V9 | Strona bez dostępu do Google Fonts | UI działa, fonty systemowe, przyciski z ikonami nadal mają etykiety | brzegowy |

## Rewizja 3: bez prawego panelu (makieta v2)

Nowa makieta (`.github/task/board-ui-mockup-v2.html`) ma cztery ekrany: tablicę, czat, rozmowę wideo i „transcript → task”. Tablica i czat mają po dwa panele: lewy panel nawigacji i jeden widok w środku. Prawego panelu już nie ma.

### Zakres
- **Siatka** zmienia się na `232px | 1fr`. Prawy dock znika.
- **Widok tablicy** (`#/boards/{slug}`) jak w ekranie 1. Nagłówek, chipy i kolumny zostają bez zmian. Kolumny nadal pochodzą z `board.columns` i dalej edytuje się je w „Configure columns”.
- **Widok kanału** (`#/channels/{name}`) jak w ekranie 2 („Team Chat”), ale dla kanału, bo backend nie ma wiadomości prywatnych. Zawiera:
  - nagłówek z `# nazwa` (`headline-md`), chip „Channel” i podtytuł „n messages · m threads”, a po prawej przycisk „Open board”, gdy kanał jest podpięty do tablicy;
  - baner „Active on <tablica>: TEM-…” z kluczami zadań wspomnianych w kanale, które leżą na tablicy podpiętej do kanału (bez banera, gdy nie ma żadnych);
  - separatory dni („Today · Dec 15”), wiadomości jak w makiecie (`max-w-prose`), podgląd zadania pod wiadomością (tło `surface-container-lowest`, `max-w-lg`), chip „Reply in thread (n)”, gdy wiadomość ma odpowiedzi (sam licznik, bez widoku wątku);
  - composer na dole widoku.
- **Szczegóły zadania** otwierają się w oknie modalnym, a nie w docku: klik w kartę, klucz w czacie lub „Open ticket”.
- **Lewy panel**: kliknięcie kanału otwiera widok kanału, a kliknięcie tablicy otwiera widok tablicy. Aktywny jest ten element, którego widok jest otwarty.
- **Poza zakresem**: ekran wideo i „transcript → task” (wideo było poza zakresem od początku, transkrypcji nie ma w backendzie), wiadomości prywatne, „Shared tickets”, huddle, „Convert to ticket”, widok wątku.

### Kryteria akceptacji (rewizja 3)

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| W1 | `#/boards/sprint-31` przy 1440 px | dwa panele: 232 px + reszta; brak prawego panelu; kolumny jak w `GET /boards/sprint-31` | pozytywny |
| W2 | Klik kanału w lewym panelu | adres `#/channels/{name}`, środek pokazuje czat kanału, kanał podświetlony w nawigacji | pozytywny |
| W3 | Wiadomość z `TEM-n` z tablicy podpiętej do kanału | podgląd zadania pod wiadomością; klucz w banerze „Active on …” | pozytywny |
| W4 | Kanał niepodpięty do żadnej tablicy | brak banera i brak „Open board”; klucze zadań nadal klikalne (modal) | brzegowy |
| W5 | Klik karty na tablicy | modal ze szczegółami i wyborem kolumny; zmiana kolumny przenosi kartę na tablicy | pozytywny |
| W6 | `#/channels/nieistnieje` | komunikat „Channel not found” w środku, bez wyjątku w konsoli | negatywny |
| W7 | Wiadomości z dwóch różnych dni | separator dnia przed każdą grupą | brzegowy |
| W8 | Kryteria V2–V9 z rewizji 2 | nadal spełnione | pozytywny |

## Kryteria akceptacji (rewizja 1)

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| 1 | Baza z danymi z `0001` (zadania w `todo` i `done`), start aplikacji | migracja przechodzi; `GET /boards` zwraca `default` z 3 kolumnami; zadania mają `board: "default"` i dawne statusy | pozytywny |
| 2 | `POST /boards` `{"slug":"sprint-31","name":"Sprint 31","columns":[{"key":"todo","name":"To Do"},{"key":"in_review","name":"In Review"}]}` | 201, kolumny w tej kolejności, `position` 0 i 1 | pozytywny |
| 3 | Ten sam slug drugi raz | 409 | negatywny |
| 4 | `columns: []`, 21 kolumn, dwa razy ten sam `key`, `key` = `"In Review"`, `name` = `"  "` | 400 dla każdego, nic nie zapisane | negatywny |
| 5 | Dokładnie 20 kolumn; nazwa kolumny 50 znaków | 201 | brzegowy |
| 6 | `channel` wskazuje nieistniejący kanał | 404 | negatywny |
| 7 | `POST /tasks` `{"board":"sprint-31","title":"X"}` | 201, `status = "todo"` (pierwsza kolumna) | pozytywny |
| 8 | `POST /tasks` bez `board` albo z nieistniejącą tablicą | 400 / 404 | negatywny |
| 9 | `PATCH /tasks/TEM-n` `{"status":"in_review"}` dla zadania z `sprint-31` | 200, status zmieniony | pozytywny |
| 10 | `PATCH` ze statusem `done` dla zadania z `sprint-31` (kolumna jest tylko na innej tablicy) | 400, komunikat z listą dozwolonych kluczy | negatywny |
| 11 | `PUT /boards/sprint-31/columns` z odwróconą kolejnością i zmienioną nazwą `todo` → „Backlog” | 200; zadania zostają w swoich kolumnach; `GET /boards/sprint-31` pokazuje nową kolejność i nazwę | pozytywny |
| 12 | `PUT …/columns` bez kolumny, w której są zadania | 409, konfiguracja bez zmian | negatywny |
| 13 | `PUT …/columns` bez pustej kolumny + z nową kolumną | 200, pusta kolumna usunięta, nowa dodana | brzegowy |
| 14 | `GET /tasks?status=todo` bez `board` | 400 | negatywny |
| 15 | `GET /tasks?board=sprint-31&status=in_review` gdy brak takich zadań | 200, `[]` | brzegowy |
| 16 | `grep -rnE "in_progress\|\"todo\"\|\"done\"" src web` | brak trafień poza testami (żadnych zaszytych statusów) | negatywny |
| 17 | MCP `tools/list` | 5 narzędzi: dotychczasowe 4 + `list_boards`; `list_tasks` ma argumenty `board?`, `status?` | pozytywny |
| 18 | MCP `list_tasks(status:"todo")` bez `board` | `isError: true` | negatywny |
| 19 | Otwarcie `http://localhost:3000/` po `docker compose up --build` | widać trzy panele; kolumny tablicy odpowiadają `GET /boards/{slug}`; brak błędów w konsoli | pozytywny |
| 20 | W UI: dodanie kolumny „QA” w „Configure columns” i zapis | kolumna pojawia się na tablicy bez przeładowania strony; po przeładowaniu nadal jest | pozytywny |
| 21 | W UI: przeciągnięcie karty do innej kolumny, przeładowanie | karta jest w nowej kolumnie | pozytywny |
| 22 | W UI: próba usunięcia kolumny z kartami | komunikat o błędzie 409, kolumna i karty zostają | negatywny |
| 23 | Brak tablic w bazie (np. świeża baza bez zadań, `default` usunięta ręcznie) | UI pokazuje pusty stan z przyciskiem „Create board”, bez błędów | brzegowy |
| 24 | Tablica bez podpiętego kanału | prawy panel pokazuje wybrany kanał albo podpowiedź „wybierz kanał” | brzegowy |
| 25 | `cargo build`, `cargo clippy -- -D warnings`, `cargo test`; `scripts/smoke-rest.sh` zaktualizowany o tablice | bez błędów | pozytywny |

## Poza zakresem
Usuwanie tablic, przenoszenie zadań między tablicami, limity WIP, kolory kolumn, reguły przejść między kolumnami, kolejność kart w kolumnie (karty sortowane po kluczu), logowanie i uprawnienia, odświeżanie na żywo (WebSocket) – UI odświeża dane po własnych akcjach i przy zmianie widoku, sprinty z datami, priorytety, punkty, wyszukiwarka, huddle/wideo.

## Uwagi do implementacji
Kolejność (każdy plik < 300 linii):
1. `migrations/0002_boards.sql` – tabele `boards`, `board_columns` (`UNIQUE(board_id, key)`), w `tasks` kolumny `board_id`, `column_id` (FK `ON DELETE RESTRICT`), przeniesienie danych, usunięcie starej kolumny `status` i `CHECK`. Spójność „kolumna należy do tablicy zadania” przez złożony FK `(board_id, column_id) → board_columns(board_id, id)`.
2. `src/domain/` – nowy `board.rs` (typy `Board`, `Column`, `NewBoard`, `ColumnSpec`), walidacja w `validate_board.rs`, kontrakt `BoardRepo` w `ports.rs`; usunięcie enuma `TaskStatus`, `Task.status: String`, `Task.board: String`.
3. `src/service/boards.rs` – `BoardService`; `TaskService` sprawdza status względem kolumn tablicy (dostaje `BoardRepo`).
4. `src/infra/postgres/boards.rs` – implementacja z transakcją dla `replace_columns`; dostosowanie `tasks.rs` (JOIN po kolumnie i tablicy).
5. `src/api/rest/boards.rs` + trasy; `src/api/mcp/tools.rs` – `list_boards`, argument `board`.
6. `web/` – `index.html`, `css/` (tokens, layout, board, chat), `js/` (`api.js` – jedyne miejsce z wywołaniami HTTP, `state.js`, `views/` – nav, board, card, columns-dialog, chat, task-panel). Serwowanie przez `tower-http` (`ServeDir`, fallback dla `/`), `COPY web` w `Dockerfile`.
7. README, `scripts/smoke-rest.sh`, kopia makiety w `.github/task/board-ui-mockup.html`.

Ryzyka: zmiana JSON zadania (`board`, `status` jako dowolny klucz) jest niekompatybilna wstecz dla klientów `POST /tasks` bez `board` – to prototyp, więc przyjmuję to świadomie. Otwarte pytanie: czy `POST /tasks` bez `board` ma trafiać do jakiejś tablicy domyślnej (wymagałoby to ustawienia „domyślna tablica” w bazie); w planie `board` jest wymagany.
