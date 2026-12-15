// Right dock: the selected channel's messages, with inline previews of tickets on the active board.
import { h, initials, mount, taskKeys } from '../dom.js';
import { openTask } from '../actions.js';
import { subscribe } from '../store.js';
import { toast } from '../toast.js';
import { composer } from './composer.js';

const TASK_KEY = /\b(TEM-\d+)\b/g;

export function renderChat(root) {
  subscribe(['channel', 'messages', 'task', 'user', 'tasks', 'boards'], (s) => {
    if (s.task) return;
    if (!s.channel) {
      mount(root, h('p', { class: 'dock-empty body-md' }, 'Pick a channel on the left, or link one to the board.'));
      return;
    }
    const roots = s.messages.filter((m) => !m.parent_id);
    const replies = countReplies(s.messages);
    const tasks = new Map(s.tasks.map((t) => [t.key, t]));
    const statusNames = columnNames(s.boards);
    const list = h('div', { class: 'messages' },
      roots.length ? roots.map((m) => message(m, replies.get(m.id) ?? 0, tasks, statusNames))
        : h('p', { class: 'body-md text-muted' }, 'No messages yet. Say hi.'));
    mount(root,
      h('div', { class: 'dock-head' },
        h('div', {},
          h('h2', { class: 'headline-md truncate' }, `#${s.channel}`),
          h('p', { class: 'body-sm text-muted tabular' }, `${s.messages.length} messages · ${roots.length} threads`))),
      list,
      composer(s));
    list.scrollTop = list.scrollHeight;
  });
}

function countReplies(messages) {
  const counts = new Map();
  for (const m of messages) {
    if (m.parent_id) counts.set(m.parent_id, (counts.get(m.parent_id) ?? 0) + 1);
  }
  return counts;
}

/** Map of "board/columnKey" to column name, so previews show the column's display name. */
function columnNames(boards) {
  return new Map(boards.flatMap((b) => b.columns.map((c) => [`${b.slug}/${c.key}`, c.name])));
}

function message(m, replyCount, tasks, statusNames) {
  const previews = taskKeys(m.body).map((k) => tasks.get(k)).filter(Boolean);
  return h('article', { class: 'message' },
    h('span', { class: 'avatar sz-32', title: m.author }, initials(m.author)),
    h('div', { class: 'message-body' },
      h('div', { class: 'message-meta' },
        h('span', { class: 'label-lg' }, m.author),
        h('time', { class: 'label-md text-muted tabular', datetime: m.created_at }, formatTime(m.created_at))),
      h('p', { class: 'body-md message-text' }, linkTaskKeys(m.body)),
      previews.map((t) => preview(t, statusNames.get(`${t.board}/${t.status}`) ?? t.status_name)),
      replyCount > 0 && h('span', { class: 'label-md text-muted' }, `${replyCount} ${replyCount === 1 ? 'reply' : 'replies'}`)));
}

/** Inline ticket card under a message (mockup "card-action"). */
function preview(task, statusName) {
  return h('article', { class: 'ticket-preview' },
    h('header', {},
      h('div', {},
        h('span', { class: 'mono-sm text-secondary' }, task.key),
        h('h3', { class: 'label-lg truncate' }, task.title)),
      h('span', { class: 'pill pill-outline' }, statusName)),
    h('footer', {},
      h('span', { class: 'label-md text-muted' }, task.assignee ? `Assigned to ${task.assignee}` : 'Unassigned'),
      h('button', { class: 'link-btn', type: 'button', onclick: () => open(task.key) }, 'Open ticket')));
}

/** Splits text into plain parts and clickable task keys. */
function linkTaskKeys(text) {
  return text.split(TASK_KEY).map((part, i) => (i % 2 === 1
    ? h('button', { class: 'task-ref mono-sm', type: 'button', onclick: () => open(part) }, part)
    : part));
}

function open(key) {
  openTask(key).catch((e) => toast(e.message, { error: true }));
}

function formatTime(iso) {
  const d = new Date(iso);
  const today = d.toDateString() === new Date().toDateString();
  return today
    ? d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })
    : d.toLocaleString([], { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
}
