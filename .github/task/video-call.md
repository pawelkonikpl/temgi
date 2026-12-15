# Widok rozmowy wideo (huddle)

Status: approved

## Cel
Dodać do Temgi rozmowę wideo przypiętą do kanału ("huddle"), wyglądającą jak ekran "Video Call & Screen Sharing" z makiety rewizji 3: nagłówek rozmowy, scena z udostępnianym ekranem, pasek uczestników i dok z przyciskami. Rozmowa działa naprawdę (kamera, mikrofon, udostępnianie ekranu), a nie jako atrapa.

## Podejście techniczne (decyzja)
- **WebRTC peer-to-peer w topologii mesh**: każdy uczestnik ma osobne `RTCPeerConnection` z każdym innym. Media nie przechodzą przez nasz serwer.
- **Sygnalizacja przez backend**: nowy endpoint WebSocket `GET /channels/{name}/call/ws` w axum (feature `ws`). Serwer tylko przekazuje wiadomości SDP/ICE między uczestnikami tego samego pokoju i rozgłasza kto wszedł, wyszedł i jaki ma stan (mikrofon, kamera, udostępnianie).
- **Stan pokoi tylko w pamięci** procesu (bez tabel w Postgresie). Restart serwera kończy wszystkie rozmowy.
- **Renegocjacja** (np. włączenie udostępniania ekranu w trakcie) wzorcem "perfect negotiation" z dokumentacji MDN.
- **STUN**: domyślnie `stun:stun.l.google.com:19302`, nadpisywalny zmienną `ICE_SERVERS` (lista URL po przecinku), podawany klientowi przez `GET /call-config`. TURN poza zakresem.
- Dlaczego tak: zero zewnętrznych usług, mała zmiana w backendzie, wystarcza dla małego zespołu. Mesh skaluje się słabo, więc pokój ma limit uczestników. SFU (np. LiveKit) to osobna, przyszła zmiana.

## Definicje
- **Huddle (pokój rozmowy)**: rozmowa przypisana do jednego istniejącego kanału, identyfikowana nazwą kanału. Kanał ma co najwyżej jeden pokój. Pokój istnieje, dopóki jest w nim co najmniej jeden uczestnik; znika, gdy wyjdzie ostatni.
- **Aktywny huddle**: pokój z co najmniej jednym uczestnikiem.
- **Uczestnik**: jedno otwarte połączenie WebSocket w pokoju, które przeszło `join`. Ma `peer_id` (UUID nadany przez serwer), `name` (nazwa z paska górnego, 1–40 znaków po przycięciu spacji) i stan `{mic, cam, sharing}` (bool). Ta sama nazwa w dwóch kartach przeglądarki to dwóch uczestników.
- **Limit pokoju**: 6 uczestników. Siódmy dostaje odmowę `room_full`.
- **Wiadomość sygnalizacyjna**: JSON `{type, ...}` po WebSocket. Typy od klienta: `join {name}`, `signal {to, data}`, `state {mic, cam, sharing}`. Typy od serwera: `welcome {peer_id, peers}`, `peer_joined {peer}`, `peer_left {peer_id}`, `signal {from, data}`, `state {peer_id, mic, cam, sharing}`, `error {code, message}`. `data` to nieprzezroczysty obiekt (SDP lub kandydat ICE), serwer go nie czyta, ale limituje rozmiar do 64 KB na wiadomość.
- **Prelegent (udostępniający)**: uczestnik ze stanem `sharing: true`. Gdy jest kilku, scena pokazuje tego, który zaczął najpóźniej.
- **Czas trwania** w nagłówku: liczony od chwili, gdy ten klient dołączył (serwer nie zna startu pokoju sprzed restartu, więc nie udajemy).

