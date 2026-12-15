# Obecność i status użytkowników

Status: approved

## Cel
Pokazać, kto jest teraz w Temgi: kropka przy awatarze (pasek górny, czat, komentarze) i lista "Squad online" w lewym panelu, jak na makiecie `board-ui-mockup-v2.html`. Użytkownik może ustawić swój status (Online / Away / In focus) i krótki opis ("Working on TEM-3").

## Podejście techniczne (decyzja)
- **Osobny WebSocket `GET /presence/ws`**, wzorowany na gnieździe huddle (`call_ws.rs`), ale niezależny od niego: obecność dotyczy całej aplikacji, nie kanału.
- **Stan tylko w pamięci** procesu (jak pokoje rozmów), za kontraktem `PresenceRegistry` w `domain`, implementacja w `infra/memory`. Restart serwera = wszyscy na chwilę offline, klienci łączą się ponownie sami.
- **Brak kont**: tożsamość to nazwa z paska górnego (jak autor wiadomości). Kilka kart z tą samą nazwą to jeden użytkownik.
- **"In huddle" liczy klient**: gdy karta jest w rozmowie, wysyła flagę `in_huddle: true`; serwer nie łączy rejestru obecności z pokojami rozmów.
- Dlaczego tak: zero tabel i migracji, mała zmiana, ten sam wzorzec co huddle. Po dodaniu kont tożsamość zmieni się z nazwy na id użytkownika.

## Definicje
- **Użytkownik**: przycięta nazwa z paska górnego, 1–40 znaków (ta sama walidacja co nazwa uczestnika huddle). Porównanie dokładne, z rozróżnieniem wielkości liter ("Ola" ≠ "ola").
- **Połączenie obecności**: jedno otwarte gniazdo `/presence/ws`, które przeszło `hello`.
- **Online (obecny)**: użytkownik z co najmniej jednym połączeniem obecności. **Offline**: bez żadnego; offline nie pojawia się na liście i nie ma kropki.
- **Status wybrany**: jeden z `online`, `away`, `focus`, ustawiany ręcznie, zapamiętany w `localStorage` przeglądarki. Domyślnie `online`.
- **Auto-away**: karta, w której przez 10 min nie było ruchu myszy, klawisza ani dotyku, albo która jest ukryta (`document.hidden`) dłużej niż 10 min, wysyła `away` z `auto: true`. Pierwsza aktywność przywraca status wybrany. Ręcznie wybrany `away` nie wraca sam.
- **W huddle**: co najmniej jedno połączenie użytkownika ma `in_huddle: true`.
- **Opis statusu**: opcjonalny tekst 0–80 znaków po przycięciu; pusty = brak opisu.
- **Status efektywny** (to, co widzą inni): `huddle`, jeśli użytkownik jest w huddle; inaczej status z połączenia, które ostatnio wysłało `hello` lub `status` (ostatnia zmiana wygrywa między kartami). Opis również z tego połączenia.
- **Kolory kropki**: `online` i `huddle` zielona (`--emerald`), `focus` bursztynowa (`--amber`), `away` szara, pusta w środku. Podpis (`title`): "Online", "In huddle", "In focus", "Away".
- **Wiadomości gniazda** (JSON, pole `type`): od klienta `hello {name, status, text?, in_huddle?}` (musi być pierwsza), `status {status, text?, in_huddle?}`, `ping`; od serwera `snapshot {users}`, `presence {user}`, `offline {name}`, `pong`, `error {code, message}`. `user` = `{name, status, text, since}`, gdzie `status` to status efektywny, a `since` to czas (RFC 3339) wejścia użytkownika online.
- **Heartbeat**: klient wysyła `ping` co 25 s; serwer zamyka gniazdo, które milczy dłużej niż 60 s.

## Warunki wstępne i gwarancje
- Pierwsza wiadomość musi być `hello` w ciągu 10 s; inaczej `error bad_request` i zamknięcie.
- Zła nazwa, status spoza listy lub opis > 80 znaków → `error validation`; przy `hello` gniazdo jest zamykane, przy `status` zostaje otwarte, a stan się nie zmienia.
- Wiadomość > 4 KB → `error too_large`, bez zmiany stanu.
- Po `hello` serwer wysyła temu klientowi `snapshot` ze wszystkimi online (w tym z nim samym), a pozostałym `presence` tylko wtedy, gdy status efektywny lub opis się zmienił. Zmiana przez `status` trafia do wszystkich, także do nadawcy.
- Zamknięcie ostatniego połączenia użytkownika → inni dostają `offline {name}` w ciągu 1 s. Zamknięcie jednego z kilku → `presence` tylko, jeśli status efektywny się zmienił.
- `GET /presence` zwraca `[user]` posortowane: najpierw `online`/`huddle`, potem `focus`, potem `away`, w grupie alfabetycznie.
- Zmiana nazwy w pasku górnym: klient zamyka gniazdo i otwiera nowe z nową nazwą. Pusta nazwa: brak połączenia, klient nie jest online.

