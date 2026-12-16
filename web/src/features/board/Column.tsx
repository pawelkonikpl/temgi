// One board column: header with the count and "+", the cards, and a drop target for dragged cards.
import { useState } from 'react';
import type { Column as BoardColumn, Task } from '../../api/types';
import { IconWithFallback } from '../../components/Icon';
import { Card } from './Card';

interface ColumnProps {
  column: BoardColumn;
  tasks: Task[];
  /** Linked channel name of the board, shown on cards mentioned there. */
  channel: string | null;
  discussed: Set<string>;
  onOpen: (key: string) => void;
  onAdd: (status: string) => void;
  /** A card with `key` was dropped here. */
  onDrop: (key: string, status: string) => void;
}

export function Column({ column, tasks, channel, discussed, onOpen, onAdd, onDrop }: ColumnProps) {
  const [target, setTarget] = useState(false);
  return (
    <section
      className={`column${target ? ' drop-target' : ''}`} aria-label={column.name}
      onDragOver={(e) => { e.preventDefault(); setTarget(true); }}
      onDragLeave={(e) => { if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setTarget(false); }}
      onDrop={(e) => {
        e.preventDefault();
        setTarget(false);
        onDrop(e.dataTransfer.getData('text/plain'), column.key);
      }}
    >
      <header className="column-head">
        <div className="column-head-title">
          <h2 className="label-lg truncate">{column.name}</h2>
          <span className="pill">{tasks.length}</span>
        </div>
        <button className="icon-btn" type="button" aria-label={`Add ticket to ${column.name}`} onClick={() => onAdd(column.key)}>
          <IconWithFallback name="add" fallback="+" />
        </button>
      </header>
      <div className="column-cards">
        {tasks.length
          ? tasks.map((t) => (
            <Card key={t.key} task={t} onOpen={onOpen} linkedChannel={discussed.has(t.key) ? channel : null} />
          ))
          : <p className="body-sm column-empty">No tickets</p>}
      </div>
    </section>
  );
}
