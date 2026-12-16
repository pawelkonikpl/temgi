// Acceptance criteria checklist: toggle, add and remove; progress "k of n done".
import { useState } from 'react';
import type { Criterion } from '../../api/types';
import { IconWithFallback } from '../../components/Icon';
import { toastError } from '../../store/toast';
import { addCriterion, deleteCriterion, setCriterionDone } from './actions';

const MAX_TEXT = 300;

export function Criteria({ taskKey, items }: { taskKey: string; items: Criterion[] }) {
  const [text, setText] = useState('');
  const done = items.filter((c) => c.done).length;
  return (
    <div className="criteria">
      <div className="panel-head">
        <h3 className="label-lg">Acceptance criteria</h3>
        <span className="label-md text-muted tabular">{items.length ? `${done} of ${items.length} done` : 'None yet'}</span>
      </div>
      {items.map((c) => (
        <div key={c.id} className="criterion">
          <label className="criterion-label">
            {/* Uncontrolled, so a click shows at once; `key` resets it to the server's answer. */}
            <input
              key={String(c.done)} type="checkbox" defaultChecked={c.done}
              onChange={(e) => { setCriterionDone(taskKey, c.id, e.target.checked).catch(toastError); }}
            />
            <span className={`body-sm${c.done ? ' criterion-done' : ''}`}>{c.text}</span>
          </label>
          <button
            className="icon-btn criterion-remove" type="button" aria-label={`Remove "${c.text}"`}
            onClick={() => { deleteCriterion(taskKey, c.id).catch(toastError); }}
          >
            <IconWithFallback name="close" fallback="✕" />
          </button>
        </div>
      ))}
      <form
        className="criteria-add"
        onSubmit={(e) => {
          e.preventDefault();
          const value = text.trim();
          if (value) addCriterion(taskKey, value).then(() => setText(''), toastError);
        }}
      >
        <input
          className="input" type="text" placeholder="Add an acceptance criterion" aria-label="New acceptance criterion"
          maxLength={MAX_TEXT} value={text} onChange={(e) => setText(e.target.value)}
        />
        <button className="btn btn-secondary" type="submit">Add</button>
      </form>
    </div>
  );
}
