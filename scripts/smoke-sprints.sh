#!/bin/bash
# Smoke check of the sprint criteria S1-S16, S24, S28 (.github/task/sprints.md). Creates its own boards; run on any database.
# Signed in as a demo user through Keycloak (scripts/dev-token.sh); TEMGI_TOKEN overrides.
T=${TEMGI_TOKEN:-$("$(dirname "$0")/dev-token.sh" ala)} || exit 1
B=localhost:3000; c(){ local m=$1 u=$2 d=$3; if [ -n "$d" ]; then curl -s -H "authorization: Bearer $T" -o /tmp/r -w '%{http_code}' -X $m -H 'content-type: application/json' -d "$d" $B$u; else curl -s -H "authorization: Bearer $T" -o /tmp/r -w '%{http_code}' -X $m $B$u; fi; }
chk(){ echo "#$1 $2 -> got $3 $(head -c 140 /tmp/r)"; }
n=$RANDOM; A=spr-a-$n; Z=spr-z-$n
c POST /boards "{\"slug\":\"$A\",\"name\":\"Sprint board\",\"columns\":[{\"key\":\"todo\",\"name\":\"To Do\"},{\"key\":\"doing\",\"name\":\"Doing\"},{\"key\":\"fin\",\"name\":\"Finished\"}]}" >/dev/null
c POST /boards "{\"slug\":\"$Z\",\"name\":\"Other board\",\"columns\":[{\"key\":\"todo\",\"name\":\"To Do\"}]}" >/dev/null
chk S1 "201 planned" "$(c POST /boards/$A/sprints '{"name":"Sprint 31","start_date":"2026-12-09","end_date":"2026-12-20"}')"; S31=$(jq -r .id /tmp/r)
chk S2a 400 "$(c POST /boards/$A/sprints '{"name":"  ","start_date":"2026-12-09","end_date":"2026-12-20"}')"
chk S2b 400 "$(c POST /boards/$A/sprints "{\"name\":\"$(printf 'a%.0s' {1..101})\",\"start_date\":\"2026-12-09\",\"end_date\":\"2026-12-20\"}")"
chk S2c 400 "$(c POST /boards/$A/sprints '{"name":"x","start_date":"2026-12-20","end_date":"2026-12-09"}')"
chk S2d 400 "$(c POST /boards/$A/sprints '{"name":"x","start_date":"2026-13-01","end_date":"2026-12-09"}')"
chk S2e 400 "$(c POST /boards/$A/sprints '{"name":"x","start_date":"2026-12-09","end_date":"2026-12-09","state":"done"}')"
chk S3 201 "$(c POST /boards/$A/sprints '{"name":"Sprint 32","start_date":"2027-01-04","end_date":"2027-01-04"}')"; S32=$(jq -r .id /tmp/r)
chk S4 404 "$(c POST /boards/nope-$n/sprints '{"name":"x","start_date":"2026-12-09","end_date":"2026-12-09"}')"
chk S5 "200 active" "$(c PATCH /sprints/$S31 '{"state":"active"}')"
chk S6 409 "$(c PATCH /sprints/$S32 '{"state":"active"}')"; c GET /sprints/$S32 >/dev/null; echo "   S32 state: $(jq -r .state /tmp/r)"
chk S7 201 "$(c POST /boards/$Z/sprints '{"name":"Z1","start_date":"2026-12-09","end_date":"2026-12-20","state":"active"}')"; SZ=$(jq -r .id /tmp/r)
c POST /tasks "{\"board\":\"$A\",\"title\":\"One\"}" >/dev/null; K1=$(jq -r .key /tmp/r)
c POST /tasks "{\"board\":\"$A\",\"title\":\"Two\"}" >/dev/null; K2=$(jq -r .key /tmp/r)
chk S8 "200 sprint=$S31" "$(c PATCH /tasks/$K1 "{\"sprint\":\"$S31\"}")"
chk S9a 400 "$(c PATCH /tasks/$K1 "{\"sprint\":\"$SZ\"}")"
chk S9b 404 "$(c PATCH /tasks/$K1 '{"sprint":"00000000-0000-0000-0000-000000000000"}')"
chk S9c 400 "$(c PATCH /tasks/$K1 '{"sprint":"abc"}')"
chk S10 "200 sprint=null" "$(c PATCH /tasks/$K2 '{"sprint":""}')"
c POST /boards/$A/sprints '{"name":"Old","start_date":"2026-11-01","end_date":"2026-11-14","state":"closed"}' >/dev/null; SOLD=$(jq -r .id /tmp/r)
chk S11 400 "$(c PATCH /tasks/$K2 "{\"sprint\":\"$SOLD\"}")"
chk S16 201 "$(c POST /tasks "{\"board\":\"$A\",\"title\":\"Three\",\"sprint\":\"$S31\",\"status\":\"fin\"}")"
c POST /tasks "{\"board\":\"$A\",\"title\":\"Four\",\"sprint\":\"$S31\"}" >/dev/null
chk S12a "200 3 tasks" "$(c GET "/tasks?board=$A&sprint=$S31")"; jq -c '[.[].title]' /tmp/r
chk S12b "200 []" "$(c GET "/tasks?board=$A&sprint=$S32")"
chk S13a 400 "$(c GET "/tasks?sprint=$S31")"
chk S13b 400 "$(c GET "/tasks?board=$Z&sprint=$S31")"
c GET /sprints/$S31 >/dev/null; echo "#S14a 3/1 -> $(jq -c '[.task_count,.completed_count]' /tmp/r)"
c PUT /boards/$A/columns '[{"key":"todo","name":"To Do"},{"key":"doing","name":"Doing"},{"key":"fin","name":"Finished"},{"key":"shipped","name":"Shipped"}]' >/dev/null
c GET /sprints/$S31 >/dev/null; echo "#S14b 3/0 -> $(jq -c '[.task_count,.completed_count]' /tmp/r)"
chk S15 "200 active, planned, closed" "$(c GET /boards/$A/sprints)"; jq -c '[.[]|.name+":"+.state]' /tmp/r
chk S28 "200 sprints of $A and $Z" "$(c GET /sprints)"; jq -c --arg a $A --arg z $Z '[.[]|select(.board==$a or .board==$z)|.board+":"+.name]' /tmp/r
# S24: MCP list_sprints and list_tasks with a sprint.
U=http://localhost:3000/mcp
H=(-H 'content-type: application/json' -H 'accept: application/json, text/event-stream')
curl -s -H "authorization: Bearer $T" -D /tmp/h "${H[@]}" $U -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}' >/dev/null
SID=$(grep -i mcp-session-id /tmp/h | awk '{print $2}' | tr -d '\r')
S=(-H "mcp-session-id: $SID" -H 'mcp-protocol-version: 2025-06-18')
curl -s -H "authorization: Bearer $T" "${H[@]}" "${S[@]}" $U -d '{"jsonrpc":"2.0","method":"notifications/initialized"}' >/dev/null
call(){ curl -s -H "authorization: Bearer $T" "${H[@]}" "${S[@]}" $U -d "$1" | sed -n 's/^data: //p' | grep -v '^$'; }
echo "#S24a list_sprints"; call "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"list_sprints\",\"arguments\":{\"board\":\"$A\"}}}" | jq -r '.result.content[0].text'
echo "#S24b list_tasks sprint"; call "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"list_tasks\",\"arguments\":{\"board\":\"$A\",\"sprint\":\"$S31\"}}}" | jq -r '.result.content[0].text'
echo "#S24c context shows sprint"; call "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"get_task_context\",\"arguments\":{\"task_key\":\"$K1\"}}}" | jq -r '.result.content[0].text' | grep Sprint
