// Priority and labels (.github/task/task-fields.md) as shown on board cards, plus the priority options.
import type { Priority, Task } from '../../api/types';
import { Icon } from '../../components/Icon';

export const PRIORITIES: { value: Priority; label: string; icon: string }[] = [
  { value: 'low', label: 'Low', icon: 'keyboard_double_arrow_down' },
  { value: 'medium', label: 'Medium', icon: 'drag_handle' },
  { value: 'high', label: 'High', icon: 'keyboard_arrow_up' },
  { value: 'urgent', label: 'Urgent', icon: 'priority_high' },
];

const CARD_LABELS = 3;

export function isPriority(value: string): value is Priority {
  return PRIORITIES.some((p) => p.value === value);
}

/** Card badge; Medium is the default and shows nothing. */
export function PriorityBadge({ task }: { task: Task }) {
  const p = PRIORITIES.find((x) => x.value === task.priority);
  if (!p || p.value === 'medium') return null;
  return (
    <span className={`priority-badge priority-${p.value}`} title={`${p.label} priority`}>
      <Icon name={p.icon} />
      <span className="label-sm">{p.label}</span>
    </span>
  );
}

/** Up to three chips, then "+N". */
export function CardLabels({ task }: { task: Task }) {
  if (!task.labels.length) return null;
  const extra = task.labels.length - CARD_LABELS;
  return (
    <div className="card-labels" aria-label="Labels">
      {task.labels.slice(0, CARD_LABELS).map((l) => <span key={l} className="label-chip">{l}</span>)}
      {extra > 0 && <span className="label-chip label-more">+{extra}</span>}
    </div>
  );
}
