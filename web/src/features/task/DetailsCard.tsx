// "Details" card of the task view: status from the board's configured columns, assignee, board,
// priority, labels, sprint and the linked channel.
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import type { Board, Task, TaskPatch } from '../../api/types';
import { paths } from '../../lib/routes';
import { toastError } from '../../store/toast';
import { updateTask } from './actions';
import { AssigneeField } from './AssigneeField';
import { isPriority, PRIORITIES } from './fields';
import { LabelEditor } from './LabelEditor';
import { SprintSelect } from './SprintSelect';

export function DetailsCard({ task, board }: { task: Task; board: Board | undefined }) {
  const save = (patch: TaskPatch) => { updateTask(task.key, patch).catch(toastError); };
  const columns = board?.columns ?? [{ key: task.status, name: task.status_name }];
  return (
    <aside className="panel details-card">
      <h2 className="headline-sm">Details</h2>
      <label className="details-field">
        <span className="label-md text-muted">Status</span>
        <select key={task.status} className="input" aria-label="Status" defaultValue={task.status} onChange={(e) => save({ status: e.target.value })}>
          {columns.map((c) => <option key={c.key} value={c.key}>{c.name}</option>)}
        </select>
      </label>
      <Row label="Assignee"><AssigneeField assignee={task.assignee} onSave={(assignee) => save({ assignee })} /></Row>
      <Row label="Board"><Link className="label-lg board-link" to={paths.board(task.board)}>{board?.name ?? task.board}</Link></Row>
      <Row label="Priority">
        <select
          key={task.priority} className="input" aria-label="Priority" defaultValue={task.priority}
          onChange={(e) => { if (isPriority(e.target.value)) save({ priority: e.target.value }); }}
        >
          {PRIORITIES.map((p) => <option key={p.value} value={p.value}>{p.label}</option>)}
        </select>
      </Row>
      <Row label="Labels"><LabelEditor labels={task.labels} onSave={(labels) => updateTask(task.key, { labels })} /></Row>
      <Row label="Sprint"><SprintSelect task={task} onSave={(sprint) => save({ sprint })} /></Row>
      {board?.channel && (
        <Row label="Channel"><Link className="mono-sm text-secondary" to={paths.channel(board.channel)}>#{board.channel}</Link></Row>
      )}
    </aside>
  );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
  return <div className="details-row"><span className="label-md text-muted">{label}</span>{children}</div>;
}
