# Frontend w React + TypeScript

Status: draft

## Cel
Przepisać cały interfejs z `web/` (ok. 3000 linii czystego JS bez builda, 28 widoków, 11 plików CSS) na React + TypeScript z buildem Vite, **bez zmiany wyglądu i zachowania**. Zysk: typy dla API i stanu, komponenty zamiast ręcznego DOM-u i subskrypcji, łatwiejsze dokładanie funkcji. Backend (Rust) zmienia się tylko w domyślnej ścieżce `WEB_DIR`.

## Kluczowe decyzje (do akceptacji)

| Temat | Rekomendacja | Alternatywy i dlaczego nie |
|---|---|---|
| Migracja | **Big-bang w jednym PR**, ale w małych commitach per obszar (szkielet → tablica → kanał → ticket → huddle → presence → sprinty → usunięcie starego `web/`). Stary frontend działa na `main`, dopóki PR nie wejdzie. | Stopniowo (React obok starego JS na jednej stronie): dwa systemy renderowania jednego DOM-u i dwa store'y naraz; przy 3000 liniach więcej kleju niż zysku. |
| Stan | **Zustand** (5.x): jeden store podzielony na slice'y (`nav`, `board`, `channel`, `task`, `call`, `presence`), akcje jako funkcje w modułach, jak dziś w `actions.js`. Dzisiejszy `store.js` to już „observable store z kluczami” – Zustand to jego typowany odpowiednik, więc logika przenosi się niemal 1:1. | Redux Toolkit: za dużo ceremonii na ten rozmiar. Sam Context + useReducer: re-render całego drzewa przy każdej zmianie (presence zmienia się często). TanStack Query: dobre do cache'u, ale dziś nie ma potrzeby, a dokłada drugi model stanu. |
| Routing | **React Router 8 w trybie `HashRouter`**, te same adresy co dziś: `#/boards/:slug`, `#/boards/:slug/sprints/:id`, `#/channels/:name`, `#/channels/:name/call`, `#/tasks/:key`. Linki i testy (`page.goto('/#/boards/...')`) dalej działają, backend nie potrzebuje fallbacku SPA. | Ścieżki bez `#` (`/boards/x`): ładniejsze, ale wymagają fallbacku w axum, kolidują z trasami REST (`/boards`, `/tasks`) i psują istniejące linki. Własny hook na `hashchange`: mniej zależności, ale React Router daje gotowe parametry i linki. |
| Style | **Zostają obecne pliki CSS 1:1** (`web/src/styles/*.css`, importowane globalnie), te same nazwy klas. Wygląd identyczny z definicji, a selektory klas w testach (`.message`, `.priority-badge`, `.label-chip`, `.ticket-preview`) działają bez zmian. | CSS Modules / Tailwind: przepisanie wszystkich stylów to osobne ryzyko regresji wizualnej; można zrobić później, plik po pliku. |
| Build | **Vite 8** + `@vitejs/plugin-react`. Źródła w `web/` (`web/src`, `web/index.html`, `web/package.json`), wynik w `web/dist`. Backend serwuje `web/dist`: domyślne `WEB_DIR` zmienia się z `web` na `web/dist`. | Serwowanie przez osobny serwer Node: drugi proces i CORS/cookie; dziś wszystko idzie z jednego originu i niech tak zostanie. |
| TypeScript | **TS 6.0.x**, `strict: true`. TS 7 już wyszedł, ale `typescript-eslint` (8.x) wspiera tylko `<6.1`; przejście na 7 osobno, gdy lint go obsłuży. | TS 7 bez lintu typów. |
| Dev | `cargo run` + `npm run watch` (`vite build --watch`) – backend serwuje świeży `dist`, logowanie Keycloak działa bez zmian (callback na `APP_ORIGIN`). | `vite dev` na :5173 z proxy: HMR jest wygodny, ale callback OIDC wraca na `APP_ORIGIN` (:3000), więc trzeba by ustawiać `APP_ORIGIN=http://localhost:5173` i proxy dla `/auth`, `/ws`. Mogę dodać jako opcję w README. |

## Definicje
- **Parzystość funkcji**: każda akcja dostępna dziś w UI jest dostępna po zmianie, z tym samym skutkiem w API: tablica (kolumny, tworzenie ticketu, drag&drop, filtry, wyszukiwanie, sortowanie), sprinty (lista, tworzenie, start/zamknięcie, widok sprintu), ticket (szczegóły, priorytet, etykiety, kryteria, komentarze, wątki „Discussed in”, przypięte transkrypcje), kanał (wiadomości, composer, podgląd ticketów, banner tablicy), huddle (WebRTC mesh, mikrofon/kamera/udostępnianie ekranu, dock, transkrypcja), presence (kropki, status online/focus/away, idle, „squad online”), logowanie (ekran logowania, wygaśnięcie sesji, wylogowanie), toasty.
- **Ten sam wygląd**: te same pliki CSS i struktura klas; zrzuty ekranu tablicy, kanału, ticketu i huddla przed/po nie różnią się widocznie poza drobnymi przesunięciami subpikselowymi.
- **Logika nie-UI**: `call/*` (signaling, media, peers, recorder, transcription), `presence/socket.js`, `presence/idle.js` – to klasy/moduły bez DOM-u. Przenoszę je do TS bez zmiany zachowania; React tylko subskrybuje ich snapshoty.
- **Kontrakt API**: `web/src/api/` – jedyny moduł HTTP, typy odpowiedzi w `api/types.ts`, ten sam `X-CSRF` i obsługa 401 co dziś.

