// "Configure columns": edit names, add, remove and reorder; saved as one PUT of the whole list.
import { useRef, useState, type SubmitEvent } from 'react';
import type { Column } from '../../api/types';
import { IconWithFallback } from '../../components/Icon';
import { Modal } from '../../components/Modal';
import { toKey } from '../../lib/text';

interface ColumnsDialogProps {
  columns: Column[];
  /** On rejection the error is shown and the edits are kept. */
  onSave: (columns: Column[]) => Promise<void>;
  onClose: () => void;
}

export function ColumnsDialog({ columns, onSave, onClose }: ColumnsDialogProps) {
  // `id` keeps React's row identity stable while keys are typed, duplicated or reordered.
  const [rows, setRows] = useState(() => columns.map((c, id) => ({ id, key: c.key, name: c.name })));
  const nextId = useRef(columns.length);
  const [newKey, setNewKey] = useState('');
  const [newName, setNewName] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const nameInput = useRef<HTMLInputElement>(null);

  const move = (i: number, delta: number) => setRows((all) => {
    const next = [...all];
    const [row] = next.splice(i, 1);
    if (row) next.splice(i + delta, 0, row);
    return next;
  });
  const rename = (i: number, name: string) => setRows((all) => all.map((r, j) => (j === i ? { ...r, name } : r)));
  const remove = (i: number) => setRows((all) => all.filter((_, j) => j !== i));
  const addRow = () => {
    const name = newName.trim();
    if (!name) return;
    const id = nextId.current++;
    setRows((all) => [...all, { id, key: newKey.trim() || toKey(name), name }]);
    setNewName('');
    setNewKey('');
    nameInput.current?.focus();
  };

  return (
    <Modal onClose={onClose}>
      {(close) => {
        const submit = async (event: SubmitEvent<HTMLFormElement>) => {
          event.preventDefault();
          setBusy(true);
          try {
            await onSave(rows.map(({ key, name }) => ({ key, name })));
            close();
          } catch (err) {
            setError(err instanceof Error ? err.message : String(err));
            setBusy(false);
          }
        };
        return (
          <form className="dialog-form" onSubmit={(e) => void submit(e)}>
            <h2 className="headline-md">Configure columns</h2>
            <p className="body-sm text-muted">A column that still holds tickets cannot be removed. Keys identify columns and become task statuses.</p>
            <div className="col-rows">
              {rows.map((row, i) => (
                <div key={row.id} className="col-row">
                  <span className="mono-sm text-muted truncate" title={row.key}>{row.key}</span>
                  <input className="input" type="text" value={row.name} aria-label={`Name of ${row.key}`} onChange={(e) => rename(i, e.target.value)} />
                  <button className="icon-btn" type="button" aria-label="Move earlier" disabled={i === 0} onClick={() => move(i, -1)}>
                    <IconWithFallback name="arrow_upward" fallback="↑" />
                  </button>
                  <button className="icon-btn" type="button" aria-label="Move later" disabled={i === rows.length - 1} onClick={() => move(i, 1)}>
                    <IconWithFallback name="arrow_downward" fallback="↓" />
                  </button>
                  <button className="icon-btn btn-danger" type="button" aria-label={`Remove ${row.key}`} onClick={() => remove(i)}>
                    <IconWithFallback name="delete" fallback="✕" />
                  </button>
                </div>
              ))}
            </div>
            <div className="col-add">
              <input type="text" placeholder="key (auto)" className="input mono-sm" value={newKey} onChange={(e) => setNewKey(e.target.value)} />
              <input
                ref={nameInput} className="input" type="text" placeholder="Column name" value={newName}
                onChange={(e) => setNewName(e.target.value)}
                onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); addRow(); } }}
              />
              <button className="btn btn-secondary" type="button" onClick={addRow}>Add</button>
            </div>
            <p className={`form-error${error ? '' : ' hidden'}`} role="alert">{error}</p>
            <div className="dialog-actions">
              <button className="btn btn-secondary" type="button" onClick={close}>Cancel</button>
              <button className="btn btn-primary" type="submit" disabled={busy}>Save</button>
            </div>
          </form>
        );
      }}
    </Modal>
  );
}
