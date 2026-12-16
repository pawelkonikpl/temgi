// Use cases of the UI: each loads or changes data through the API and updates the store.
import { api } from './api.js';
import { activeBoard, channelBoard, get, set } from './store.js';

export async function loadNav() {
  const [boards, channels, sprints] = await Promise.all([api.listBoards(), api.listChannels(), api.listAllSprints()]);
  set({ boards, channels, sprints });
}

/**
 * Opens a board in the center pane, with the messages of its linked channel for chat badges.
 * With `sprint` (an id) only that sprint's tasks are shown; an unknown id sets `sprintMissing`.
 */
export async function selectBoard(slug, sprint = null) {
  const exists = get().boards.some((b) => b.slug === slug);
  set({
    view: 'board', board: exists ? slug : null, sprint, sprintMissing: false,
    tasks: [], linkedMessages: [],
  });
  if (!exists) return;
  await reloadSprints();
  if (sprint && !get().sprints.some((s) => s.id === sprint && s.board === slug)) {
    set({ sprintMissing: true });
    return;
  }
  await Promise.all([reloadTasks(), reloadLinkedMessages()]);
}

export async function reloadTasks() {
  const { board, sprint } = get();
  set({ tasks: board ? await api.listTasks(board, sprint) : [] });
}

/** Sprints of every board: the left rail lists them all, whichever board is open. */
export async function reloadSprints() {
  set({ sprints: await api.listAllSprints() });
}

async function reloadLinkedMessages() {
  const channel = activeBoard()?.channel;
  set({ linkedMessages: channel ? await api.listMessages(channel) : [] });
}

/** Opens a channel in the center pane, with the tasks of the board linked to it. */
export async function selectChannel(name) {
  const exists = get().channels.some((c) => c.name === name);
  set({ view: 'channel', channel: name, channelMissing: !exists, messages: [], channelTasks: [] });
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
  const { board, sprint } = get();
  await api.createTask({ ...input, board, sprint: sprint ?? undefined });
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

/** Navigates to the task view; the router then calls `selectTask`. */
export function openTask(key) {
  location.hash = `#/tasks/${key}`;
}

/** Route handler for `#/tasks/<key>`. */
export async function selectTask(key) {
  set({ view: 'task', taskKey: key, taskContext: null, taskMissing: false });
  try {
    await reloadTaskContext();
  } catch (err) {
    if (err.status !== 404) throw err;
    set({ taskMissing: true });
  }
}

async function reloadTaskContext() {
  const key = get().taskKey;
  const context = await api.getTaskContext(key);
  if (get().taskKey === key) set({ taskContext: context });
}

/** Pins a finished huddle transcript to the open task. */
export async function pinTranscript(transcriptId) {
  await api.pinTranscript(get().taskKey, transcriptId);
  await reloadTaskContext();
}

/** Saves task fields from the task view (status, assignee). */
export async function updateTask(key, patch) {
  await api.updateTask(key, patch);
  await reloadTaskContext();
}

export async function addCriterion(text) {
  await api.addCriterion(get().taskKey, text);
  await reloadTaskContext();
}

export async function setCriterionDone(id, done) {
  await api.updateCriterion(get().taskKey, id, { done });
  await reloadTaskContext();
}

export async function deleteCriterion(id) {
  await api.deleteCriterion(get().taskKey, id);
  await reloadTaskContext();
}

export async function addComment(body) {
  await api.addComment(get().taskKey, { body });
  await reloadTaskContext();
}

export async function postMessage(body) {
  const { channel } = get();
  await api.postMessage(channel, { body });
  set({ messages: await api.listMessages(channel) });
}
