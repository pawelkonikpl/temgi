#!/bin/bash
# Prints an access token of a demo user from the dev Keycloak (client temgi-cli, 8 h).
# Usage: scripts/dev-token.sh [ala|bartek|celina]   (default: ala; password = user name)
# Dev only: the temgi-cli client allows the password grant, which a real realm must not.
set -euo pipefail
user=${1:-ala}
issuer=${OIDC_ISSUER:-http://localhost:8080/realms/temgi}
response=$(curl -sS --noproxy '*' -X POST "$issuer/protocol/openid-connect/token" \
  --data-urlencode grant_type=password --data-urlencode client_id=temgi-cli \
  --data-urlencode "username=$user" --data-urlencode "password=$user") \
  || { echo "dev-token: cannot reach Keycloak at $issuer" >&2; exit 1; }
token=$(jq -r '.access_token // empty' <<<"$response")
[[ -n $token ]] || { echo "dev-token: no token for $user: $response" >&2; exit 1; }
echo "$token"
