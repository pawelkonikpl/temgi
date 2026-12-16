// "Sprint" row of the Details card: none or one of the board's open sprints. Closed sprints are
// offered only when the task is already in one (and then cannot be picked again).
import { useBoardSprints } from '../../api/queries';
import type { Task } from '../../api/types';
import { sprintLabel } from '../../lib/sprint-format';

/** `onSave('')` takes the task out of its sprint. */
export function SprintSelect({ task, onSave }: { task: Task; onSave: (sprint: string) => void }) {
  const sprints = useBoardSprints(task.board).data;
  const choices = (sprints ?? []).filter((s) => s.state !== 'closed' || s.id === task.sprint);
  return (
    <select
      key={`${task.sprint ?? ''}/${sprints ? 'loaded' : 'loading'}`} className="select-plain" aria-label="Sprint"
      disabled={!sprints} defaultValue={task.sprint ?? ''} onChange={(e) => onSave(e.target.value)}
    >
      <option value="">— none —</option>
      {choices.map((s) => <option key={s.id} value={s.id} disabled={s.state === 'closed'}>{sprintLabel(s)}</option>)}
    </select>
  );
}
