// Presence socket (`/presence/ws`). The only module that speaks the presence wire protocol.
import type { PresenceUser } from '../../api/types';

const PING_MS = 25_000;

/** What this tab tells the server about the user. */
export interface PresenceUpdate {
  status: 'online' | 'focus' | 'away';
  text: string;
  in_huddle: boolean;
}

export type PresenceMessage =
  | { type: 'snapshot'; users: PresenceUser[] }
  | { type: 'presence'; user: PresenceUser }
  | { type: 'offline'; id: string; name: string }
  | { type: 'pong' }
  | { type: 'error'; code: string; message: string };

export interface PresenceConnection {
  /** Dropped while the socket is not open. */
  send: (update: PresenceUpdate) => void;
  close: () => void;
}

export interface PresenceHandlers {
  onMessage: (msg: PresenceMessage) => void;
  /** Runs once when the socket closes for any reason other than `close()`. */
  onClose: () => void;
}

/** Opens the socket and says hello; the server knows who is connecting from the session. */
export function openPresence(hello: PresenceUpdate, { onMessage, onClose }: PresenceHandlers): PresenceConnection {
  const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
  const ws = new WebSocket(`${scheme}://${location.host}/presence/ws`);
  let closedByUs = false;
  let ping: ReturnType<typeof setInterval> | undefined;
  const raw = (msg: object) => { if (ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(msg)); };

  ws.onopen = () => {
    raw({ type: 'hello', ...hello });
    ping = setInterval(() => raw({ type: 'ping' }), PING_MS);
  };
  ws.onmessage = (e: MessageEvent<string>) => onMessage(JSON.parse(e.data) as PresenceMessage);
  ws.onclose = () => {
    clearInterval(ping);
    if (!closedByUs) onClose();
  };

  return {
    send: (update) => raw({ type: 'status', ...update }),
    close: () => { closedByUs = true; clearInterval(ping); ws.close(); },
  };
}
