#!/bin/bash
# Smoke check of the sprint criteria S1-S16 (.github/task/sprints.md). Creates its own boards; run on any database.
B=localhost:3000; c(){ local m=$1 u=$2 d=$3; if [ -n "$d" ]; then curl -s -o /tmp/r -w '%{http_code}' -X $m -H 'content-type: application/json' -d "$d" $B$u; else curl -s -o /tmp/r -w '%{http_code}' -X $m $B$u; fi; }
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
