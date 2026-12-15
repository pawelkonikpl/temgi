# Dane demo: przykładowa rozmowa na świeżej bazie

Status: approved

## Cel
Po `docker compose up --build` na pustej bazie aplikacja nie ma żadnego kanału, więc nie ma żadnej historii rozmów do obejrzenia. Zapis i odczyt wiadomości działają (sprawdzone: wiadomość wysłana przez REST jest widoczna w `#/channels/<nazwa>` po przeładowaniu strony). Jednym poleceniem chcemy móc wypełnić bazę przykładowym kanałem z rozmową, połączonym z tablicą i ticketami, żeby od razu było co oglądać i testować.

## Definicje
- **Dane demo**: kanał `general`, połączony z tablicą `default`; 3 tickety na tablicy `default` w różnych kolumnach; 6 wiadomości głównych w `general` od co najmniej 3 autorów, z których co najmniej 2 wspominają klucze ticketów (`TEM-n`); jeden wątek (wiadomość główna + 2 odpowiedzi) przypięty do jednego z ticketów.
- **Świeża baza**: baza po migracjach, bez kanału `general`.
- **Skrypt seed**: `scripts/seed-demo.sh`, który tworzy dane demo wyłącznie przez publiczne REST API (tak jak `scripts/smoke-rest.sh`), pod adresem `TEMGI_URL` (domyślnie `http://localhost:3000`).
- **Ponowne uruchomienie**: wywołanie skryptu, gdy kanał `general` już istnieje.

## Warunki wstępne i gwarancje
- Aplikacja działa i odpowiada `ok` na `/health`; tablica `default` istnieje (tworzy ją migracja 0002).
- Skrypt niczego nie kasuje i nie zmienia istniejących wiadomości ani ticketów.
- Po udanym przebiegu dane demo istnieją, skrypt kończy się kodem 0 i wypisuje link do kanału.
- Brak zmian w kodzie aplikacji i w migracjach: produkcyjna baza nigdy nie dostaje danych demo sama z siebie.

## Kryteria akceptacji

| # | Sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| 1 | Świeża baza, `./scripts/seed-demo.sh` | kod 0; `GET /channels` zawiera `general`; `GET /channels/general/messages` zwraca 8 wiadomości (6 głównych + 2 odpowiedzi) | pozytywny |
| 2 | Po #1, `GET /boards/default` | `channel` = `general` | pozytywny |
| 3 | Po #1, `GET /tasks?board=default` | 3 tickety, w co najmniej 2 różnych kolumnach | pozytywny |
| 4 | Po #1, `GET /tasks/<ticket z pinem>/context` | zawiera wątek z 2 odpowiedziami | pozytywny |
| 5 | Po #1, otwarcie `http://localhost:3000/#/channels/general` | widać 6 wiadomości, podglądy ticketów przy wiadomościach z kluczami i chip „2 replies in thread” | pozytywny |
| 6 | Ponowne uruchomienie (kanał `general` istnieje) | kod 0, komunikat „demo data already present”, liczba wiadomości i ticketów bez zmian | przypadek brzegowy |
| 7 | Aplikacja nie działa (`/health` nie odpowiada) | kod różny od 0, komunikat z adresem, pod którym szukano aplikacji; nic nie zostało utworzone | negatywny |
| 8 | Tablica `default` usunięta lub przemianowana na inny slug | kod różny od 0 z komunikatem o braku tablicy `default`, zanim powstanie kanał | negatywny |
| 9 | Klucze `TEM-n` w wiadomościach | odpowiadają ticketom faktycznie utworzonym w tym przebiegu (numery brane z odpowiedzi API, nie wpisane na sztywno) | przypadek brzegowy |

## Poza zakresem
- Wyświetlanie odpowiedzi w wątkach w UI, automatyczne odświeżanie kanału, historia huddli: osobne zmiany, jeśli okażą się potrzebne.
- Seed uruchamiany automatycznie przy starcie lub przez migrację.

## Uwagi do implementacji
1. `scripts/seed-demo.sh` (bash + curl + jq, jak `smoke-rest.sh`): sprawdź `/health`, sprawdź `GET /boards/default`, sprawdź czy `general` istnieje (jeśli tak, zakończ z kodem 0), utwórz kanał, podłącz tablicę (`PATCH /boards/default {"channel":"general"}`), utwórz 3 tickety i zapamiętaj ich klucze, wyślij wiadomości, wyślij 2 odpowiedzi do jednej z nich, przypnij wątek (`POST /tasks/<key>/pins`).
2. README: sekcja „Run” dostaje jedną linię o `./scripts/seed-demo.sh`.
3. Ryzyko: znaczniki czasu wszystkich wiadomości będą z tej samej minuty (API nie przyjmuje `created_at`); akceptujemy.
