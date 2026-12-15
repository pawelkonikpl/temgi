// Presence socket (`/presence/ws`). The only module that speaks the presence wire protocol.

const PING_MS = 25_000;

/**
 * Opens the socket and says hello with `hello` ({ status, text, in_huddle }); the server knows
 * who is connecting from the session.
 * Every server message goes to `onMessage(msg)`; `onClose()` runs once when the socket
 * closes for any reason other than `close()`.
 * Returns { send(update), close() }; `send` drops updates while the socket is not open.
 */
export function openPresence(hello, { onMessage, onClose }) {
  const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
  const ws = new WebSocket(`${scheme}://${location.host}/presence/ws`);
  let closedByUs = false;
  let ping = null;
  const raw = (msg) => { if (ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(msg)); };

  ws.onopen = () => {
    raw({ type: 'hello', ...hello });
    ping = setInterval(() => raw({ type: 'ping' }), PING_MS);
  };
  ws.onmessage = (e) => onMessage(JSON.parse(e.data));
  ws.onclose = () => {
    clearInterval(ping);
    if (!closedByUs) onClose();
  };

  return {
    send: (update) => raw({ type: 'status', ...update }),
    close: () => { closedByUs = true; clearInterval(ping); ws.close(); },
  };
}
