// "Sprints" items of the left rail: the active board's sprints, plus the "New sprint" form.
import { h, icon } from '../dom.js';
import { createSprint } from '../sprint-actions.js';
import { openFormDialog } from './form-dialog.js';
import { sprintLabel } from './sprint-format.js';

/** Links in API order (active, planned, closed); the open sprint gets the kanban icon. */
export function sprintItems(s) {
  return s.sprints.map((sp) => {
    const open = s.view === 'board' && sp.id === s.sprint;
    return h('a', {
      class: 'nav-item', href: `#/boards/${s.board}/sprints/${sp.id}`,
      'aria-current': open ? 'page' : null,
    }, h('span', { class: 'nav-item-main' },
      icon(open ? 'view_kanban' : 'schedule', 'board-icon'),
      h('span', { class: 'label-lg truncate' }, sprintLabel(sp))));
  });
}

export function openSprintForm() {
  openFormDialog({
    title: 'New sprint',
    submitLabel: 'Create sprint',
    fields: [
      { name: 'name', label: 'Name', required: true, placeholder: 'Sprint 31' },
      { name: 'start_date', label: 'Start', type: 'date', required: true },
      { name: 'end_date', label: 'End', type: 'date', required: true },
    ],
    onSubmit: (v) => createSprint({ name: v.name.trim(), start_date: v.start_date, end_date: v.end_date }),
  });
}
