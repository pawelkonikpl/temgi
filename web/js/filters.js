// Card filters shared by the board, the nav counters and the search box.
import { taskKeys } from './dom.js';

/** Keys of tasks mentioned in the given messages. */
export function discussedKeys(messages) {
  return new Set(messages.flatMap((m) => taskKeys(m.body)));
}

export const FILTERS = [
  { id: 'all', label: 'All tickets', test: () => true },
  { id: 'mine', label: 'Assigned to me', test: (t, ctx) => !!ctx.user && t.assignee === ctx.user },
  { id: 'unassigned', label: 'Unassigned', test: (t) => !t.assignee },
  { id: 'discussed', label: 'Linked in chat', test: (t, ctx) => ctx.discussed.has(t.key) },
];

/** Context for filter tests: the user and the tasks discussed in the board's linked channel. */
export function filterContext(state) {
  return { user: state.user, discussed: discussedKeys(state.linkedMessages) };
}

export function matchesQuery(task, query) {
  const q = query.trim().toLowerCase();
  return !q || task.key.toLowerCase().includes(q) || task.title.toLowerCase().includes(q)
    || (task.labels ?? []).some((l) => l.includes(q));
}
