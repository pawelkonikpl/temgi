// "Details" card of the task view: status from the board's configured columns, assignee,
// board and channel. Fields the backend does not have (priority, points, labels) are not shown.
import { h, initials } from '../dom.js';
import { updateTask } from '../actions.js';
import { toast } from '../toast.js';

/** Extra rows other features add to the card: fn(task, board) -> Node | null, shown after "Board". */
const extraRows = [];

export function registerDetailsRow(fn) {
  extraRows.push(fn);
}

export function detailsCard(task, board) {
  return h('aside', { class: 'panel details-card' },
    h('h2', { class: 'headline-sm' }, 'Details'),
    h('label', { class: 'details-field' },
      h('span', { class: 'label-md text-muted' }, 'Status'),
      statusSelect(task, board)),
    row('Assignee', assignee(task)),
    row('Board', h('a', { class: 'label-lg board-link', href: `#/boards/${task.board}` }, board?.name ?? task.board)),
    extraRows.map((fn) => fn(task, board)),
    board?.channel && row('Channel', h('a', { class: 'mono-sm text-secondary', href: `#/channels/${board.channel}` }, `#${board.channel}`)));
}

/** A labelled row in the card's style; exported for rows added through registerDetailsRow. */
export function row(label, value) {
  return h('div', { class: 'details-row' }, h('span', { class: 'label-md text-muted' }, label), value);
}

/** Options come from the board's columns, in board order. */
function statusSelect(task, board) {
  const columns = board?.columns ?? [{ key: task.status, name: task.status_name }];
  return h('select', {
    class: 'input', 'aria-label': 'Status',
    onchange: (e) => save(task.key, { status: e.target.value }),
  }, columns.map((c) => h('option', { value: c.key, selected: c.key === task.status }, c.name)));
}

/** Click the name to edit it in place; an empty name unassigns. */
function assignee(task) {
  const view = h('button', { class: 'assignee-btn', type: 'button', title: 'Change assignee' },
    task.assignee
      ? [h('span', { class: 'avatar sz-24' }, initials(task.assignee)), h('span', { class: 'label-lg' }, task.assignee)]
      : h('span', { class: 'label-lg text-muted' }, 'Unassigned'));
  const wrap = h('div', { class: 'assignee' }, view);
  view.addEventListener('click', () => {
    const input = h('input', { class: 'input', type: 'text', value: task.assignee ?? '', 'aria-label': 'Assignee', placeholder: 'Name' });
    let saved = false;
    const commit = () => {
      if (saved) return;
      saved = true;
      save(task.key, { assignee: input.value.trim() });
    };
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') { e.preventDefault(); commit(); }
      if (e.key === 'Escape') { saved = true; wrap.replaceChildren(view); }
    });
    input.addEventListener('blur', commit);
    wrap.replaceChildren(input);
    input.focus();
  });
  return wrap;
}

function save(key, patch) {
  updateTask(key, patch).catch((err) => toast(err.message, { error: true }));
}
