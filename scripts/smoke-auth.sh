#!/bin/bash
# Smoke check of the login criteria (.github/task/keycloak-login.md, A5-A17). Needs Temgi on :3000
# and the dev Keycloak on :8080 (docker compose up). Signs in through the real login form with curl.
B=${TEMGI_URL:-http://localhost:3000}
J=$(mktemp -d); trap 'rm -rf "$J"' EXIT
export no_proxy='*'
code(){ curl -s -o "$J/r" -w '%{http_code}' "$@"; }
chk(){ echo "#$1 $2 -> got $3 $(head -c 140 "$J/r" 2>/dev/null)"; }

# login JAR USER [RETURN_TO]: the browser flow; prints where Temgi finally redirects.
login(){
  local jar=$1 kc form action cb
  kc=$(curl -s -c "$jar" -b "$jar" -o /dev/null -w '%{redirect_url}' "$B/auth/login?return_to=${3:-/}")
  form=$(curl -s -c "$jar" -b "$jar" "$kc")
  action=$(grep -o 'id="kc-form-login"[^>]*action="[^"]*"' <<<"$form" | sed 's/.*action="//; s/"$//; s/&amp;/\&/g')
  [[ -n $action ]] || action=$(grep -o 'action="[^"]*login-actions/authenticate[^"]*"' <<<"$form" | head -1 | sed 's/action="//; s/"$//; s/&amp;/\&/g')
  cb=$(curl -s -c "$jar" -b "$jar" -o /dev/null -w '%{redirect_url}' --data-urlencode "username=$2" --data-urlencode "password=$2" "$action")
  curl -s -c "$jar" -b "$jar" -o /dev/null -w '%{redirect_url}' "$cb"
}

A="$J/ala"; T=$("$(dirname "$0")/dev-token.sh" bartek) || exit 1
echo "#A3 login as ala -> $(login "$A" ala '/%23/channels/general')"
chk A3b "200 name=Ala Nowak" "$(code -b "$A" $B/auth/me)"
code -b "$A" -X POST -H 'x-csrf: 1' -H 'content-type: application/json' -d '{"name":"general"}' $B/channels >/dev/null
chk A5 "201 author Ala Nowak, not Bartek" "$(code -b "$A" -X POST -H 'x-csrf: 1' -H 'content-type: application/json' -d '{"author":"Bartek","body":"x"}' $B/channels/general/messages)"
chk A6 403 "$(code -b "$A" -X POST -H 'content-type: application/json' -d '{"body":"no csrf"}' $B/channels/general/messages)"
chk A7 403 "$(code -b "$A" -X POST -H 'x-csrf: 1' -H 'origin: http://evil.example' -H 'content-type: application/json' -d '{"body":"x"}' $B/channels/general/messages)"
chk A7b 403 "$(code -b "$A" -X POST -H 'x-csrf: 1' -H 'sec-fetch-site: cross-site' -H 'content-type: application/json' -d '{"body":"x"}' $B/channels/general/messages)"
chk A8 "401 + WWW-Authenticate" "$(code -D "$J/h" $B/boards)"; grep -i www-authenticate "$J/h" | tr -d '\r'
chk A9 200 "$(code -H "authorization: Bearer $T" $B/boards)"
chk A9b "201 author Bartek Wiśniewski" "$(code -H "authorization: Bearer $T" -X POST -H 'content-type: application/json' -d '{"author":"Ala","body":"via token"}' $B/channels/general/messages)"
IFS=. read -r h p s <<<"$T"
none=$(printf '{"alg":"none","typ":"JWT"}' | base64 -w0 | tr '+/' '-_' | tr -d '=')
hs=$(printf '{"alg":"HS256","typ":"JWT","kid":"x"}' | base64 -w0 | tr '+/' '-_' | tr -d '=')
chk A10a 401 "$(code -H 'authorization: Bearer garbage' $B/boards)"
chk A10b 401 "$(code -H "authorization: Bearer $h.$p.${s:0:20}AAAA${s:24}" $B/boards)"
chk A10c 401 "$(code -H "authorization: Bearer $none.$p." $B/boards)"
chk A10d 401 "$(code -H "authorization: Bearer $hs.$p.$s" $B/boards)"
chk A11a "303 /?login_error=..." "$(code -D "$J/h" "$B/auth/callback?code=x&state=wrong")"; grep -i '^location' "$J/h" | tr -d '\r'
echo "#A12 return_to=//evil.example -> $(login "$J/evil" celina '//evil.example')"
echo "#A12b return_to=https://evil.example -> $(login "$J/evil2" celina 'https://evil.example')"
WS=(-H 'connection: Upgrade' -H 'upgrade: websocket' -H 'sec-websocket-version: 13' -H 'sec-websocket-key: dGhlIHNhbXBsZSBub25jZQ==' --max-time 2)
chk A14a 401 "$(code "${WS[@]}" $B/presence/ws)"
chk A14b 403 "$(code -b "$A" "${WS[@]}" -H 'origin: http://evil.example' $B/presence/ws)"
chk A14c 403 "$(code -b "$A" "${WS[@]}" $B/channels/general/call/ws)"
chk A14d 101 "$(code -b "$A" "${WS[@]}" -H "origin: $B" $B/presence/ws)"
chk A16 "401 + resource_metadata" "$(code -D "$J/h" -X POST -H 'content-type: application/json' -d '{}' $B/mcp)"; grep -i www-authenticate "$J/h" | tr -d '\r'
chk A16b "200 metadata" "$(code $B/.well-known/oauth-protected-resource)"
chk A17a 403 "$(code -b "$A" -X POST $B/auth/logout)"
SID=$(awk '$6 ~ /temgi-session$/ {print $6"="$7}' "$A")
chk A17b "200 Keycloak logout_url" "$(code -b "$A" -X POST -H 'x-csrf: 1' $B/auth/logout)"
chk A17c "401 old session" "$(code -H "cookie: $SID" $B/auth/me)"
