// Ticket card in the mockup's "card-elevated" style. Draggable; click or Enter opens the task.
import { h, icon, initials, shortName } from '../dom.js';
import { cardLabels, priorityBadge } from './task-fields.js';

/** linkedChannel: channel name when the task is mentioned there, else null. */
export function card(task, { onOpen, linkedChannel }) {
  const el = h('article', {
    class: 'card', draggable: true, tabindex: 0, 'data-key': task.key, 'aria-label': `${task.key} ${task.title}`,
    onclick: () => onOpen(task.key),
    onkeydown: (e) => { if (e.key === 'Enter') onOpen(task.key); },
    ondragstart: (e) => {
      e.dataTransfer.setData('text/plain', task.key);
      e.dataTransfer.effectAllowed = 'move';
      el.classList.add('dragging');
    },
    ondragend: () => el.classList.remove('dragging'),
  },
  h('header', { class: 'card-top' }, h('span', { class: 'mono-sm text-secondary' }, task.key), priorityBadge(task)),
  h('div', {},
    h('h3', { class: 'headline-sm' }, task.title),
    firstLine(task.description) && h('p', { class: 'body-sm card-desc' }, firstLine(task.description))),
  cardLabels(task),
  linkedChannel && h('div', { class: 'card-linked' }, icon('forum'), h('span', { class: 'label-sm' }, `Discussed in #${linkedChannel}`)),
  h('footer', { class: 'card-foot' },
    h('span', { class: 'label-md text-muted tabular' }, `Updated ${formatDate(task.updated_at)}`),
    task.assignee
      ? h('div', { class: 'card-person' },
        h('span', { class: 'avatar', title: task.assignee }, initials(task.assignee)),
        h('span', { class: 'label-sm' }, shortName(task.assignee)))
      : h('span', { class: 'label-sm text-muted' }, 'Unassigned')));
  return el;
}

function firstLine(text) {
  return (text || '').trim().split('\n')[0];
}

function formatDate(iso) {
  return new Date(iso).toLocaleDateString([], { month: 'short', day: 'numeric' });
}
