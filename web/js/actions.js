// Use cases of the UI: each loads or changes data through the API and updates the store.
import { api } from './api.js';
import { activeBoard, get, set } from './store.js';

export async function loadNav() {
  const [boards, channels] = await Promise.all([api.listBoards(), api.listChannels()]);
  set({ boards, channels });
}

/** Shows a board; its linked channel (if any) opens in the dock. */
export async function selectBoard(slug) {
  const exists = get().boards.some((b) => b.slug === slug);
  set({ board: exists ? slug : null, tasks: [], task: null });
  const board = activeBoard();
  if (!board) return;
  if (board?.channel) await selectChannel(board.channel);
  await reloadTasks();
}

export async function reloadTasks() {
  const { board } = get();
  set({ tasks: board ? await api.listTasks(board) : [] });
}

export async function selectChannel(name) {
  set({ channel: name, messages: [], task: null });
  if (name) set({ messages: await api.listMessages(name) });
}

export async function createBoard(input) {
  const board = await api.createBoard(input);
  await loadNav();
  location.hash = `#/boards/${board.slug}`;
}

export async function createChannel(name) {
  const channel = await api.createChannel(name);
  await loadNav();
  await selectChannel(channel.name);
}

/** Replaces the active board's columns; rejects with the API error so the dialog can show it. */
export async function saveColumns(columns) {
  const updated = await api.replaceColumns(get().board, columns);
  set({ boards: get().boards.map((b) => (b.slug === updated.slug ? updated : b)) });
  await reloadTasks();
}

export async function linkChannel(channel) {
  const updated = await api.updateBoard(get().board, { channel });
  set({ boards: get().boards.map((b) => (b.slug === updated.slug ? updated : b)) });
  await selectChannel(updated.channel);
}

export async function createTask(input) {
  await api.createTask({ ...input, board: get().board });
  await reloadTasks();
}

/** Moves a task to another column; the board re-renders from the server's answer either way. */
export async function moveTask(key, status) {
  try {
    await api.updateTask(key, { status });
  } finally {
    await reloadTasks();
  }
}

export async function openTask(key) {
  set({ task: await api.getTask(key) });
}

export async function updateTask(key, patch) {
  const task = await api.updateTask(key, patch);
  set({ task });
  if (task.board === get().board) await reloadTasks();
}

export function closeTask() {
  set({ task: null });
}

export async function postMessage(body) {
  const { channel, user } = get();
  await api.postMessage(channel, { author: user, body });
  set({ messages: await api.listMessages(channel) });
}

export function setUser(name) {
  localStorage.setItem('temgi.user', name);
  set({ user: name });
}
