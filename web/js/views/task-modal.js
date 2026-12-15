// Task details in a modal dialog: opened from a card, a task key in chat or "Open ticket".
import { h, icon, initials, mount } from '../dom.js';
import { closeTask, updateTask } from '../actions.js';
import { api } from '../api.js';
import { get, subscribe } from '../store.js';
import { toast } from '../toast.js';

export function renderTaskModal() {
  const body = h('div', { class: 'task-modal' });
  const dialog = h('dialog', { class: 'dialog-wide', onclose: () => { if (get().task) closeTask(); } }, body);
  document.body.append(dialog);
  subscribe(['task', 'boards'], async (s) => {
    if (!s.task) {
      if (dialog.open) dialog.close();
      return;
    }
    const task = s.task;
    const board = s.boards.find((b) => b.slug === task.board) ?? await api.getBoard(task.board);
    mount(body, header(task, dialog), details(task, board));
    if (!dialog.open) dialog.showModal();
  });
}

function header(task, dialog) {
  return h('header', { class: 'task-modal-head' },
    h('div', {},
      h('span', { class: 'mono-sm text-secondary' }, task.key),
      h('h2', { class: 'headline-md' }, task.title)),
    h('button', { class: 'icon-btn', type: 'button', 'aria-label': 'Close task', onclick: () => dialog.close() },
      icon('close'), h('span', { class: 'fallback' }, '✕')));
}

function details(task, board) {
  return h('div', { class: 'task-detail body-md' },
    h('dl', {},
      h('dt', {}, 'Board'), h('dd', {}, h('a', { class: 'link-btn', href: `#/boards/${board.slug}` }, board.name)),
      h('dt', {}, 'Column'), h('dd', {}, statusSelect(task, board)),
      h('dt', {}, 'Assignee'), h('dd', {}, task.assignee
        ? h('span', { class: 'card-person' }, h('span', { class: 'avatar sz-24' }, initials(task.assignee)), task.assignee)
        : h('span', { class: 'text-muted' }, 'Unassigned')),
      h('dt', {}, 'Updated'), h('dd', { class: 'tabular' }, new Date(task.updated_at).toLocaleString())),
    task.description
      ? h('p', { class: 'description' }, task.description)
      : h('p', { class: 'text-muted' }, 'No description.'));
}

function statusSelect(task, board) {
  return h('select', {
    class: 'input', 'aria-label': 'Column',
    onchange: (e) => updateTask(task.key, { status: e.target.value })
      .catch((err) => toast(err.message, { error: true })),
  }, board.columns.map((c) => h('option', { value: c.key, selected: c.key === task.status }, c.name)));
}
