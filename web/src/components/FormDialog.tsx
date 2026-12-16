// Generic modal form. Keeps the dialog open and shows the error when onSubmit rejects.
import { useState, type SubmitEvent } from 'react';
import { Modal } from './Modal';

export interface FieldOption {
  value: string;
  label: string;
}

export interface Field {
  name: string;
  label: string;
  type?: 'text' | 'textarea' | 'select' | 'date';
  options?: FieldOption[];
  value?: string;
  placeholder?: string;
  required?: boolean;
  hint?: string;
}

export type FormValues = Record<string, string>;

interface FormDialogProps {
  title: string;
  fields: Field[];
  submitLabel?: string;
  /** Resolves to close the dialog; a rejection is shown in the dialog. */
  onSubmit: (values: FormValues) => Promise<unknown>;
  onClose: () => void;
}

export function FormDialog({ title, fields, submitLabel = 'Save', onSubmit, onClose }: FormDialogProps) {
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  return (
    <Modal onClose={onClose}>
      {(close) => {
        const handleSubmit = async (event: SubmitEvent<HTMLFormElement>) => {
          event.preventDefault();
          const data = new FormData(event.currentTarget);
          const values = Object.fromEntries(fields.map((f) => {
            const value = data.get(f.name);
            return [f.name, typeof value === 'string' ? value : ''];
          }));
          setBusy(true);
          try {
            await onSubmit(values);
            close();
          } catch (err) {
            setError(err instanceof Error ? err.message : String(err));
            setBusy(false);
          }
        };
        return (
          <form className="dialog-form" method="dialog" onSubmit={(e) => void handleSubmit(e)}>
            <h2 className="headline-md">{title}</h2>
            {fields.map((f) => (
              <label key={f.name} className="label-lg">
                {f.label}
                <FieldInput field={f} />
                {f.hint && <span className="label-md text-muted">{f.hint}</span>}
              </label>
            ))}
            <p className={`form-error${error ? '' : ' hidden'}`} role="alert">{error}</p>
            <div className="dialog-actions">
              <button className="btn btn-secondary" type="button" onClick={close}>Cancel</button>
              <button className="btn btn-primary" type="submit" disabled={busy}>{submitLabel}</button>
            </div>
          </form>
        );
      }}
    </Modal>
  );
}

function FieldInput({ field: f }: { field: Field }) {
  if (f.type === 'select') {
    return (
      <select name={f.name} className="input" defaultValue={f.value}>
        {(f.options ?? []).map((o) => <option key={o.value} value={o.value}>{o.label}</option>)}
      </select>
    );
  }
  const common = {
    className: 'input', name: f.name, defaultValue: f.value ?? '',
    placeholder: f.placeholder ?? '', required: f.required ?? false,
  };
  return f.type === 'textarea' ? <textarea {...common} /> : <input type={f.type ?? 'text'} {...common} />;
}
