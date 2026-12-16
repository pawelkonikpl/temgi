// One chat message, with clickable task keys and inline previews of known tasks (mockup "card-action").
import { h, icon, taskKeys } from '../dom.js';
import { openTask } from '../actions.js';
import { presenceAvatar } from './presence-dot.js';
import { openTranscriptDialog } from './transcript-dialog.js';

// Task keys and the "Transcript <id>" line of huddle notes.
const LINKS = /\b(TEM-\d+|Transcript [0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\b/g;
const TRANSCRIPT_PREFIX = 'Transcript ';

/** tasks: Map of key -> task for which a preview card is shown. */
export function message(m, replyCount, tasks) {
  const previews = taskKeys(m.body).map((k) => tasks.get(k)).filter(Boolean);
  return h('article', { class: 'message' },
    presenceAvatar(m.author),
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

/** Splits text into plain parts, clickable task keys and transcript links. */
export function linkTaskKeys(text) {
  return text.split(LINKS).map((part, i) => {
    if (i % 2 === 0) return part;
    if (part.startsWith(TRANSCRIPT_PREFIX)) {
      const id = part.slice(TRANSCRIPT_PREFIX.length);
      return h('button', { class: 'task-ref', type: 'button', onclick: () => openTranscriptDialog(id) }, icon('subtitles'), 'Open transcript');
    }
    return h('button', { class: 'task-ref mono-sm', type: 'button', onclick: () => open(part) }, part);
  });
}

function open(key) {
  openTask(key);
}

function formatTime(iso) {
  return new Date(iso).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
}
