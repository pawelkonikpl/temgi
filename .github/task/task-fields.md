# Priorytet i etykiety zadań

Status: approved

## Cel
Zadanie ma dziś tylko tytuł, opis, status, osobę i sprint. Dodaję **priorytet** (Low / Medium / High / Urgent) i **etykiety** (dowolne krótkie tagi), widoczne na karcie, w widoku zadania, w REST, w MCP i w kontekście Markdown. Story points świadomie pomijam.

## Definicje
- **Priorytet (`priority`)**: dokładnie jedna z wartości `low`, `medium`, `high`, `urgent` (w API małymi literami; etykiety w UI: „Low”, „Medium”, „High”, „Urgent”). Zawsze ustawiony, nigdy `null`. Nowe zadanie bez podanego priorytetu dostaje `medium`; istniejące zadania po migracji też `medium`. Kolejność ważności: `urgent` > `high` > `medium` > `low`.
- **Etykieta (label)**: napis po normalizacji (przycięcie spacji, zamiana na małe litery) pasujący do `^[a-z0-9][a-z0-9-]{0,29}$`, czyli 1–30 znaków z `a-z`, `0-9`, `-`, nie zaczyna się od `-`. Przykłady poprawne: `bug`, `frontend`, `p0`, `tech-debt`. Niepoprawne: `""`, `"  "`, `-x`, `ui/ux`, `bardzo długa etykieta`, 31 znaków, `zażółć` (litery spoza ASCII).
- **Etykiety zadania (`labels`)**: lista etykiet, 0–10 pozycji, bez duplikatów, w kolejności pierwszego wystąpienia. Duplikaty po normalizacji (`Bug`, `bug `) są scalane po cichu, a nie odrzucane. Limit 10 liczy się **po** scaleniu. Etykiety nie są osobną encją: nie trzeba ich wcześniej tworzyć, istnieją tylko na zadaniach.
- **Ustawienie etykiet**: `labels` w `POST /tasks` i `PATCH /tasks/{key}` **zastępuje** całą listę; `[]` czyści; brak pola nic nie zmienia.
- **Filtr po etykiecie**: `GET /tasks?label=bug` zwraca zadania, których `labels` zawiera dokładnie tę etykietę (po normalizacji parametru). Nie wymaga `board`.
- **Filtr po priorytecie**: `GET /tasks?priority=high` zwraca zadania z dokładnie tym priorytetem. Nie wymaga `board`.

## Interfejsy
REST:
- `Task` dostaje `priority: "low"|"medium"|"high"|"urgent"` i `labels: string[]`.
- `NewTask` i `TaskPatch` dostają `priority?` i `labels?`.
- `GET /tasks` dostaje `?priority=` i `?label=` (łączą się z istniejącymi filtrami przez AND).

MCP: `list_tasks` dostaje argumenty `priority?` i `label?`; wiersz listy pokazuje priorytet i etykiety (`- TEM-3 [default / To do] Tytuł (ala) · High · #bug #frontend`). Markdown z `get_task_context` ma wiersze `- Priority: High` i `- Labels: bug, frontend` (albo `- Labels: none`).

UI:
- Karta na tablicy: znacznik priorytetu (ikona + kolor; `medium` bez znacznika, żeby nie zaśmiecać) i chipy etykiet (maks. 3 widoczne + „+N”).
- Widok zadania, karta „Details”: select „Priority” i wiersz „Labels” z chipami (× usuwa) oraz polem „Add label” (Enter dodaje). Zapis przez `PATCH`.
- Formularz „Create ticket”: select „Priority” (domyślnie Medium).
- Wyszukiwarka na tablicy dopasowuje też etykiety (`bug` znajduje zadania z etykietą `bug`).

Migracja `0006_task_priority_labels.sql`: `tasks.priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN (...))`, `tasks.labels TEXT[] NOT NULL DEFAULT '{}'`, indeks GIN na `labels`.

## Warunki wstępne i gwarancje
- Serwis waliduje i normalizuje etykiety przed repozytorium; repozytorium zapisuje już znormalizowaną listę.
- Po każdej operacji: `priority` ma jedną z 4 wartości, `labels` ma ≤ 10 poprawnych, unikalnych etykiet.
- Istniejące endpointy zwracają to samo co wcześniej plus dwa nowe pola.