## Warunki wstępne i gwarancje
- Kanał musi istnieć (inaczej `error not_found` i zamknięcie gniazda).
- Pierwsza wiadomość klienta musi być `join` z poprawną nazwą; inna wiadomość przed `join` → `error bad_request` i zamknięcie.
- `signal.to` musi wskazywać uczestnika tego samego pokoju; inaczej `error not_found`, połączenie zostaje otwarte.
- Zamknięcie gniazda (też zerwanie) = wyjście z pokoju; pozostali dostają `peer_left` w ciągu 1 s.
- Przeglądarka: `getUserMedia` wymaga `localhost` lub HTTPS. Bez zgody na kamerę/mikrofon użytkownik dołącza jako słuchacz (inicjały zamiast obrazu, `mic:false, cam:false`).

## Kryteria akceptacji

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| 1 | Widok kanału `#retrieval-latency`, klik "Start huddle" | Adres zmienia się na `#/channels/retrieval-latency/call`, przeglądarka pyta o kamerę i mikrofon, po zgodzie widać własny kafelek "Imię (You)" z obrazem | pozytywny |
| 2 | Dwie karty (Chromium z `--use-fake-device-for-media-stream`) dołączają do tego samego kanału | W każdej karcie 2 kafelki, wideo drugiej osoby gra (`videoWidth > 0`) w ciągu 10 s | pozytywny |
| 3 | A klika "Mute" | U A etykieta "Unmute"; u B przy A ikona `mic_off` i podpis "Muted"; ścieżka audio A ma `enabled=false` | pozytywny |
| 4 | A klika "Camera" (wyłącza) | U B kafelek A pokazuje inicjały zamiast obrazu; ponowny klik przywraca obraz | pozytywny |
| 5 | A klika "Share screen" i wybiera okno | U obu scena pokazuje ekran A z paskiem "A is sharing", u B kafelek A ma podpis "Sharing screen"; "Stop sharing" (lub zatrzymanie z paska przeglądarki) chowa scenę | pozytywny |
| 6 | Nikt nie udostępnia | Sceny nie ma, kafelki uczestników zajmują środek | przypadek brzegowy |
| 7 | B klika "Leave huddle" lub zamyka kartę | U A kafelek B znika w ciągu 1 s, licznik uczestników maleje; B wraca do widoku kanału | pozytywny |
| 8 | Nawigacja: w pokoju 2 osoby | Lewy panel ma "Active huddles" z liczbą 1; nagłówek kanału pokazuje "Huddle live · 2 in room" i "Join huddle"; `GET /channels/{name}/call` zwraca 2 uczestników | pozytywny |
| 9 | Ostatnia osoba wychodzi | `GET /channels/{name}/call` zwraca `{"participants": []}`, "Active huddles" pokazuje 0 | przypadek brzegowy |
| 10 | Siódma osoba dołącza do pełnego pokoju | Dostaje `error room_full`, UI pokazuje komunikat "Huddle is full (6/6)", nikt w pokoju nic nie zauważa | negatywny |
| 11 | WS do nieistniejącego kanału `nope` | `error not_found`, gniazdo zamknięte; `GET /channels/nope/call` → 404 | negatywny |
| 12 | Pierwsza wiadomość to `signal`, nie `join` | `error bad_request`, gniazdo zamknięte | negatywny |
| 13 | `join` z pustą nazwą lub nazwą 41 znaków | `error validation`, gniazdo zamknięte; UI nie wpuszcza bez nazwy w pasku górnym i prosi o jej wpisanie | negatywny |
| 14 | `signal.to` = UUID spoza pokoju | `error not_found`, połączenie trwa, nikt inny nic nie dostaje | negatywny |
| 15 | `signal` większy niż 64 KB | `error too_large`, wiadomość nie jest przekazana | negatywny |
| 16 | Odmowa dostępu do kamery i mikrofonu | Użytkownik jest w pokoju jako słuchacz, widzi i słyszy innych, przyciski Mute/Camera są wyłączone z podpowiedzią | przypadek brzegowy |
| 17 | "New ticket" w doku | Otwiera istniejący formularz nowego zadania dla tablicy połączonej z kanałem; gdy kanał nie ma tablicy, przycisk jest wyłączony z podpowiedzią | pozytywny |
| 18 | "Invite squad" | Kopiuje link `.../#/channels/<name>/call` do schowka i pokazuje toast | pozytywny |
| 19 | `ICE_SERVERS` nieustawione / ustawione | `GET /call-config` zwraca `{"ice_servers":[{"urls":["stun:stun.l.google.com:19302"]}]}` / podane URL-e | pozytywny |
| 20 | Istniejące API i MCP | `scripts/smoke-rest.sh` i `scripts/smoke-mcp.sh` przechodzą bez zmian | regresja |

