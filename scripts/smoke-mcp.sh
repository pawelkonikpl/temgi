#!/bin/bash
# Smoke check of the MCP tools over streamable HTTP. Run after smoke-rest.sh.
# Signed in as a demo user through Keycloak (scripts/dev-token.sh); TEMGI_TOKEN overrides.
T=${TEMGI_TOKEN:-$("$(dirname "$0")/dev-token.sh" ala)} || exit 1
U=http://localhost:3000/mcp
H=(-H 'content-type: application/json' -H 'accept: application/json, text/event-stream')
curl -s -H "authorization: Bearer $T" -D /tmp/h "${H[@]}" $U -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}' >/dev/null
SID=$(grep -i mcp-session-id /tmp/h | awk '{print $2}' | tr -d '\r')
S=(-H "mcp-session-id: $SID" -H 'mcp-protocol-version: 2025-06-18')
curl -s -H "authorization: Bearer $T" "${H[@]}" "${S[@]}" $U -d '{"jsonrpc":"2.0","method":"notifications/initialized"}' >/dev/null
call(){ curl -s -H "authorization: Bearer $T" "${H[@]}" "${S[@]}" $U -d "$1" | sed -n 's/^data: //p' | grep -v '^$'; }
echo "#16/B17"; call '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | jq -c '[.result.tools[] | {name, req: .inputSchema.required}]'
ID=$(call '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"post_message","arguments":{"channel":"backend","body":"Session timeout should be 30 min"}}}' | jq -r '.result.content[0].text' | awk '{print $3}')
echo "posted $ID"
call "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"pin_thread\",\"arguments\":{\"task_key\":\"TEM-1\",\"message_id\":\"$ID\"}}}" | jq -r '.result.content[0].text'
echo "#17"; call '{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"get_task_context","arguments":{"task_key":"TEM-1"}}}' | jq -r '.result.content[0].text'
echo "#18"; call '{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"get_task_context","arguments":{"task_key":"TEM-999"}}}' | jq -c '.result | {isError, text: .content[0].text}'
echo "B17 list_boards"; call '{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"list_boards","arguments":{}}}' | jq -r '.result.content[0].text' | head -8
echo "B18"; call '{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"list_tasks","arguments":{"status":"todo"}}}' | jq -c '.result | {isError, text: .content[0].text}'
call '{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"list_tasks","arguments":{"board":"sprint-31","status":"todo"}}}' | jq -r '.result.content[0].text' | head -3
