# Panel ustawień tablic i dostępu z Keycloaka

Status: approved

## Cel
Dziś każdy zalogowany widzi i zmienia każdą tablicę, a tablicę może założyć każdy (REST i MCP). Dodaję panel administracyjny, w którym admin zakłada tablice, zmienia ich nazwy i decyduje, kto ma do danej tablicy dostęp, na podstawie tego, co zwraca Keycloak (grupy i użytkownicy). Dostęp jest egzekwowany w backendzie (REST, WebSocket, MCP), a nie tylko chowany w UI.

## Decyzje do akceptacji (z rekomendacją)
1. **Na czym opieram reguły dostępu: grupy Keycloaka + pojedynczy użytkownicy** (rekomendacja). Rolę realmu `admin` zostawiam tylko do otwierania panelu. Grupy to naturalny sposób na „zespół X widzi tablicę X”; użytkownik pojedynczo przydaje się na wyjątki (np. gość z zewnątrz).
2. **Skąd panel bierze listę grup i użytkowników: Keycloak Admin API przez konto serwisowe tylko do odczytu** (rekomendacja), czyli w panelu wybieram z listy, a nie wpisuję nazw z pamięci. Egzekwowanie dostępu nie odpytuje Admin API przy każdym żądaniu: korzysta tylko z claimów tokena (`groups`, `realm_access.roles`), więc działa nawet, gdy Admin API jest niedostępne. Alternatywa: bez Admin API, nazwy grup wpisywane ręcznie (prostsze, ale literówka = nikt nie ma dostępu).
3. **Kto otwiera panel: rola realmu `admin`** (bez przedrostka, zdefiniowana w realmie Keycloaka). W realmie demo ma ją `ala`. Admin widzi i może zmieniać wszystkie tablice, niezależnie od reguł.
4. **Istniejące tablice po migracji: „dla wszystkich”** (rekomendacja), więc nic nie znika nikomu po aktualizacji. Admin zawęża dostęp w panelu.
5. **Zakładanie, zmiana nazwy i dostępu tablicy: tylko admin.** Kolumny i sprinty nadal może zmieniać każdy, kto ma dostęp do tablicy (jak dziś).

## Definicje
- **Grupy użytkownika**: claim `groups` z tokena (ID tokena w sesji przeglądarki, access tokena przy Bearer), pełne ścieżki, np. `/developers`. Brak claimu = brak grup. Dodaję mapper „Group Membership” (`full.path: true`) do `temgi-web` i `temgi-cli`.
- **Role użytkownika**: `realm_access.roles` z tokena. Do ID tokena dokładam mapper ról realmu (domyślnie są tylko w access tokenie).
- **Admin**: użytkownik, którego role zawierają `admin` (nazwa konfigurowalna env `ADMIN_ROLE`, domyślnie `admin`).
- **Widoczność tablicy (`access`)**: `everyone` (każdy zalogowany) albo `restricted` (tylko z listy reguł).
- **Reguła dostępu**: `{ kind: "group", value: "/developers" }` albo `{ kind: "user", value: <sub>, label: <username> }`. Użytkownik identyfikowany po `sub` (stały); `label` tylko do wyświetlania.
- **Ma dostęp do tablicy**: admin, albo tablica `everyone`, albo tablica `restricted` i (jedna z grup użytkownika równa się regule `group` **lub** `sub` użytkownika równa się regule `user`). Porównanie dokładne, z rozróżnieniem wielkości liter. Tablica `restricted` z pustą listą reguł = tylko admin.
- **Dostęp do zasobu tablicy**: zadanie, sprint, kryterium, komentarz, pin, kontekst zadania, transkrypt przypięty do zadania należą do tablicy zadania/sprintu; dostęp do nich = dostęp do tej tablicy.
- **Brak dostępu** zwraca **404** (`board not found` / `task not found`), tak jak nieistniejący zasób, żeby nie zdradzać, że tablica istnieje. Akcje tylko dla admina zwracają **403** dla nie-admina.
- **Świeżość uprawnień**: grupy i role są czytane z tokena przy logowaniu. Zmiana członkostwa w Keycloaku działa od następnego logowania (sesja przeglądarki) albo nowego tokena (Bearer). Zmiana reguł w panelu działa od razu.