## Poza zakresem
- Ekran transkrypcji i przycisk "Convert meeting transcript to task" (nie ma nagrywania ani rozpoznawania mowy).
- Nagrywanie, czat wewnątrz rozmowy, podnoszenie ręki, reakcje.
- Serwer TURN (rozmowy przez restrykcyjne NAT-y mogą się nie połączyć) i SFU.
- Logowanie i uprawnienia: jak w reszcie aplikacji, kto zna nazwę kanału, ten może dołączyć.
- Zapisywanie historii rozmów w bazie i narzędzia MCP do rozmów.
- Statystyki "1080p · 60fps" z makiety (pokazujemy tylko rozdzielczość, jeśli jest dostępna).

## Notatki implementacyjne
Backend (Rust, kolejność):
1. `Cargo.toml`: `axum` z feature `ws`.
2. `src/domain/call.rs`: typy `Participant`, `ParticipantState`, `ClientMsg`/`ServerMsg` (serde, `tag = "type"`), walidacja nazwy i rozmiaru. Kontrakt `CallRooms` (trait) w `src/domain/ports.rs`: `join`, `leave`, `relay`, `set_state`, `participants`.
3. `src/infra/memory/call_rooms.rs`: implementacja w pamięci (`Mutex<HashMap<channel, Room>>`, kanał `mpsc` per uczestnik).
4. `src/service/calls.rs`: sprawdza istnienie kanału przez `ChatRepo`, limit pokoju, deleguje do `CallRooms`.
5. `src/api/rest/call_ws.rs`: upgrade WS, pętla czytania/pisania; `src/api/rest/calls.rs`: `GET /channels/{name}/call`, `GET /call-config`. `ICE_SERVERS` w `src/config.rs`.

Frontend (bez buildu):
6. `web/js/call/signaling.js` (klient WS), `web/js/call/media.js` (lokalne strumienie, mute/kamera/ekran), `web/js/call/peers.js` (mesh + perfect negotiation), `web/js/call/session.js` (spina trzy powyższe, wystawia stan do store).
7. `web/js/views/call.js` (nagłówek + scena), `web/js/views/call-tiles.js` (kafelki), `web/js/views/call-dock.js` (przyciski), `web/css/call.css`.
8. Routing `#/channels/<name>/call` w `main.js`, wpis "Active huddles" w `nav.js`, przycisk "Start/Join huddle" w widoku kanału, metody w `api.js`.
9. README: sekcja o rozmowach, `ICE_SERVERS`, wymóg HTTPS poza localhost.

Ryzyka i zależności:
- Frontend opiera się na rewizji 3 UI (już na `main`, commit `bedc206`): trasa dopisana do tabeli `ROUTES` w `main.js`, przycisk huddle przez punkt rozszerzenia akcji w nagłówku `views/channel.js`. Pliki tamtego wątku zmieniam tylko w tych miejscach.
- Weryfikacja w przeglądarce: Playwright z flagami fałszywych urządzeń (`--use-fake-ui-for-media-stream --use-fake-device-for-media-stream`), dwie karty na `localhost`. Udostępniania ekranu nie da się w pełni zautomatyzować w headless; sprawdzę je flagą `--auto-select-desktop-capture-source` lub opiszę jako test ręczny.
- Każdy plik do ~300 linii (code-rules R1); kontrakt `CallRooms` po stronie domeny (R2).
