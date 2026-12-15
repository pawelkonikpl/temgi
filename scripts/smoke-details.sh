#!/bin/bash
# Smoke check of acceptance criteria and comments (.github/task/ticket-detail.md, D1-D8). Run after smoke-rest.sh.
# Signed in as a demo user through Keycloak (scripts/dev-token.sh); TEMGI_TOKEN overrides.
T=${TEMGI_TOKEN:-$("$(dirname "$0")/dev-token.sh" ala)} || exit 1
B=localhost:3000; c(){ local m=$1 u=$2 d=$3; if [ -n "$d" ]; then curl -s -H "authorization: Bearer $T" -o /tmp/r -w '%{http_code}' -X $m -H 'content-type: application/json' -d "$d" $B$u; else curl -s -H "authorization: Bearer $T" -o /tmp/r -w '%{http_code}' -X $m $B$u; fi; }
chk(){ echo "#$1 $2 -> got $3 $(head -c 120 /tmp/r)"; }
chk D1 201 "$(c POST /tasks/TEM-3/criteria '{"text":"Quantize shard vectors to int8 in staging warm-up"}')"; CID=$(jq -r .id /tmp/r)
c POST /tasks/TEM-3/criteria '{"text":"Recall delta within 0.4% on golden eval set"}' >/dev/null
c POST /tasks/TEM-3/criteria '{"text":"Run 4k QPS burst soak test for 30 minutes"}' >/dev/null
chk D1b "list 3" "$(c GET /tasks/TEM-3/criteria)"; jq -c '[.[].text]' /tmp/r
chk D2a 400 "$(c POST /tasks/TEM-3/criteria '{"text":"  "}')"
chk D2b 400 "$(c POST /tasks/TEM-3/criteria "{\"text\":\"$(printf 'a%.0s' {1..301})\"}")"
for i in $(seq 1 49); do c POST /tasks/TEM-2/criteria "{\"text\":\"c$i\"}" >/dev/null; done
chk D3a 201 "$(c POST /tasks/TEM-2/criteria '{"text":"fifty"}')"
chk D3b 400 "$(c POST /tasks/TEM-2/criteria '{"text":"fifty-one"}')"
chk D4 "200 done" "$(c PATCH /tasks/TEM-3/criteria/$CID '{"done":true}')"
chk D5a 404 "$(c PATCH /tasks/TEM-2/criteria/$CID '{"done":true}')"
chk D5b 404 "$(c DELETE /tasks/TEM-3/criteria/00000000-0000-0000-0000-000000000000)"
chk D6a 404 "$(c POST /tasks/TEM-999/criteria '{"text":"x"}')"
chk D6b 404 "$(c POST /tasks/TEM-999/comments '{"body":"b"}')"
chk D7 201 "$(c POST /tasks/TEM-3/comments '{"body":"Combined P99 dropped to 42ms with TEM-4 batching."}')"
c POST /tasks/TEM-3/comments '{"body":"Keeping this in progress until the soak test."}' >/dev/null
chk D7b "2 asc" "$(c GET /tasks/TEM-3/comments)"; jq -c '[.[].author]' /tmp/r
chk D8a "201 author = signed-in user (body's author ignored)" "$(c POST /tasks/TEM-3/comments '{"author":"  ","body":"b"}')"
chk D8b 400 "$(c POST /tasks/TEM-3/comments '{"body":"  "}')"
