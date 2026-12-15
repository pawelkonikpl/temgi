// Presence use cases: stay connected under the top-bar name, publish my status,
// switch to Away when idle and to In huddle while in a call; keep `presence` in the store fresh.
import { get, set, subscribe } from '../store.js';
import { watchIdle } from './idle.js';
import { saveMyStatus } from './my-status.js';
import { openPresence } from './socket.js';

const IDLE_MS = 10 * 60_000;
const RETRY_MIN_MS = 2_000;
const RETRY_MAX_MS = 30_000;
const RANK = { online: 0, huddle: 0, focus: 1, away: 2 };

let socket = null;
let retryMs = RETRY_MIN_MS;
let retryTimer = null;
let autoAway = false;

export function initPresence() {
  subscribe(['user'], () => reconnect());
  subscribe(['call'], () => publish());
  watchIdle(IDLE_MS, {
    onIdle: () => { if (get().myStatus.status !== 'away') { autoAway = true; publish(); } },
    onActive: () => { if (autoAway) { autoAway = false; publish(); } },
  });
  window.addEventListener('pagehide', () => socket?.close());
}

/** Saves and publishes the status I chose; clears auto-away. */
export function setMyStatus(status, text) {
  const myStatus = { status, text: text.trim() };
  saveMyStatus(myStatus);
  autoAway = false;
  set({ myStatus });
  publish();
}

/** What this tab tells the server right now. */
function currentUpdate() {
  const { myStatus, call } = get();
  return {
    status: autoAway ? 'away' : myStatus.status,
    text: myStatus.text,
    in_huddle: call?.status === 'live',
  };
}

function publish() {
  socket?.send(currentUpdate());
}

function reconnect() {
  clearTimeout(retryTimer);
  socket?.close();
  socket = null;
  set({ presence: [] });
  const name = get().user.trim();
  if (!name) return;
  socket = openPresence({ name, ...currentUpdate() }, { onMessage, onClose: scheduleRetry });
}

function scheduleRetry() {
  socket = null;
  set({ presence: [] });
  retryTimer = setTimeout(reconnect, retryMs);
  retryMs = Math.min(retryMs * 2, RETRY_MAX_MS);
}

function onMessage(msg) {
  const users = get().presence;
  if (msg.type === 'snapshot') {
    retryMs = RETRY_MIN_MS;
    set({ presence: sorted(msg.users) });
  } else if (msg.type === 'presence') {
    set({ presence: sorted([...users.filter((u) => u.name !== msg.user.name), msg.user]) });
  } else if (msg.type === 'offline') {
    set({ presence: users.filter((u) => u.name !== msg.name) });
  } else if (msg.type === 'error') {
    console.warn('presence:', msg.code, msg.message);
  }
}

/** Same order as `GET /presence`: online and huddle, then focus, then away; by name inside. */
function sorted(users) {
  return [...users].sort((a, b) => RANK[a.status] - RANK[b.status] || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
}

/** The online user with this name, or undefined when they are offline. */
export function presenceOf(name) {
  return get().presence.find((u) => u.name === name);
}
