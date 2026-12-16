// Huddle signaling socket (`/channels/<name>/call/ws`). The only module that speaks the wire protocol.
import type { MediaState } from './media';

export interface Participant extends MediaState {
  peer_id: string;
  name: string;
}

/** Opaque WebRTC payload relayed between peers. */
export type SignalData =
  | { description: RTCSessionDescription | null }
  | { candidate: RTCIceCandidate }
  | { screen: string | null };

export type ServerMessage =
  | { type: 'welcome'; peer_id: string; peers: Participant[] }
  | { type: 'peer_joined'; peer: Participant }
  | { type: 'peer_left'; peer_id: string }
  | { type: 'signal'; from: string; data: SignalData }
  | ({ type: 'state'; peer_id: string } & MediaState)
  | { type: 'transcription'; on: boolean; by: string | null; transcript_id: string | null }
  | { type: 'error'; code: string; message: string };

export type ClientMessage =
  | { type: 'join' }
  | { type: 'signal'; to: string; data: SignalData }
  | ({ type: 'state' } & MediaState);

export interface Room {
  welcome: Extract<ServerMessage, { type: 'welcome' }>;
  send: (msg: ClientMessage) => void;
  close: () => void;
}

/** An Error with the server's refusal code ('room_full', 'not_found', 'validation', 'network', ...). */
export class JoinError extends Error {
  readonly code: string;

  constructor(code: string, message: string) {
    super(message);
    this.code = code;
  }
}

interface RoomHandlers {
  onMessage: (msg: ServerMessage) => void;
  /** Runs once when the socket closes for any reason other than `close()`. */
  onClose: () => void;
}

/** Opens the socket and joins the room; resolves once the server answers `welcome`, rejects with JoinError. */
export function joinRoom(channel: string, { onMessage, onClose }: RoomHandlers): Promise<Room> {
  const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
  const ws = new WebSocket(`${scheme}://${location.host}/channels/${encodeURIComponent(channel)}/call/ws`);
  let joined = false;
  let closedByUs = false;
  const send = (msg: ClientMessage) => { if (ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(msg)); };
  const close = () => { closedByUs = true; ws.close(); };

  return new Promise((resolve, reject) => {
    ws.onopen = () => send({ type: 'join' }); // the server knows who we are from the session
    ws.onmessage = (e: MessageEvent<string>) => {
      const msg = JSON.parse(e.data) as ServerMessage;
      if (joined) {
        onMessage(msg);
      } else if (msg.type === 'welcome') {
        joined = true;
        resolve({ welcome: msg, send, close });
      } else if (msg.type === 'error') {
        reject(new JoinError(msg.code, msg.message));
      }
    };
    ws.onclose = () => {
      if (!joined) reject(new JoinError('network', 'Could not connect to the huddle'));
      else if (!closedByUs) onClose();
    };
  });
}
