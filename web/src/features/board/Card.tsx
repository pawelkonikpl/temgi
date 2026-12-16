// Ticket card in the mockup's "card-elevated" style. Draggable; click or Enter opens the task.
import { useState } from 'react';
import type { Task } from '../../api/types';
import { Icon } from '../../components/Icon';
import { initials, shortName } from '../../lib/text';
import { shortDate } from '../../lib/time';
import { CardLabels, PriorityBadge } from '../task/fields';

interface CardProps {
  task: Task;
  onOpen: (key: string) => void;
  /** Channel name when the task is mentioned there, else null. */
  linkedChannel: string | null;
}

export function Card({ task, onOpen, linkedChannel }: CardProps) {
  const [dragging, setDragging] = useState(false);
  const desc = task.description.trim().split('\n')[0];
  return (
    <article
      className={`card${dragging ? ' dragging' : ''}`} draggable tabIndex={0} data-key={task.key}
      aria-label={`${task.key} ${task.title}`}
      onClick={() => onOpen(task.key)}
      onKeyDown={(e) => { if (e.key === 'Enter') onOpen(task.key); }}
      onDragStart={(e) => {
        e.dataTransfer.setData('text/plain', task.key);
        e.dataTransfer.effectAllowed = 'move';
        setDragging(true);
      }}
      onDragEnd={() => setDragging(false)}
    >
      <header className="card-top">
        <span className="mono-sm text-secondary">{task.key}</span>
        <PriorityBadge task={task} />
      </header>
      <div>
        <h3 className="headline-sm">{task.title}</h3>
        {desc && <p className="body-sm card-desc">{desc}</p>}
      </div>
      <CardLabels task={task} />
      {linkedChannel && (
        <div className="card-linked"><Icon name="forum" /><span className="label-sm">Discussed in #{linkedChannel}</span></div>
      )}
      <footer className="card-foot">
        <span className="label-md text-muted tabular">Updated {shortDate(task.updated_at)}</span>
        {task.assignee ? (
          <div className="card-person">
            <span className="avatar" title={task.assignee}>{initials(task.assignee)}</span>
            <span className="label-sm">{shortName(task.assignee)}</span>
          </div>
        ) : <span className="label-sm text-muted">Unassigned</span>}
      </footer>
    </article>
  );
}
