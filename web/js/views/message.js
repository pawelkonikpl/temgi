// One chat message, with clickable task keys and inline previews of known tasks (mockup "card-action").
import { h, icon, initials, taskKeys } from '../dom.js';
import { openTask } from '../actions.js';
import { toast } from '../toast.js';

const TASK_KEY = /\b(TEM-\d+)\b/g;

/** tasks: Map of key -> task for which a preview card is shown. */
export function message(m, replyCount, tasks) {
  const previews = taskKeys(m.body).map((k) => tasks.get(k)).filter(Boolean);
  return h('article', { class: 'message' },
    h('span', { class: 'avatar sz-32', title: m.author }, initials(m.author)),
    h('div', { class: 'message-body' },
      h('div', { class: 'message-meta' },
        h('span', { class: 'label-lg' }, m.author),
        h('time', { class: 'label-md text-muted tabular', datetime: m.created_at }, formatTime(m.created_at))),
      h('p', { class: 'body-md message-text' }, linkTaskKeys(m.body)),
      previews.map(preview),
      replyCount > 0 && h('div', { class: 'message-actions' },
        h('span', { class: 'chip chip-static' }, icon('forum'), `${replyCount} ${replyCount === 1 ? 'reply' : 'replies'} in thread`))));
}

function preview(task) {
  return h('article', { class: 'ticket-preview' },
    h('header', {},
      h('div', {},
        h('span', { class: 'mono-sm text-secondary' }, task.key),
        h('h3', { class: 'label-lg truncate' }, task.title)),
      h('span', { class: 'pill pill-outline' }, task.status_name)),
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
  return new Date(iso).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
}
