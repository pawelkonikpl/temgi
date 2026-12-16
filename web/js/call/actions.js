// Use cases of the huddle UI: open, join, leave and control the call; keep the active-huddle list fresh.
import { api } from '../api.js';
import { get, set, subscribe } from '../store.js';
import { toast } from '../toast.js';
import { CallSession } from './session.js';

const ACTIVE_POLL_MS = 10_000;
const ERRORS = {
  room_full: 'Huddle is full (6/6).',
  not_found: 'This channel does not exist.',
  validation: 'The huddle refused your name. Sign in again and retry.',
  network: 'Could not reach the huddle server.',
};

let session = null;

export function callRoute(channel) {
  return `#/channels/${encodeURIComponent(channel)}/call`;
}

/** Starts polling active huddles and leaves the call whenever another view opens. */
export function initCalls() {
  refreshActiveCalls();
  setInterval(refreshActiveCalls, ACTIVE_POLL_MS);
  subscribe(['view'], (s) => { if (s.view !== 'call') stopSession(); });
  window.addEventListener('pagehide', stopSession);
}

export async function refreshActiveCalls() {
  try {
    const activeCalls = await api.activeCalls();
    // A fresh array would re-render every subscriber; only publish real changes.
    if (JSON.stringify(activeCalls) !== JSON.stringify(get().activeCalls)) set({ activeCalls });
  } catch {
    // Polling is best effort; the next tick retries.
  }
}

/** Route handler for `#/channels/<name>/call`: shows the call view and joins when a name is set. */
export async function openCall(channel) {
  if (session && session.channel !== channel) stopSession();
  set({ view: 'call', channel, task: null });
  if (session) return;
  if (!get().channels.some((c) => c.name === channel)) {
    set({ call: { status: 'error', channel, error: ERRORS.not_found } });
  } else if (!get().user.trim()) {
    set({ call: { status: 'needs-name', channel } });
  } else {
    await joinCall();
  }
}

export async function joinCall() {
  const { channel, user } = get();
  set({ call: { status: 'joining', channel } });
  try {
    const { ice_servers: iceServers, transcription } = await api.callConfig();
    const next = new CallSession({
      channel, iceServers, transcriptionConfig: transcription,
      onUpdate: (snapshot) => { if (session === next) set({ call: snapshot }); },
      onLost: () => {
        if (session !== next) return;
        session = null;
        set({ call: { status: 'error', channel, error: 'Connection to the huddle was lost.' } });
      },
    });
    session = next;
    await next.start(user);
    if (session !== next) next.stop(); // the user navigated away while joining
  } catch (err) {
    session = null;
    set({ call: { status: 'error', channel, error: ERRORS[err.code] ?? err.message } });
  }
  refreshActiveCalls();
}

export function leaveCall() {
  const { channel } = get();
  stopSession();
  location.hash = `#/channels/${encodeURIComponent(channel)}`;
}

function stopSession() {
  if (!session) return;
  session.stop();
  session = null;
  set({ call: null });
  refreshActiveCalls();
}

export function toggleMic() {
  session?.toggleMic();
}

export function toggleCam() {
  session?.toggleCam();
}

export async function toggleScreen() {
  try {
    await session?.toggleScreen();
  } catch (err) {
    if (err.name !== 'NotAllowedError') toast(`Screen sharing failed: ${err.message}`, { error: true });
  }
}

/** Asks the server to switch transcription; every participant hears about it over the socket. */
export async function toggleTranscription() {
  if (!session) return;
  const on = !session.transcription.on;
  try {
    await api.setTranscription(session.channel, on);
  } catch (err) {
    toast(`Transcription: ${err.message}`, { error: true });
  }
}

export async function inviteSquad() {
  const link = `${location.origin}${location.pathname}${callRoute(get().channel)}`;
  try {
    await navigator.clipboard.writeText(link);
    toast('Huddle link copied');
  } catch {
    toast(`Share this link: ${link}`);
  }
}

export async function createTicket(board, input) {
  const task = await api.createTask({ ...input, board });
  toast(`${task.key} created on ${board}`);
}
