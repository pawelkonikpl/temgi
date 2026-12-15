// "Sprints" items of the left rail: sprints of every board, grouped under the board's name,
// so switching boards never hides them. Also the "New sprint" form.
import { h, icon } from '../dom.js';
import { createSprint } from '../sprint-actions.js';
import { openFormDialog } from './form-dialog.js';
import { sprintLabel } from './sprint-format.js';

/** Boards in nav order, each with its sprints in API order; boards without sprints are skipped. */
export function sprintItems(s) {
  return s.boards
    .map((b) => ({ board: b, sprints: s.sprints.filter((sp) => sp.board === b.slug) }))
    .filter((g) => g.sprints.length)
    .map((g) => h('div', { class: 'nav-group', role: 'group', 'aria-label': `${g.board.name} sprints` },
      h('p', { class: 'nav-subhead truncate' }, g.board.name),
      g.sprints.map((sp) => sprintLink(s, sp))));
}

function sprintLink(s, sp) {
  const open = s.view === 'board' && sp.id === s.sprint;
  return h('a', {
    class: 'nav-item', href: `#/boards/${sp.board}/sprints/${sp.id}`,
    'aria-current': open ? 'page' : null,
  }, h('span', { class: 'nav-item-main' },
    icon(open ? 'view_kanban' : 'schedule', 'board-icon'),
    h('span', { class: 'label-lg truncate' }, sprintLabel(sp))));
}

/** The board defaults to the open one; the first board when none is open. */
export function openSprintForm(s) {
  openFormDialog({
    title: 'New sprint',
    submitLabel: 'Create sprint',
    fields: [
      {
        name: 'board', label: 'Board', type: 'select', value: s.board ?? s.boards[0]?.slug,
        options: s.boards.map((b) => ({ value: b.slug, label: b.name })),
      },
      { name: 'name', label: 'Name', required: true, placeholder: 'Sprint 31' },
      { name: 'start_date', label: 'Start', type: 'date', required: true },
      { name: 'end_date', label: 'End', type: 'date', required: true },
    ],
    onSubmit: (v) => createSprint(v.board, { name: v.name.trim(), start_date: v.start_date, end_date: v.end_date }),
  });
}
