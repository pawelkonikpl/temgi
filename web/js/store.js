// Minimal observable store. Views subscribe to the keys they render.
import { loadMyStatus } from './presence/my-status.js';

const state = {
  me: null,          // the signed-in user { id, name, username } (GET /auth/me)
  user: '',          // their display name (me.name): authors, assignees and huddles show it
  boards: [],
  channels: [],
  view: 'board',      // 'board' | 'channel' | 'call' | 'task': what the center pane shows
  board: null,        // slug of the active board
  sprints: [],        // sprints of every board, grouped by board (see GET /sprints)
  sprint: null,       // id of the open sprint; null shows the whole board
  sprintMissing: false,
  tasks: [],          // tasks of the active board (only the open sprint's when one is open)
  linkedMessages: [], // messages of the active board's linked channel (for "Discussed in")
  filter: 'all',      // 'all' | 'mine' | 'unassigned' | 'discussed'
  query: '',          // search text applied to the board's cards
  channel: null,      // name of the open channel; missing names stay here with channelMissing
  channelMissing: false,
  messages: [],       // messages of the open channel
  channelTasks: [],   // tasks of the board linked to the open channel (for previews and the banner)
  taskKey: null,      // key of the task in the task view (e.g. "TEM-3")
  taskContext: null,  // { task, threads, criteria, comments } of that task, null while loading or missing
  taskMissing: false,
  call: null,         // huddle of the open channel: { status, channel, ... } (see call/session.js)
  activeCalls: [],    // [{ channel, participants }] of every active huddle
  presence: [],       // [{ name, status, text, since }] of everyone online (see GET /presence)
  myStatus: loadMyStatus(), // { status: 'online'|'focus'|'away', text } chosen in the status menu
};

const listeners = [];

export function get() {
  return state;
}

/** Shallow-merges `patch` and notifies subscribers whose keys changed. */
export function set(patch) {
  const changed = Object.keys(patch).filter((k) => state[k] !== patch[k]);
  Object.assign(state, patch);
  if (changed.length === 0) return;
  for (const { keys, fn } of listeners) {
    if (keys.some((k) => changed.includes(k))) fn(state);
  }
}

/** Calls `fn(state)` now and whenever one of `keys` changes. */
export function subscribe(keys, fn) {
  listeners.push({ keys, fn });
  fn(state);
}

/** The open sprint, or null on the whole-board view. */
export function activeSprint() {
  return state.sprints.find((s) => s.id === state.sprint) ?? null;
}

export function activeBoard() {
  return state.boards.find((b) => b.slug === state.board) ?? null;
}

/** The board whose linked channel is the open channel, if any. */
export function channelBoard() {
  return state.boards.find((b) => b.channel && b.channel === state.channel) ?? null;
}
