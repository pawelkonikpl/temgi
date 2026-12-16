# Transkrypcja huddli (lokalnie, bez płatnych API)

Status: approved

## Cel
Decyzje z rozmów giną. Huddle ma dać się transkrybować lokalnie, a transkrypcja i jej streszczenie trafiają do kanału i (opcjonalnie) do zadania, więc `get_task_context` w MCP widzi także to, co ustalono na rozmowie.

## Ważne ustalenie
**Ollama nie rozpoznaje mowy.** Według dokumentacji (grudzień 2026) ma tylko zamianę tekstu na mowę (`/v1/audio/speech`, model Phonon), bez endpointu `/v1/audio/transcriptions`. Dlatego:
- **Mowa → tekst**: lokalny serwer Whisper z API zgodnym z OpenAI (`POST /v1/audio/transcriptions`), np. obraz `speaches` (faster-whisper) albo `whisper.cpp` server. Temgi zna tylko kontrakt HTTP, więc serwer da się wymienić.
- **Streszczenie (decyzje, zadania do zrobienia)**: Ollama (`POST /api/chat`) z lokalnym modelem tekstowym (domyślnie `llama3.2`, konfigurowalne).
Oba działają na CPU (Whisper `small`/`base` w czasie zbliżonym do rzeczywistego na kilku rdzeniach), bez internetu.

## Definicje
- **Transkrypcja huddla**: włączana przyciskiem „Transcribe” w doku przez dowolnego uczestnika; wszyscy w pokoju widzą baner „Transcription on” (zgoda: każdy wie, że jest nagrywany). Wyłącza ją ponowny klik lub koniec huddla.
- **Nagrywany uczestnik**: każdy klient w pokoju z włączoną transkrypcją nagrywa **tylko własny mikrofon** (MediaRecorder, `audio/webm;codecs=opus`) w kawałkach po 15 s i wysyła je do Temgi. Wyciszony mikrofon = brak kawałków. Dzięki temu autor każdej wypowiedzi jest znany bez rozpoznawania mówców.
- **Kawałek (chunk)**: maks. 2 MB, maks. 20 s, tylko `audio/webm` lub `audio/ogg`; wysyłany `POST /channels/{name}/call/transcript/chunks` (multipart) z `started_at`. Kawałki z pokoju bez włączonej transkrypcji albo od kogoś spoza pokoju → odrzucone.
- **Segment**: wynik transkrypcji kawałka: `{author, author_id, started_at, text}`. Pusty tekst (cisza) nie jest zapisywany. Audio nie jest przechowywane po transkrypcji.
- **Transkrypt**: segmenty jednej sesji transkrypcji posortowane po `started_at`; zapisany w Postgresie (`call_transcripts`, `call_transcript_segments`).
- **Podsumowanie**: po zakończeniu sesji Temgi wysyła transkrypt do Ollamy i zapisuje Markdown z sekcjami „Summary”, „Decisions”, „Action items”. Gdy Ollama nie odpowie w 120 s albo jest wyłączona, transkrypt zostaje bez podsumowania (stan `summary_failed`), a w UI jest „Retry summary”.
- **Publikacja**: po zakończeniu sesji w kanale pojawia się wiadomość „Huddle transcript · 12 min · 3 people” z podsumowaniem; transkrypt da się przypiąć do zadania tak jak wątek (`POST /tasks/{key}/transcripts`).

## Interfejsy
- Zmienne: `STT_URL` (np. `http://whisper:8000/v1`), `STT_MODEL` (np. `Systran/faster-whisper-small`), `STT_LANGUAGE` (opcjonalnie, np. `pl`), `OLLAMA_URL` (np. `http://ollama:11434`), `SUMMARY_MODEL` (domyślnie `llama3.2`). Brak `STT_URL` → przycisk „Transcribe” wyłączony z podpowiedzią.
- REST: `POST .../call/transcript` `{on: bool}`, `POST .../call/transcript/chunks`, `GET /channels/{name}/transcripts`, `GET /transcripts/{id}`, `POST /transcripts/{id}/summary` (ponów), `POST /tasks/{key}/transcripts` `{transcript_id}`.
- Sygnalizacja huddla: nowa wiadomość serwera `transcription {on, by}`.
- MCP: `get_task_context` pokazuje przypięte transkrypty (podsumowanie + pełny tekst); nowe narzędzie `get_transcript(id)`.
- `docker-compose.yml`: opcjonalny profil `transcription` z usługami `whisper` (speaches) i `ollama`, żeby zwykłe `docker compose up` nie ściągało gigabajtów modeli.