## Kryteria akceptacji

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| 1 | Karta A z nazwą "Ola" otwiera aplikację | W pasku górnym przy awatarze "OL" zielona kropka; "Squad online" w lewym panelu pokazuje "Ola (you)" z zieloną kropką; `GET /presence` zwraca `[{"name":"Ola","status":"online","text":"",...}]` | pozytywny |
| 2 | Druga karta B z nazwą "Bartek" | W ciągu 1 s u A pojawia się "Bartek" na liście "Squad online"; przy wiadomościach i komentarzach Bartka w czacie i zadaniu jest zielona kropka | pozytywny |
| 3 | Bartek klika swój awatar i wybiera "In focus" z opisem "Working on TEM-3" | U A kropka Bartka bursztynowa wszędzie, na liście pod nazwą "Working on TEM-3", `title` = "In focus" | pozytywny |
| 4 | Bartek odświeża stronę | Po odświeżeniu nadal "In focus" z tym samym opisem (z `localStorage`) | pozytywny |
| 5 | Bartek zamyka kartę | U A w ciągu 1 s Bartek znika z listy, kropki przy jego wiadomościach znikają | pozytywny |
| 6 | Bartek ma dwie karty, zamyka jedną | Nadal online, u A bez zmian | przypadek brzegowy |
| 7 | Bartek dołącza do huddle | U A kropka zielona z `title` "In huddle", na liście dopisek "In huddle"; po wyjściu wraca poprzedni status | pozytywny |
| 8 | Brak aktywności w karcie Bartka przez 10 min | U A Bartek "Away" (szara kropka); ruch myszy u Bartka przywraca "In focus" | przypadek brzegowy |
| 9 | Ola ma pustą nazwę w pasku górnym | Brak połączenia, Ola nie jest na liście; awatar "?" bez kropki, menu statusu nieaktywne z podpowiedzią "Type your name first" | negatywny |
| 10 | Ola zmienia nazwę na "Aleksandra" | U innych "Ola" znika (`offline`), pojawia się "Aleksandra" | pozytywny |
| 11 | Wiadomości autora, który nie jest online | Awatar bez kropki | negatywny |
| 12 | Pierwsza wiadomość gniazda to `status` | `error bad_request`, gniazdo zamknięte | negatywny |
| 13 | `hello` z nazwą pustą / 41 znaków / `status: "busy"` / opis 81 znaków | `error validation`, gniazdo zamknięte, nikt nie dostaje `presence` | negatywny |
| 14 | `status` z `status: "busy"` po `hello` | `error validation`, gniazdo otwarte, status bez zmian | negatywny |
| 15 | Wiadomość 5 KB | `error too_large`, stan bez zmian | negatywny |
| 16 | Klient przestaje wysyłać cokolwiek (np. uśpiony laptop) | Po ≤ 60 s serwer zamyka gniazdo, inni dostają `offline` | przypadek brzegowy |
| 17 | Nikt nie jest online poza mną | "Squad online" pokazuje tylko mnie; gdy nazwa pusta, sekcja pokazuje "Nobody online yet" | przypadek brzegowy |
| 18 | Restart serwera | Klienci łączą się ponownie (próby co 2, 4, 8… do 30 s), po powrocie lista się odbudowuje | przypadek brzegowy |
| 19 | Istniejące API, MCP i huddle | `scripts/smoke-*.sh` przechodzą bez zmian; protokół `/channels/{name}/call/ws` bez zmian | regresja |

## Poza zakresem
- Konta, logowanie, prawdziwe zdjęcia awatarów (zostają inicjały).
- Trwałość obecności w bazie, historia "ostatnio widziany", "Do not disturb" i wyciszanie powiadomień.
- Narzędzie MCP do obecności i kropki na kafelkach uczestników huddle.
- Kliknięcie osoby na liście "Squad online" (makieta otwiera DM; DM nie istnieją).

## Uwagi do implementacji
Backend (Rust), w tej kolejności:
1. `src/domain/presence.rs`: `PresenceStatus` (`online|away|focus`), `PresenceUser`, `ClientPresenceMsg`/`ServerPresenceMsg`, walidacja opisu; kontrakt `PresenceRegistry` (+ `PresenceOutbox`) w `domain/ports.rs`.
2. `src/infra/memory/presence.rs`: `MemoryPresence` (połączenia per nazwa, status efektywny, rozgłaszanie).
3. `src/service/presence.rs`: `PresenceService` (connect/update/disconnect/list), dodany do `Services`.
4. `src/api/rest/presence_ws.rs` (gniazdo, timeout 60 s) i `GET /presence` w `rest/mod.rs`.

Frontend (bez buildu):
5. `web/js/presence/socket.js` (jedyny moduł z protokołem, ponowne łączenie, ping), `web/js/presence/actions.js` (status, auto-away, `in_huddle` z `call/actions.js`), stan `presence` w `store.js`.
6. `web/js/views/presence-dot.js` (`avatarWithDot(name)`) użyte w `topbar.js`, `message.js`, `task-comments.js`; `web/js/views/status-menu.js` (popover przy awatarze); `web/js/views/squad-online.js` w `nav.js`; style w `web/css/presence.css`.
7. README: protokół, `GET /presence`; `scripts/smoke-presence.sh`.

Ryzyka: dwie osoby z tą samą nazwą to jeden użytkownik (świadome uproszczenie do czasu kont). `nav.js` przerysowuje się przy każdej zmianie listy obecności; przy małym zespole to nie problem.
