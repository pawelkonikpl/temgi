#!/bin/bash
# Fills a fresh database with demo data: channel #general linked to the default board,
# three tickets, a conversation mentioning them and one thread pinned to a ticket, plus a
# Design board restricted to the /design group.
# Uses only the public REST API, signed in through Keycloak as the demo users Ala, Bartek and
# Celina (scripts/dev-token.sh), so each message has its real author. Safe to re-run: does nothing when #general already exists.
# Plan and acceptance criteria: .github/task/demo-seed.md
set -euo pipefail

B=${TEMGI_URL:-http://localhost:3000}

die() { echo "seed-demo: $*" >&2; exit 1; }

DEV_TOKEN="$(dirname "$0")/dev-token.sh"
declare -A TOKENS
for user in ala bartek celina; do
  TOKENS[$user]=$("$DEV_TOKEN" "$user") || die "cannot sign in as $user (is Keycloak up? docker compose up -d keycloak)"
done
AS=ala  # the user whose token api() sends

# api METHOD PATH [JSON] -> prints the response body; fails on any non-2xx status.
api() {
  local out code
  out=$(mktemp)
  code=$(curl -s -o "$out" -w '%{http_code}' -X "$1" -H "authorization: Bearer ${TOKENS[$AS]}" -H 'content-type: application/json' ${3:+-d "$3"} "$B$2") \
    || { rm -f "$out"; die "cannot reach $B$2"; }
  [[ $code == 2* ]] || { cat "$out" >&2; rm -f "$out"; die "$1 $2 -> HTTP $code"; }
  cat "$out"; rm -f "$out"
}

task() { api POST /tasks "$(jq -nc --arg t "$1" --arg d "$2" --arg a "$3" --arg s "$4" \
  '{board:"default", title:$t, description:$d, status:$s} + (if $a == "" then {} else {assignee:$a} end)')" | jq -r .key; }

# say AUTHOR BODY [PARENT_ID] -> prints the new message id.
# The author is whoever signs the request: AUTHOR picks the demo user's token.
say() { AS=${1,,}; api POST /channels/general/messages "$(jq -nc --arg b "$2" --arg p "${3:-}" \
  '{body:$b} + (if $p == "" then {} else {parent_id:$p} end)')" | jq -r .id; AS=ala; }

check_preconditions() {
  curl -sf "$B/health" >/dev/null || die "Temgi is not answering at $B (start it with: docker compose up --build)"
  api GET /boards | jq -e 'any(.[]; .slug == "default")' >/dev/null \
    || die "board 'default' not found; demo data needs it"
}

already_seeded() { api GET /channels | jq -e 'any(.[]; .name == "general")' >/dev/null; }

seed() {
  api POST /channels '{"name":"general"}' >/dev/null
  api PATCH /boards/default '{"channel":"general"}' >/dev/null

  local login signup docs root
  login=$(task "Login with 2FA" "Add TOTP as a second factor." "Ala" "in_progress")
  signup=$(task "Signup form validation" "Validate e-mail and password strength on the client." "Bartek" "todo")
  docs=$(task "Write API docs" "Document every REST endpoint in the README." "" "done")

  say "Ala" "Morning! I'm starting on $login today." >/dev/null
  root=$(say "Bartek" "For $login: TOTP only, or SMS as well?")
  say "Ala" "TOTP first, SMS can come later." "$root" >/dev/null
  say "Celina" "Agreed, SMS costs money and is less secure." "$root" >/dev/null
  say "Celina" "$docs is done, the README now lists every endpoint." >/dev/null
  say "Bartek" "I'll pick up $signup after lunch." >/dev/null
  say "Ala" "Should we demo this on Friday?" >/dev/null
  say "Celina" "Yes, let's do a huddle on Friday at 10." >/dev/null
  api POST "/tasks/$login/pins" "$(jq -nc --arg m "$root" '{message_id:$m}')" >/dev/null

  # A board only the /design group (Celina) and admins (Ala) may open; Bartek does not see it.
  api POST /admin/boards '{"slug":"design","name":"Design","columns":[{"key":"todo","name":"To Do"},{"key":"done","name":"Done"}],"access":"restricted","rules":[{"kind":"group","value":"/design"}]}' >/dev/null
  api POST /tasks '{"board":"design","title":"New logo","assignee":"Celina"}' >/dev/null
}

check_preconditions
if already_seeded; then
  echo "demo data already present (channel #general exists), nothing to do"
  exit 0
fi
seed
echo "demo data created: $B/#/channels/general"