## Warunki wstępne i gwarancje
- Backend i jego REST/WS się nie zmieniają (poza domyślnym `WEB_DIR`).
- Po zmianie nie ma w repo starego `web/js` ani `web/css` (jedno źródło prawdy).
- Brak `web/dist` (zapomniany build) → backend loguje ostrzeżenie przy starcie, zamiast po cichu serwować 404.

## Kryteria akceptacji

| # | Sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| 1 | `cd web && npm ci && npm run build` | kończy się kodem 0, powstaje `web/dist/index.html` | pozytywny |
| 2 | `npm run typecheck` i `npm run lint` | 0 błędów; brak `any`, `@ts-ignore`, `eslint-disable` w kodzie | pozytywny |
| 3 | Pełny `npx playwright test` w `e2e/` na zbudowanym froncie | wszystkie istniejące testy przechodzą; zmiany w testach tylko w selektorach, nigdy w asercjach o zachowaniu | pozytywny |
| 4 | CI na PR | joby `rust`, `e2e` i nowy `web` (typecheck, lint, build) zielone | pozytywny |
| 5 | `docker compose up --build`, wejście na `/` | strona logowania, po zalogowaniu tablica; obraz zawiera tylko `dist`, bez `node_modules` | pozytywny |
| 6 | Wejście na `/#/boards/nieistniejaca` | ten sam komunikat „brak tablicy” co dziś, bez białego ekranu | negatywny |
| 7 | Wygaśnięcie sesji (API zwraca 401) | ekran logowania z informacją o wygaśnięciu, pokazany raz, nie przy każdym żądaniu | negatywny |
| 8 | Utworzenie ticketu z pustym tytułem | dialog zostaje otwarty, nic nie idzie do API | negatywny |
| 9 | Brak fontu ikon (offline) | klasa `no-icons` i tekstowe zamienniki jak dziś | przypadek brzegowy |
| 10 | Pusta baza (brak tablic i kanałów) | pusty stan tablicy, nawigacja bez błędów w konsoli | przypadek brzegowy |
| 11 | Dwie karty, huddle w kanale | obie widzą się nawzajem (test `turn.spec.js`), opuszczenie huddla zamyka media i socket | pozytywny |
| 12 | Przejście między widokami (tablica → kanał → ticket → wstecz) | brak wycieków: socket presence jeden, listener'y odpinane przy odmontowaniu (sprawdzalne licznikiem w devtools / brak duplikatów wiadomości) | przypadek brzegowy |
| 13 | Zrzuty tablicy, kanału, ticketu, huddla przed/po | brak widocznych różnic; zrzuty dołączone do PR | pozytywny |

## Poza zakresem
- Zmiany wyglądu, nowe funkcje, zmiany API.
- Testy jednostkowe komponentów (Vitest) – krok 4 flow, osobna sesja.
- Przepisanie CSS na moduły / Tailwind.
- Live update wiadomości kanału (osobny punkt z roadmapy w README).

## Uwagi implementacyjne
Struktura (`web/src`, każdy plik ≤ 300 linii, R1/R2 z code-rules):
- `main.tsx`, `App.tsx` (layout `.app` / topbar / nav / main, router), `routes.tsx`.
- `api/` – `client.ts` (request, `ApiError`, CSRF, 401), `endpoints.ts`, `types.ts`.
- `store/` – slice'y Zustand + selektory (`activeBoard`, `activeSprint`, `channelBoard`).
- `features/board`, `features/sprints`, `features/task`, `features/channel`, `features/call`, `features/presence`, `features/auth` – komponenty + akcje danego obszaru.
- `lib/call/*.ts`, `lib/presence/*.ts` – przeniesione klasy bez DOM-u, za kontraktami (`CallSession`, `PresenceSocket`) przekazywanymi do akcji, żeby testy mogły podstawić fałszywkę.
- `styles/` – obecne CSS bez zmian.
- Dzisiejsze „hooki rejestrujące” (`registerCallHooks`, `registerTaskFieldRows`, `registerSprintRow`, `registerPresenceDots`) stają się zwykłymi komponentami w drzewie.

Kolejność: szkielet + API + auth → nawigacja i tablica → ticket → kanał → sprinty → presence → huddle i transkrypcje → Docker/CI/README → usunięcie starego kodu → zrzuty przed/po.

Pliki poza `web/`: `src/config.rs` (domyślne `WEB_DIR`), `Dockerfile` (etap `node:22` budujący `web/dist`), `.dockerignore` (`web/node_modules`, `web/dist`), `.github/workflows/ci.yml` (job `web`; w `e2e` build frontu przed startem Temgi), `README.md` i `CONTRIBUTING.md` (sekcja o buildzie, usunięcie „No build step”), `e2e/tests/*` tylko jeśli selektor przestanie pasować.

Ryzyka:
- Drag&drop tablicy: zostaję przy natywnym HTML5 DnD (test używa `dragTo`), bez biblioteki.
- WebRTC/huddle: najwięcej stanu poza Reactem; trzymam go w klasie `CallSession`, a React tylko renderuje snapshot – tak jak dziś.
- `StrictMode` w dev montuje efekty dwa razy: sockety (presence, signaling) muszą się poprawnie zamykać w cleanupie, inaczej podwójne połączenia.
- Wersje (sprawdzone 16.12.2026 w npm): React 19.3, Vite 8.4, `@vitejs/plugin-react` 6.3, Zustand 5.1, React Router 8.5, TypeScript 6.0.3, ESLint 10 + typescript-eslint 8.76.