## Interfejsy
REST (nowe, tylko admin):
- `GET /admin/boards` → wszystkie tablice z `access` i `rules`.
- `POST /admin/boards` `{slug, name, channel?, columns?, access, rules}` → 201.
- `PATCH /admin/boards/{slug}` `{name?, channel?, access?, rules?}` → 200 (`rules` zastępuje całą listę).
- `GET /admin/directory/groups?q=` i `GET /admin/directory/users?q=` → `[{path}]` / `[{id, username, name}]` z Admin API (najwyżej 50 wyników). 503 `{"error":"keycloak directory unavailable"}`, gdy konto serwisowe nie jest skonfigurowane albo Keycloak nie odpowiada.

REST (zmienione):
- `GET /auth/me` dostaje `is_admin: bool`.
- `GET /boards`, `GET /sprints`, `GET /tasks` zwracają tylko tablice/zasoby, do których użytkownik ma dostęp.
- `GET/PATCH /boards/{slug}`, `PUT .../columns`, sprinty, zadania i wszystko pod `/tasks/{key}/...` → 404 bez dostępu.
- `POST /boards` i `PATCH /boards/{slug}` (nazwa, kanał) → 403 dla nie-admina. Kolumny bez zmian dla osób z dostępem.

MCP: `list_boards`, `list_sprints`, `list_tasks`, `get_task_context`, `pin_thread`, `pin_transcript` stosują te same reguły (narzędzia administracyjne poza zakresem).

Baza, migracja `0008_board_access.sql`:
- `boards.access TEXT NOT NULL DEFAULT 'everyone' CHECK (access IN ('everyone','restricted'))` — istniejące tablice dostają `everyone`.
- `board_access_rules (board_id UUID REFERENCES boards ON DELETE CASCADE, kind TEXT CHECK (kind IN ('group','user')), value TEXT NOT NULL, label TEXT, PRIMARY KEY (board_id, kind, value))`.

Keycloak (realm demo): rola realmu `admin` (ala), grupy `/developers` (ala, bartek) i `/design` (celina), mappery `groups` i ról realmu w ID tokenie, klient `temgi-admin-directory` (confidential, tylko service account, role `realm-management`: `query-groups`, `view-users`). Env: `KEYCLOAK_ADMIN_CLIENT_ID`, `KEYCLOAK_ADMIN_CLIENT_SECRET` (opcjonalne; bez nich panel działa, tylko bez podpowiedzi z Keycloaka i z ręcznym wpisaniem grupy).

UI: w górnym menu użytkownika pozycja „Ustawienia tablic” (tylko gdy `is_admin`), trasa `#/admin/boards`. Lista tablic (nazwa, slug, dostęp), edycja: nazwa, kanał, przełącznik „Wszyscy / Tylko wybrani”, lista reguł z wyszukiwarką grup i użytkowników z Keycloaka (chipy z usuwaniem). Przycisk „Nowa tablica” w nawigacji widzi tylko admin.

## Warunki wstępne i gwarancje
- Każde wywołanie serwisu tablic, sprintów, zadań i szczegółów dostaje `CurrentUser` (z grupami i rolami); filtr dostępu jest w warstwie `service`, nie w handlerach, więc REST i MCP nie mogą się rozjechać.
- `CurrentUser` dostaje `groups: Vec<String>` i `roles: Vec<String>` (nie są serializowane do klienta poza `is_admin`).
- Sekret konta serwisowego nie trafia do przeglądarki ani logów.
- Kanały czatu i huddle pozostają otwarte dla wszystkich (poza zakresem).

