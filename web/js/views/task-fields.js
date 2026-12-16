// Priority and labels (.github/task/task-fields.md): rows of the task view's Details card,
// the priority badge and label chips on board cards, and the options of the ticket form.
import { h, icon } from '../dom.js';
import { updateTask } from '../actions.js';
import { toast } from '../toast.js';
import { registerDetailsRow, row } from './task-details-card.js';

export const PRIORITIES = [
  { value: 'low', label: 'Low', icon: 'keyboard_double_arrow_down' },
  { value: 'medium', label: 'Medium', icon: 'drag_handle' },
  { value: 'high', label: 'High', icon: 'keyboard_arrow_up' },
  { value: 'urgent', label: 'Urgent', icon: 'priority_high' },
];
const CARD_LABELS = 3;

export function registerTaskFieldRows() {
  registerDetailsRow((task) => row('Priority', prioritySelect(task)));
  registerDetailsRow((task) => row('Labels', labelEditor(task)));
}

function prioritySelect(task) {
  return h('select', {
    class: 'input', 'aria-label': 'Priority',
    onchange: (e) => save(task.key, { priority: e.target.value }),
  }, PRIORITIES.map((p) => h('option', { value: p.value, selected: p.value === task.priority }, p.label)));
}

/** Chips with a remove button and an input; Enter adds. The server normalizes and dedupes. */
function labelEditor(task) {
  const labels = task.labels ?? [];
  const input = h('input', {
    class: 'input label-input', type: 'text', placeholder: 'Add label', 'aria-label': 'Add label', maxLength: 30,
    onkeydown: (e) => {
      if (e.key !== 'Enter') return;
      e.preventDefault();
      const value = input.value.trim();
      if (value) save(task.key, { labels: [...labels, value] });
    },
  });
  return h('div', { class: 'label-editor' },
    labels.map((l) => h('span', { class: 'label-chip' }, l,
      h('button', {
        class: 'label-remove', type: 'button', 'aria-label': `Remove label ${l}`,
        onclick: () => save(task.key, { labels: labels.filter((x) => x !== l) }),
      }, '×'))),
    input);
}

/** Card badge; Medium is the default and shows nothing. */
export function priorityBadge(task) {
  const p = PRIORITIES.find((x) => x.value === task.priority);
  if (!p || p.value === 'medium') return null;
  return h('span', { class: `priority-badge priority-${p.value}`, title: `${p.label} priority` },
    icon(p.icon), h('span', { class: 'label-sm' }, p.label));
}

/** Up to three chips, then "+N". */
export function cardLabels(task) {
  const labels = task.labels ?? [];
  if (!labels.length) return null;
  const extra = labels.length - CARD_LABELS;
  return h('div', { class: 'card-labels', 'aria-label': 'Labels' },
    labels.slice(0, CARD_LABELS).map((l) => h('span', { class: 'label-chip' }, l)),
    extra > 0 && h('span', { class: 'label-chip label-more' }, `+${extra}`));
}

function save(key, patch) {
  updateTask(key, patch).catch((err) => toast(err.message, { error: true }));
}
