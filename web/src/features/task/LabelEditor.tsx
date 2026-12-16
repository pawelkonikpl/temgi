// Label chips with a remove button and an input; Enter adds. The server normalizes and dedupes.
import { useState } from 'react';
import { toastError } from '../../store/toast';

const MAX_LABEL = 30;

export function LabelEditor({ labels, onSave }: { labels: string[]; onSave: (labels: string[]) => Promise<void> }) {
  const [text, setText] = useState('');
  const save = (next: string[], clear: boolean) => {
    onSave(next).then(() => { if (clear) setText(''); }, toastError);
  };
  return (
    <div className="label-editor">
      {labels.map((l) => (
        <span key={l} className="label-chip">
          {l}
          <button className="label-remove" type="button" aria-label={`Remove label ${l}`} onClick={() => save(labels.filter((x) => x !== l), false)}>×</button>
        </span>
      ))}
      <input
        className="input label-input" type="text" placeholder="Add label" aria-label="Add label" maxLength={MAX_LABEL}
        value={text} onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key !== 'Enter') return;
          e.preventDefault();
          const value = text.trim();
          if (value) save([...labels, value], true);
        }}
      />
    </div>
  );
}