## Kryteria akceptacji
| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| A1 | Migracja na bazie z istniejącymi tablicami | Wszystkie tablice mają `access = everyone`; `bartek` widzi je jak przedtem | pozytywny |
| A2 | `ala` (admin) `GET /auth/me` | `is_admin: true`; `bartek` → `false` | pozytywny |
| A3 | Admin ustawia tablicę `design` na `restricted` z regułą grupy `/design` | `celina` widzi ją w `GET /boards`; `bartek` nie | pozytywny |
| A4 | `bartek` `GET /boards/design`, `GET /tasks/DES-1`, `POST /tasks/DES-1/comments` | 404 we wszystkich trzech | negatywny |
| A5 | `bartek` `GET /tasks` bez filtra | Brak zadań z tablicy `design` | negatywny |
| A6 | Reguła `user` z `sub` Bartka dodana do `design` | `bartek` widzi tablicę i zadania od razu, bez ponownego logowania | pozytywny |
| A7 | `bartek` `POST /boards`, `PATCH /boards/x {name}`, `GET /admin/boards` | 403 | negatywny |
| A8 | `bartek` z dostępem `PUT /boards/x/columns` | 200 (kolumny nadal dla osób z dostępem) | pozytywny |
| A9 | Tablica `restricted` bez reguł | Widzi ją tylko admin | brzegowy |
| A10 | Reguła grupy `/Design` (inna wielkość liter), użytkownik w `/design` | Brak dostępu | brzegowy |
| A11 | Token bez claimu `groups` | Użytkownik ma tylko tablice `everyone` i reguły `user` | brzegowy |
| A12 | MCP `list_tasks` i `get_task_context` tokenem Bartka dla zadania z `design` | Brak na liście / błąd „task not found” | negatywny |
| A13 | `GET /admin/directory/groups?q=dev` jako admin | `[{"path":"/developers"}]` | pozytywny |
| A14 | Brak `KEYCLOAK_ADMIN_CLIENT_*` | `/admin/directory/*` → 503; panel pozwala wpisać grupę ręcznie; reszta działa | brzegowy |
| A15 | `PATCH /admin/boards/x` z regułą `kind: "role"` albo pustym `value` albo ponad 100 regułami | 400 z opisem | negatywny |
| A16 | Ten sam `rules` z duplikatem | Zapis bez duplikatu (idempotentnie) | brzegowy |
| A17 | UI: `bartek` | Brak „Ustawienia tablic” i „Nowa tablica”; `#/admin/boards` pokazuje „Brak dostępu” | negatywny |
| A18 | `cargo test`, `cargo clippy -D warnings`, `bun run lint`, `bun run build` | Zielone | pozytywny |

## Poza zakresem
- Dostęp do kanałów czatu, huddle'i i obecności.
- Role per tablica (np. tylko odczyt vs edycja) — jest jeden poziom: dostęp albo brak.
- Usuwanie tablic.
- Zarządzanie grupami i użytkownikami w Keycloaku z poziomu Temgi (to robi się w konsoli Keycloaka).
- Narzędzia administracyjne w MCP.

## Uwagi implementacyjne
1. `domain/auth.rs`: `groups`, `roles`, `is_admin()` w `CurrentUser`/`IdentityClaims`; `infra/oidc/jwt.rs` czyta `groups` i `realm_access`.
2. `domain/board_access.rs`: `BoardAccess`, `AccessRule`, `can_access(user, board)`, walidacja reguł (testy jednostkowe).
3. Migracja `0008`, repo Postgres (odczyt `access`+reguł razem z tablicą, zapis w transakcji).
4. Serwisy przyjmują `&CurrentUser`; listy filtrowane w SQL (`WHERE access='everyone' OR EXISTS rule`), pojedyncze zasoby sprawdzane po pobraniu tablicy.
5. `infra/keycloak_admin.rs`: client credentials + `/admin/realms/{realm}/groups?search=` i `/users?search=`, za portem `IdentityDirectory`.
6. REST `/admin/*` z guardem admina; MCP przekazuje użytkownika do serwisów.
7. Realm JSON, `.env.example`, compose, `seed-demo.sh` (tablica przykładowa `restricted`), README.
8. Frontend: `features/admin/` (lista, formularz, picker reguł), `is_admin` w sesji, ukrycie „Nowa tablica”.
9. Ryzyko: Keycloak 26 przy imporcie realmu wymaga ról `realm-management` dla service accounta w sekcji `users` (`service-account-temgi-admin-directory`); sprawdzę na żywo w compose.
