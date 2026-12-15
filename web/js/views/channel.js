// Center pane (channel view), after the "Team Chat" mockup screen: header, linked-board banner,
// day-separated message stream with ticket previews, and the composer.
import { h, mount, taskKeys } from '../dom.js';
import { channelBoard, subscribe } from '../store.js';
import { composer } from './composer.js';
import { message } from './message.js';

/** Extra header buttons, e.g. a huddle button: fn(state, channelName) -> Node | null. */
const headerActions = [];

export function registerChannelAction(fn) {
  headerActions.push(fn);
}

export function renderChannel(root) {
  subscribe(['view', 'channel', 'channelMissing', 'messages', 'channelTasks', 'user', 'boards', 'activeCalls'], (s) => {
    if (s.view !== 'channel') return;
    if (s.channelMissing) {
      mount(root, h('div', { class: 'empty-state' }, h('p', { class: 'body-md text-muted' }, `Channel #${s.channel} not found.`)));
      return;
    }
    const board = channelBoard();
    const tasks = new Map(s.channelTasks.map((t) => [t.key, t]));
    const roots = s.messages.filter((m) => !m.parent_id);
    const stream = h('div', { class: 'chat-stream' }, streamItems(roots, countReplies(s.messages), tasks));
    mount(root,
      h('div', { class: 'chat' },
        header(s, board, roots.length),
        banner(board, roots, tasks),
        stream,
        composer(s)));
    stream.scrollTop = stream.scrollHeight;
  });
}

function header(s, board, threads) {
  return h('div', { class: 'chat-head' },
    h('div', { class: 'chat-head-title' },
      h('span', { class: 'avatar sz-32 hash-avatar', 'aria-hidden': 'true' }, '#'),
      h('div', {},
        h('div', { class: 'board-title' },
          h('h1', { class: 'headline-md' }, `#${s.channel}`),
          h('span', { class: 'pill pill-soft' }, 'Channel')),
        h('p', { class: 'body-sm text-muted tabular' }, `${s.messages.length} messages · ${threads} threads`))),
    h('div', { class: 'chat-head-actions' },
      board && h('a', { class: 'btn btn-secondary', href: `#/boards/${board.slug}` }, 'Open board'),
      headerActions.map((fn) => fn(s, s.channel))));
}

/** "Active on <board>: TEM-1 · TEM-2" for tasks of the linked board mentioned in this channel. */
function banner(board, roots, tasks) {
  const keys = [...new Set(roots.flatMap((m) => taskKeys(m.body)))].filter((k) => tasks.has(k));
  if (!board || keys.length === 0) return null;
  return h('div', { class: 'chat-banner' },
    h('div', { class: 'chat-banner-keys' },
      h('span', { class: 'msym text-secondary', 'aria-hidden': 'true' }, 'link'),
      h('span', { class: 'label-md' }, `Active on ${board.name}:`),
      keys.flatMap((k, i) => [i > 0 && h('span', { class: 'label-md text-muted' }, '·'), h('span', { class: 'mono-sm text-secondary' }, k)])),
    h('span', { class: 'label-sm text-muted' }, `Synced with ${board.name}`));
}

function streamItems(roots, replies, tasks) {
  if (roots.length === 0) return h('p', { class: 'body-md text-muted' }, 'No messages yet. Say hi.');
  let lastDay = null;
  return roots.flatMap((m) => {
    const day = new Date(m.created_at).toDateString();
    const divider = day !== lastDay ? dayDivider(m.created_at) : null;
    lastDay = day;
    return [divider, message(m, replies.get(m.id) ?? 0, tasks)];
  });
}

function dayDivider(iso) {
  const d = new Date(iso);
  const date = d.toLocaleDateString([], { month: 'short', day: 'numeric' });
  const label = d.toDateString() === new Date().toDateString() ? `Today · ${date}` : d.toLocaleDateString([], { weekday: 'long' }) + ` · ${date}`;
  return h('div', { class: 'day-divider' }, h('span', { class: 'label-sm text-muted' }, label));
}

function countReplies(messages) {
  const counts = new Map();
  for (const m of messages) {
    if (m.parent_id) counts.set(m.parent_id, (counts.get(m.parent_id) ?? 0) + 1);
  }
  return counts;
}
