// Minimal observable store. Views subscribe to the keys they render.

const state = {
  user: localStorage.getItem('temgi.user') ?? '',
  boards: [],
  channels: [],
  board: null,        // slug of the active board
  tasks: [],          // tasks of the active board
  filter: 'all',      // 'all' | 'mine' | 'unassigned' | 'discussed'
  query: '',          // search text applied to the board's cards
  channel: null,      // name of the channel shown in the dock
  messages: [],
  task: null,         // task shown in the dock instead of the chat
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

export function activeBoard() {
  return state.boards.find((b) => b.slug === state.board) ?? null;
}