## Kryteria akceptacji

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| P1 | `POST /tasks` `{"board":"default","title":"X"}` | 201, `priority = "medium"`, `labels = []` | pozytywny |
| P2 | `POST /tasks` z `"priority":"urgent","labels":["Bug"," frontend "]` | 201, `priority = "urgent"`, `labels = ["bug","frontend"]` | pozytywny |
| P3 | `priority` = `"critical"`, `"High"`, `""`, `null` | 400, nic nie zapisane | negatywny |
| P4 | etykieta `""`, `"-x"`, `"ui/ux"`, 31 znaków, `"zażółć"` | 400 z nazwą złej etykiety | negatywny |
| P5 | `labels` = `["bug","Bug","bug "]` | 200/201, `labels = ["bug"]` | brzegowy |
| P6 | 10 różnych etykiet | zapisane | brzegowy |
| P7 | 11 różnych etykiet | 400 | negatywny |
| P8 | 11 pozycji, ale po scaleniu duplikatów 10 | zapisane (limit po scaleniu) | brzegowy |
| P9 | `PATCH` `{"labels":[]}` | `labels = []` | pozytywny |
| P10 | `PATCH` `{"title":"Y"}` bez `priority`/`labels` | priorytet i etykiety bez zmian | pozytywny |
| P11 | `PATCH` `{"priority":"low"}` | `priority = "low"`, `updated_at` się zmienia | pozytywny |
| P12 | `GET /tasks?label=bug` (zadania z `bug`, z `bugfix`, bez etykiet) | tylko zadania z `bug`, nie z `bugfix` | negatywny |
| P13 | `GET /tasks?label=BUG` | to samo co `label=bug` | brzegowy |
| P14 | `GET /tasks?priority=high&board=default` | tylko `high` z tablicy `default` | pozytywny |
| P15 | `GET /tasks?priority=critical` / `?label=-x` | 400 | negatywny |
| P16 | Istniejąca baza po migracji | stare zadania mają `medium` i `[]` | brzegowy |
| P17 | MCP `list_tasks(label:"bug")`, `get_task_context` | lista tylko z `bug`; Markdown ma „Priority:” i „Labels:” | pozytywny |
| P18 | UI: zmiana priorytetu w „Details” na High | zapis, karta na tablicy pokazuje znacznik High | pozytywny |
| P19 | UI: dodanie etykiety `Bug` w „Details”, potem `bug` | jeden chip `bug` | brzegowy |
| P20 | UI: etykieta `ui/ux` | toast z błędem 400, lista bez zmian | negatywny |
| P21 | UI: wyszukiwarka `frontend` | widać tylko zadania z tą etykietą lub tym słowem w tytule/kluczu | pozytywny |
| P22 | UI: zadanie z 5 etykietami | karta pokazuje 3 chipy i „+2” | brzegowy |
| P23 | `grep -rni "story point\|pts" web/js src` | brak trafień | negatywny |
| P24 | `cargo clippy -- -D warnings`, testy integracyjne (z poprzedniego PR) rozszerzone o P1–P17 | zielone | pozytywny |

## Poza zakresem
Story points, osobna tabela/zarządzanie etykietami (kolory, zmiana nazwy w całym projekcie), sortowanie kolumn po priorytecie, chipy filtrów po priorytecie/etykiecie na tablicy (jest wyszukiwarka i REST), priorytet w nagłówku sprintu.

## Uwagi do implementacji
Każdy plik < 300 linii, nowy kod w nowych modułach (R1, R2).
1. `migrations/0006_task_priority_labels.sql`.
2. `src/domain/task_fields.rs`: `Priority` (enum z serde, `FromStr`), `normalize_labels`, `normalize_label`; pola w `Task`, `NewTask`, `TaskPatch`, `TaskFilter`.
3. `src/service/tasks.rs`: walidacja i normalizacja w `create`/`update`/`list`.
4. `src/infra/postgres/tasks.rs`: kolumny w select/insert/update, filtry `$4`/`$5` (`= ANY(labels)`).
5. REST `ListQuery`, MCP `ListTasksArgs` i format wiersza, `markdown.rs`.
6. UI: nowy `web/js/views/task-fields.js` (select priorytetu, edytor etykiet, znacznik i chipy dla karty), podpięty przez `registerDetailsRow` i w `card.js`; `filters.js` `matchesQuery`; formularz w `board.js`.
