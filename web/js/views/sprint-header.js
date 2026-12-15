// Board header pieces for the sprint view: title, dates with progress, and Start/Close.
import { h, icon } from '../dom.js';
import { setSprintState } from '../sprint-actions.js';
import { toast } from '../toast.js';
import { dateRange, progress } from './sprint-format.js';

/** "Sprint 31 · Board" over "Dec 9 – Dec 20 · 1 of 3 tickets completed · 2 active tickets". */
export function sprintHeadText(board, sprint, tasks) {
  const p = progress(board, tasks);
  return h('div', { class: 'board-head-text' },
    h('div', { class: 'board-title' },
      h('h1', { class: 'headline-lg' }, `${sprint.name} · ${board.name}`),
      board.channel && h('span', { class: 'pill pill-soft' }, `Synced with #${board.channel}`)),
    h('p', { class: 'body-sm text-muted tabular' },
      `${dateRange(sprint.start_date, sprint.end_date)} · ${p.completed} of ${p.total} tickets completed · `
      + `${p.active} active ${p.active === 1 ? 'ticket' : 'tickets'}`));
}

/** "Start sprint" for planned, "Close sprint" for active, nothing for closed. */
export function sprintStateButton(sprint) {
  const next = { planned: ['active', 'play_arrow', 'Start sprint'], active: ['closed', 'flag', 'Close sprint'] }[sprint.state];
  if (!next) return null;
  const [state, glyph, label] = next;
  return h('button', {
    class: 'btn btn-secondary', type: 'button',
    onclick: () => setSprintState(sprint.id, state).catch((err) => toast(err.message, { error: true })),
  }, icon(glyph), label);
}

export function sprintNotFound(board) {
  return h('div', { class: 'empty-state' },
    h('p', { class: 'body-md text-muted' }, 'Sprint not found'),
    h('a', { class: 'btn btn-secondary', href: `#/boards/${board}` }, 'Back to board'));
}
