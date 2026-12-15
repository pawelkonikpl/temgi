// Right dock alternative: details of one task, with its column editable.
import { h, icon, mount } from '../dom.js';
import { closeTask, updateTask } from '../actions.js';
import { get, subscribe } from '../store.js';
import { toast } from '../toast.js';
import { api } from '../api.js';

export function renderTaskPanel(root) {
  subscribe(['task'], async (s) => {
    if (!s.task) return;
    const task = s.task;
    const board = get().boards.find((b) => b.slug === task.board) ?? await api.getBoard(task.board);
    mount(root,
      h('div', { class: 'dock-head' },
        h('div', {},
          h('span', { class: 'mono-sm text-secondary' }, task.key),
          h('h2', { class: 'headline-md' }, task.title)),
        h('button', { class: 'icon-btn', type: 'button', 'aria-label': 'Close task', onclick: closeTask },
          icon('close'), h('span', { class: 'fallback' }, '✕'))),
      h('div', { class: 'task-detail body-md' },
        h('dl', {},
          h('dt', {}, 'Board'), h('dd', {}, board.name),
          h('dt', {}, 'Column'), h('dd', {}, statusSelect(task, board)),
          h('dt', {}, 'Assignee'), h('dd', {}, task.assignee ?? 'Unassigned'),
          h('dt', {}, 'Updated'), h('dd', {}, new Date(task.updated_at).toLocaleString())),
        task.description
          ? h('p', { class: 'description' }, task.description)
          : h('p', { class: 'text-muted' }, 'No description.')));
  });
}

function statusSelect(task, board) {
  return h('select', {
    class: 'input', 'aria-label': 'Column',
    onchange: (e) => updateTask(task.key, { status: e.target.value })
      .catch((err) => toast(err.message, { error: true })),
  }, board.columns.map((c) => h('option', { value: c.key, selected: c.key === task.status }, c.name)));
}
