// Card filters shared by the board, the nav counters and the search box.
import type { Message, Task } from '../api/types';
import type { FilterId } from '../store/ui';
import { taskKeys } from './text';

export interface FilterContext {
  /** Display name of the signed-in user. */
  user: string;
  /** Keys of tasks mentioned in the board's linked channel. */
  discussed: Set<string>;
}

export interface Filter {
  id: FilterId;
  label: string;
  test: (task: Task, ctx: FilterContext) => boolean;
}

/** Keys of tasks mentioned in the given messages. */
export function discussedKeys(messages: Message[]): Set<string> {
  return new Set(messages.flatMap((m) => taskKeys(m.body)));
}

export const FILTERS: Filter[] = [
  { id: 'all', label: 'All tickets', test: () => true },
  { id: 'mine', label: 'Assigned to me', test: (t, ctx) => !!ctx.user && t.assignee === ctx.user },
  { id: 'unassigned', label: 'Unassigned', test: (t) => !t.assignee },
  { id: 'discussed', label: 'Linked in chat', test: (t, ctx) => ctx.discussed.has(t.key) },
];

export function matchesQuery(task: Task, query: string): boolean {
  const q = query.trim().toLowerCase();
  return !q || task.key.toLowerCase().includes(q) || task.title.toLowerCase().includes(q)
    || task.labels.some((l) => l.includes(q));
}