## Kryteria akceptacji (skrót, do rozwinięcia po akceptacji kierunku)

| # | Wejście / sytuacja | Oczekiwany wynik | Rodzaj |
|---|---|---|---|
| R1 | Dwie osoby w huddlu, A włącza „Transcribe” | obie widzą baner „Transcription on · started by A” | pozytywny |
| R2 | A i B mówią po zdaniu (fałszywe urządzenie z plikiem WAV w Playwright, STT podmienione atrapą w CI) | po wyłączeniu w kanale jest wiadomość z transkryptem; segmenty przypisane do właściwych osób | pozytywny |
| R3 | Kawałek 3 MB / 25 s / `audio/mp4` / od osoby spoza pokoju / przy wyłączonej transkrypcji | 400 / 400 / 400 / 403 / 409, nic nie zapisane | negatywny |
| R4 | Cisza (STT zwraca pusty tekst) | brak segmentu | brzegowy |
| R5 | Ollama wyłączona | transkrypt zapisany, stan `summary_failed`, „Retry summary” działa po włączeniu | negatywny |
| R6 | Brak `STT_URL` | przycisk wyłączony, `POST .../transcript {on:true}` → 409 | negatywny |
| R7 | Przypięcie do zadania, potem MCP `get_task_context` | Markdown zawiera „Huddle transcript” z decyzjami | pozytywny |
| R8 | Pliki audio | po transkrypcji nie ma ich na dysku ani w bazie | negatywny |

## Poza zakresem
Rozpoznawanie mówców z jednego strumienia, transkrypcja na żywo słowo po słowie, tłumaczenie, nagrywanie wideo, „Convert transcript to task” (osobna zmiana), wdrożenie modeli na VPS.

## Pytania do Ciebie
1. ~~Silnik~~: rozstrzygnięte 16.12.2026, lokalny Whisper (speaches) do mowy + Ollama do streszczeń.
2. ~~Język~~: rozstrzygnięte 16.12.2026, rozmowy głównie po angielsku: w przykładzie `STT_LANGUAGE=en`, model `Systran/faster-whisper-small.en` (szybszy i dokładniejszy dla angielskiego na CPU); `STT_LANGUAGE` pusty = autodetekcja.

## Notatki z implementacji
- Tabele nazywają się `transcripts`, `transcript_segments`, `task_transcripts` (migracja `0007`); jeden nagrywany transkrypt na kanał (unikalny indeks częściowy).
- Wiadomość huddla to `transcription {on, by, transcript_id}`; wysyłana wszystkim przy przełączeniu i nowym osobom zaraz po `welcome`.
- Po wyłączeniu transkrypt jest w stanie `processing` przez `TRANSCRIPT_GRACE_SECS` (domyślnie 20 s, maks. 120), żeby doszły ostatnie kawałki (kawałek z `started_at` ≤ końca sesji jest jeszcze przyjmowany); potem powstaje podsumowanie i wiadomość „Huddle notes” w kanale.
- MCP: oprócz `get_transcript` są `list_transcripts` i `pin_transcript`; `get_task_context` pokazuje przypięte transkrypty.
- Usługa w compose nazywa się `speaches` (profil `transcription`, razem z `ollama`).
- Testy: `tests/transcripts.rs` (API, atrapy STT i Ollamy), `e2e/tests/transcripts.spec.js` (UI, atrapa `e2e/fake-speech.mjs`, fałszywy mikrofon Chromium; R1 i R2 z dwiema osobami). Testy UI transkrypcji pomijają się, gdy serwer nie ma `STT_URL`/`OLLAMA_URL` (w CI są ustawione).
- Ograniczenie: czat nie odświeża się na żywo, więc notatki z huddla widać po przeładowaniu kanału (dopisane do „Good first issues”).
