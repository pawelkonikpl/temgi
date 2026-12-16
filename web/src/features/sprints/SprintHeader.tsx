// Board header pieces for the sprint view: title, dates with progress, Start/Close, and "not found".
import { Link } from 'react-router';
import type { Board, Sprint, SprintState, Task } from '../../api/types';
import { Icon } from '../../components/Icon';
import { paths } from '../../lib/routes';
import { dateRange, progress } from '../../lib/sprint-format';
import { toastError } from '../../store/toast';
import { setSprintState } from './actions';

/** "Sprint 31 · Board" over "Dec 9 – Dec 20 · 1 of 3 tickets completed · 2 active tickets". */
export function SprintHeadText({ board, sprint, tasks }: { board: Board; sprint: Sprint; tasks: Task[] }) {
  const p = progress(board, tasks);
  return (
    <div className="board-head-text">
      <div className="board-title">
        <h1 className="headline-lg">{sprint.name} · {board.name}</h1>
        {board.channel && <span className="pill pill-soft">Synced with #{board.channel}</span>}
      </div>
      <p className="body-sm text-muted tabular">
        {`${dateRange(sprint.start_date, sprint.end_date)} · ${p.completed} of ${p.total} tickets completed · ${p.active} active ${p.active === 1 ? 'ticket' : 'tickets'}`}
      </p>
    </div>
  );
}

const NEXT_STATE: Partial<Record<SprintState, [SprintState, string, string]>> = {
  planned: ['active', 'play_arrow', 'Start sprint'],
  active: ['closed', 'flag', 'Close sprint'],
};

/** "Start sprint" for planned, "Close sprint" for active, nothing for closed. */
export function SprintStateButton({ sprint }: { sprint: Sprint }) {
  const next = NEXT_STATE[sprint.state];
  if (!next) return null;
  const [state, glyph, label] = next;
  return (
    <button className="btn btn-secondary" type="button" onClick={() => { setSprintState(sprint.id, state).catch(toastError); }}>
      <Icon name={glyph} />{label}
    </button>
  );
}

export function SprintNotFound({ board }: { board: string }) {
  return (
    <div className="empty-state">
      <p className="body-md text-muted">Sprint not found</p>
      <Link className="btn btn-secondary" to={paths.board(board)}>Back to board</Link>
    </div>
  );
}

