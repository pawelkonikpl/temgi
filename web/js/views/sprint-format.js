// Sprint labels and progress shared by the nav, the sprint header and the task view.

export const STATE_LABELS = { planned: 'Planned', active: 'Active', closed: 'Closed' };

/** "Sprint 31 · Active" */
export function sprintLabel(sprint) {
  return `${sprint.name} · ${STATE_LABELS[sprint.state] ?? sprint.state}`;
}

/** "Dec 9 – Dec 20"; years are shown only when the sprint crosses a year boundary. */
export function dateRange(start, end) {
  const withYear = start.slice(0, 4) !== end.slice(0, 4);
  return `${formatDate(start, withYear)} – ${formatDate(end, withYear)}`;
}

function formatDate(iso, withYear) {
  return new Date(`${iso}T00:00:00Z`).toLocaleDateString('en-US', {
    month: 'short', day: 'numeric', year: withYear ? 'numeric' : undefined, timeZone: 'UTC',
  });
}

/** Completed = the task sits in the board's last column; active = in the sprint and not completed. */
export function progress(board, tasks) {
  const last = board.columns[board.columns.length - 1]?.key;
  const completed = tasks.filter((t) => t.status === last).length;
  return { total: tasks.length, completed, active: tasks.length - completed };
}
