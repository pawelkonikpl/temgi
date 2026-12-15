// "Sprint" row of the task view's Details card: none or one of the board's open sprints.
import { h } from '../dom.js';
import { api } from '../api.js';
import { assignSprint } from '../sprint-actions.js';
import { get } from '../store.js';
import { toast } from '../toast.js';
import { registerDetailsRow, row } from './task-details-card.js';
import { sprintLabel } from './sprint-format.js';

export function registerSprintRow() {
  registerDetailsRow((task) => row('Sprint', sprintSelect(task)));
}

/** Options load asynchronously; closed sprints are offered only when the task is already in one. */
function sprintSelect(task) {
  const select = h('select', {
    class: 'input', 'aria-label': 'Sprint', disabled: true,
    onchange: (e) => assignSprint(task.key, e.target.value).catch((err) => toast(err.message, { error: true })),
  }, option('', '— none —', !task.sprint));
  api.listSprints(task.board).then((sprints) => {
    const choices = sprints.filter((s) => s.state !== 'closed' || s.id === task.sprint);
    select.append(...choices.map((s) => option(s.id, sprintLabel(s), s.id === task.sprint, s.state === 'closed')));
    select.disabled = false;
  }).catch((err) => {
    if (get().taskKey === task.key) toast(err.message, { error: true });
  });
  return select;
}

function option(value, label, selected, disabled = false) {
  return h('option', { value, selected, disabled }, label);
}
