// Huddle signaling socket (`/channels/<name>/call/ws`). The only module that speaks the wire protocol.

/**
 * Opens the socket and joins the room.
 * Resolves with { welcome, send, close } once the server answers `welcome`;
 * rejects with an Error carrying `code` ('room_full', 'not_found', 'validation', ...) otherwise.
 * After joining, every other server message goes to `onMessage(msg)`, and `onClose()` runs once
 * when the socket closes for any reason other than `close()`.
 */
export function joinRoom(channel, { onMessage, onClose }) {
  const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
  const ws = new WebSocket(`${scheme}://${location.host}/channels/${encodeURIComponent(channel)}/call/ws`);
  let joined = false;
  let closedByUs = false;
  const send = (msg) => { if (ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(msg)); };
  const close = () => { closedByUs = true; ws.close(); };

  return new Promise((resolve, reject) => {
    ws.onopen = () => send({ type: 'join' }); // the server knows who we are from the session
    ws.onmessage = (e) => {
      const msg = JSON.parse(e.data);
      if (joined) return onMessage(msg);
      if (msg.type === 'welcome') {
        joined = true;
        resolve({ welcome: msg, send, close });
      } else if (msg.type === 'error') {
        reject(Object.assign(new Error(msg.message), { code: msg.code }));
      }
    };
    ws.onclose = () => {
      if (!joined) reject(Object.assign(new Error('Could not connect to the huddle'), { code: 'network' }));
      else if (!closedByUs) onClose();
    };
  });
}
