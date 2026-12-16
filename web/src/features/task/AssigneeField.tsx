// Click the name to edit it in place; Enter or leaving the field saves, Escape cancels, empty unassigns.
import { useRef, useState } from 'react';
import { initials } from '../../lib/text';

export function AssigneeField({ assignee, onSave }: { assignee: string | null; onSave: (name: string) => void }) {
  const [editing, setEditing] = useState(false);
  const done = useRef(false);

  if (!editing) {
    return (
      <div className="assignee">
        <button className="assignee-btn" type="button" title="Change assignee" onClick={() => { done.current = false; setEditing(true); }}>
          {assignee
            ? <><span className="avatar sz-24">{initials(assignee)}</span><span className="label-lg">{assignee}</span></>
            : <span className="label-lg text-muted">Unassigned</span>}
        </button>
      </div>
    );
  }
  const finish = (save: boolean, value: string) => {
    if (done.current) return;
    done.current = true;
    if (save) onSave(value.trim());
    setEditing(false);
  };
  return (
    <div className="assignee">
      <input
        className="input" type="text" defaultValue={assignee ?? ''} aria-label="Assignee" placeholder="Name" autoFocus
        onKeyDown={(e) => {
          if (e.key === 'Enter') { e.preventDefault(); finish(true, e.currentTarget.value); }
          if (e.key === 'Escape') finish(false, '');
        }}
        onBlur={(e) => finish(true, e.currentTarget.value)}
      />
    </div>
  );
}
