// "Sprints" items of the left rail: sprints of every board, grouped under the board's name,
// so switching boards never hides them.
import { Link } from 'react-router';
import type { Board, Sprint } from '../../api/types';
import { Icon } from '../../components/Icon';
import { paths } from '../../lib/routes';
import { sprintLabel } from '../../lib/sprint-format';

interface SprintNavProps {
  boards: Board[];
  sprints: Sprint[];
  /** Id of the sprint open in the center pane, if any. */
  openSprint: string | null;
}

/** Boards in nav order, each with its sprints in API order; boards without sprints are skipped. */
export function SprintNav({ boards, sprints, openSprint }: SprintNavProps) {
  const groups = boards
    .map((board) => ({ board, sprints: sprints.filter((sp) => sp.board === board.slug) }))
    .filter((g) => g.sprints.length);
  if (groups.length === 0) return <p className="nav-empty">No sprints yet</p>;
  return groups.map((g) => (
    <div key={g.board.slug} className="nav-group" role="group" aria-label={`${g.board.name} sprints`}>
      <p className="nav-subhead truncate">{g.board.name}</p>
      {g.sprints.map((sp) => {
        const open = sp.id === openSprint;
        return (
          <Link key={sp.id} className="nav-item" to={paths.sprint(sp.board, sp.id)} aria-current={open ? 'page' : undefined}>
            <span className="nav-item-main">
              <Icon name={open ? 'view_kanban' : 'schedule'} className="board-icon" />
              <span className="label-lg truncate">{sprintLabel(sp)}</span>
            </span>
          </Link>
        );
      })}
    </div>
  ));
}
