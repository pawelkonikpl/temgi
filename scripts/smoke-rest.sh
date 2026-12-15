#!/bin/bash
# Smoke check of the REST acceptance criteria. Expects a fresh database: docker compose down -v && docker compose up -d
# Signed in as a demo user through Keycloak (scripts/dev-token.sh); TEMGI_TOKEN overrides.
T=${TEMGI_TOKEN:-$("$(dirname "$0")/dev-token.sh" ala)} || exit 1
B=http://localhost:3000
c(){ local m=$1 u=$2 d=$3; if [ -n "$d" ]; then curl -s -H "authorization: Bearer $T" -o /tmp/r -w '%{http_code}' -X $m -H 'content-type: application/json' -d "$d" $B$u; else curl -s -H "authorization: Bearer $T" -o /tmp/r -w '%{http_code}' -X $m $B$u; fi; }
chk(){ echo "#$1 $2 -> got $3 $(head -c 160 /tmp/r)"; }
# Board criteria are numbered B<n> after .github/task/board-ui.md.
chk B1 "200 default board" "$(c GET /boards)"
chk B2 201 "$(c POST /boards '{"slug":"sprint-31","name":"Sprint 31","columns":[{"key":"todo","name":"To Do"},{"key":"in_review","name":"In Review"}]}')"
chk B3 409 "$(c POST /boards '{"slug":"sprint-31","name":"Again","columns":[{"key":"a","name":"A"}]}')"
chk B4a 400 "$(c POST /boards '{"slug":"b4","name":"x","columns":[]}')"
chk B4b 400 "$(c POST /boards '{"slug":"b4","name":"x","columns":[{"key":"a","name":"A"},{"key":"a","name":"B"}]}')"
chk B4c 400 "$(c POST /boards '{"slug":"b4","name":"x","columns":[{"key":"In Review","name":"A"}]}')"
chk B4d 400 "$(c POST /boards '{"slug":"b4","name":"x","columns":[{"key":"a","name":"  "}]}')"
chk B4e 400 "$(c POST /boards "{\"slug\":\"b4\",\"name\":\"x\",\"columns\":$(jq -nc '[range(21)|{key:"c\(.)",name:"x"}]')}")"
chk B5 201 "$(c POST /boards "{\"slug\":\"b20\",\"name\":\"x\",\"columns\":$(jq -nc '[range(20)|{key:"c\(.)",name:("x"*50)}]')}")"
chk B6 404 "$(c POST /boards '{"slug":"b6","name":"x","channel":"nope","columns":[{"key":"a","name":"A"}]}')"
chk 1 "201 TEM-1 status=todo" "$(c POST /tasks '{"board":"sprint-31","title":"Login"}')"
chk 2 "TEM-2" "$(c POST /tasks '{"board":"sprint-31","title":"Signup","description":"OAuth flow"}')"
chk 3a 400 "$(c POST /tasks '{"board":"sprint-31","title":"   "}')"
chk 3b 400 "$(c POST /tasks '{"board":"sprint-31"}')"
chk 4 400 "$(c POST /tasks "{\"board\":\"sprint-31\",\"title\":\"$(printf 'a%.0s' {1..201})\"}")"
chk B8a 400 "$(c POST /tasks '{"title":"No board"}')"
chk B8b 404 "$(c POST /tasks '{"board":"nope","title":"X"}')"
chk B9 200 "$(c PATCH /tasks/TEM-2 '{"status":"in_review"}')"
chk B10 400 "$(c PATCH /tasks/TEM-1 '{"status":"done"}')"
chk 5 400 "$(c PATCH /tasks/TEM-1 '{"status":"blocked"}')"
chk 6 404 "$(c GET /tasks/TEM-999)"
chk B11 "200 in_review first, todo=Backlog" "$(c PUT /boards/sprint-31/columns '[{"key":"in_review","name":"In Review"},{"key":"todo","name":"Backlog"}]')"
chk B12 409 "$(c PUT /boards/sprint-31/columns '[{"key":"todo","name":"Backlog"}]')"
chk B13 "200 c0,qa" "$(c PUT /boards/b20/columns '[{"key":"c0","name":"x"},{"key":"qa","name":"QA"}]')"
chk B14 400 "$(c GET '/tasks?status=todo')"
chk 7 "200 []" "$(c GET '/tasks?board=b20&status=qa')"
chk 8a 201 "$(c POST /channels '{"name":"backend"}')"
chk 8b 409 "$(c POST /channels '{"name":"backend"}')"
chk 9a 400 "$(c POST /channels '{"name":"Backend"}')"
chk 9b 400 "$(c POST /channels '{"name":"a b"}')"
chk 10 404 "$(c POST /channels/nope/messages '{"body":"hi"}')"
c POST /channels/backend/messages '{"body":"How should login handle 2FA?"}' >/dev/null; ROOT=$(jq -r .id /tmp/r)
c POST /channels/backend/messages "{\"body\":\"TOTP first, SMS later\",\"parent_id\":\"$ROOT\"}" >/dev/null; REPLY=$(jq -r .id /tmp/r)
c POST /channels/backend/messages "{\"body\":\"Agreed\",\"parent_id\":\"$ROOT\"}" >/dev/null
chk 11a 400 "$(c POST /channels/backend/messages "{\"body\":\"y\",\"parent_id\":\"$REPLY\"}")"
c POST /channels '{"name":"other"}' >/dev/null
chk 11b 400 "$(c POST /channels/other/messages "{\"body\":\"y\",\"parent_id\":\"$ROOT\"}")"
chk 12a 201 "$(c POST /tasks/TEM-1/pins "{\"message_id\":\"$ROOT\"}")"
chk 12b 200 "$(c POST /tasks/TEM-1/pins "{\"message_id\":\"$ROOT\"}")"
chk 13 400 "$(c POST /tasks/TEM-1/pins "{\"message_id\":\"$REPLY\"}")"
c GET /tasks/TEM-1/context >/dev/null; echo "#14 threads=$(jq '.threads|length' /tmp/r) replies=$(jq -c '[.threads[0].replies[].body]' /tmp/r)"
c GET /tasks/TEM-2/context >/dev/null; echo "#15 threads=$(jq '.threads|length' /tmp/r)"
for i in $(seq 1 20); do curl -s -H "authorization: Bearer $T" -X POST -H 'content-type: application/json' -d "{\"board\":\"sprint-31\",\"title\":\"P$i\"}" $B/tasks -o /tmp/p$i & done; wait
echo "#19 distinct keys: $(cat /tmp/p{1..20} | jq -r .key | sort -u | wc -l)"
