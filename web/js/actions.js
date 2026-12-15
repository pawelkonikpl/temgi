// Use cases of the UI: each loads or changes data through the API and updates the store.
import { api } from './api.js';
import { activeBoard, channelBoard, get, set } from './store.js';

export async function loadNav() {
  const [boards, channels] = await Promise.all([api.listBoards(), api.listChannels()]);
  set({ boards, channels });
}

/** Opens a board in the center pane, with the messages of its linked channel for chat badges. */
export async function selectBoard(slug) {
  const exists = get().boards.some((b) => b.slug === slug);
  set({ view: 'board', board: exists ? slug : null, tasks: [], linkedMessages: [], task: null });
  if (!exists) return;
  await Promise.all([reloadTasks(), reloadLinkedMessages()]);
}

export async function reloadTasks() {
  const { board } = get();
  set({ tasks: board ? await api.listTasks(board) : [] });
}

async function reloadLinkedMessages() {
  const channel = activeBoard()?.channel;
  set({ linkedMessages: channel ? await api.listMessages(channel) : [] });
}

/** Opens a channel in the center pane, with the tasks of the board linked to it. */
export async function selectChannel(name) {
  const exists = get().channels.some((c) => c.name === name);
  set({ view: 'channel', channel: name, channelMissing: !exists, messages: [], channelTasks: [], task: null });
  if (!exists) return;
  const board = channelBoard();
  const [messages, channelTasks] = await Promise.all([
    api.listMessages(name),
    board ? api.listTasks(board.slug) : [],
  ]);
  set({ messages, channelTasks });
}

export async function createBoard(input) {
  const board = await api.createBoard(input);
  await loadNav();
  location.hash = `#/boards/${board.slug}`;
}

export async function createChannel(name) {
  const channel = await api.createChannel(name);
  await loadNav();
  location.hash = `#/channels/${channel.name}`;
}

function replaceBoard(updated) {
  set({ boards: get().boards.map((b) => (b.slug === updated.slug ? updated : b)) });
}

/** Replaces the active board's columns; rejects with the API error so the dialog can show it. */
export async function saveColumns(columns) {
  replaceBoard(await api.replaceColumns(get().board, columns));
  await reloadTasks();
}

export async function linkChannel(channel) {
  replaceBoard(await api.updateBoard(get().board, { channel }));
  await reloadLinkedMessages();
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

/** Saves a task from the modal and refreshes whichever view shows it. */
export async function updateTask(key, patch) {
  const task = await api.updateTask(key, patch);
  set({ task });
  const s = get();
  if (s.view === 'board' && task.board === s.board) await reloadTasks();
  if (s.view === 'channel' && task.board === channelBoard()?.slug) {
    set({ channelTasks: await api.listTasks(task.board) });
  }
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
