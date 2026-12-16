// Sprint labels and progress shared by the nav, the sprint header and the task view.
import type { Board, Sprint, SprintState, Task } from '../api/types';

export const STATE_LABELS: Record<SprintState, string> = { planned: 'Planned', active: 'Active', closed: 'Closed' };

/** "Sprint 31 · Active" */
export function sprintLabel(sprint: Sprint): string {
  return `${sprint.name} · ${STATE_LABELS[sprint.state]}`;
}

/** "Dec 9 – Dec 20"; years are shown only when the sprint crosses a year boundary. */
export function dateRange(start: string, end: string): string {
  const withYear = start.slice(0, 4) !== end.slice(0, 4);
  return `${formatDate(start, withYear)} – ${formatDate(end, withYear)}`;
}

function formatDate(iso: string, withYear: boolean): string {
  return new Date(`${iso}T00:00:00Z`).toLocaleDateString('en-US', {
    month: 'short', day: 'numeric', year: withYear ? 'numeric' : undefined, timeZone: 'UTC',
  });
}

/** Completed = the task sits in the board's last column; active = in the sprint and not completed. */
export function progress(board: Board, tasks: Task[]): { total: number; completed: number; active: number } {
  const last = board.columns[board.columns.length - 1]?.key;
  const completed = tasks.filter((t) => t.status === last).length;
  return { total: tasks.length, completed, active: tasks.length - completed };
}
