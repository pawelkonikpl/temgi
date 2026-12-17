// Edits one board in Board settings: name, linked channel, and who may open it.
import { useState, type SubmitEvent } from 'react';
import { useChannels } from '../../api/queries';
import type { AccessRule, AdminBoard, BoardVisibility } from '../../api/types';
import { Icon } from '../../components/Icon';
import { toast } from '../../store/toast';
import { saveBoardSettings } from './actions';
import { RulePicker } from './RulePicker';

export function BoardAccessForm({ board }: { board: AdminBoard }) {
  const channels = useChannels().data ?? [];
  const [name, setName] = useState(board.name);
  const [channel, setChannel] = useState(board.channel ?? '');
  const [access, setAccess] = useState<BoardVisibility>(board.access);
  const [rules, setRules] = useState<AccessRule[]>(board.rules);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const submit = async (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await saveBoardSettings(board.slug, { name: name.trim(), channel, access, rules });
      toast(`Saved ${name.trim()}`);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <form className="panel board-access-form" onSubmit={(e) => void submit(e)} aria-label={`Settings of ${board.name}`}>
      <div className="panel-head">
        <h2 className="headline-sm">{board.name}</h2>
        <span className="key-chip">{board.slug}</span>
      </div>
      <div className="settings-grid">
        <label className="label-lg">
          Name
          <input className="input" value={name} required maxLength={100} onChange={(e) => setName(e.target.value)} />
        </label>
        <label className="label-lg">
          Linked channel
          <select className="input" value={channel} onChange={(e) => setChannel(e.target.value)}>
            <option value="">— none —</option>
            {channels.map((c) => <option key={c.id} value={c.name}>#{c.name}</option>)}
          </select>
        </label>
      </div>
      <fieldset className="access-choice">
        <legend className="label-lg">Who can open this board</legend>
        <AccessOption value="everyone" current={access} onPick={setAccess}
          title="Everyone signed in" hint="Every Temgi user sees the board and its tickets." />
        <AccessOption value="restricted" current={access} onPick={setAccess}
          title="Only selected groups and people" hint="Admins always see every board." />
      </fieldset>
      {access === 'restricted' && (
        <>
          <RuleList rules={rules} onRemove={(r) => setRules(rules.filter((x) => x !== r))} />
          <RulePicker taken={rules} onAdd={(r) => setRules([...rules, r])} />
        </>
      )}
      {error && <p className="form-error" role="alert">{error}</p>}
      <div className="dialog-actions">
        <button className="btn btn-primary" type="submit" disabled={busy}>{busy ? 'Saving…' : 'Save'}</button>
      </div>
    </form>
  );
}

interface AccessOptionProps {
  value: BoardVisibility;
  current: BoardVisibility;
  onPick: (value: BoardVisibility) => void;
  title: string;
  hint: string;
}

function AccessOption({ value, current, onPick, title, hint }: AccessOptionProps) {
  return (
    <label className="access-option">
      <input type="radio" name="access" value={value} checked={current === value} onChange={() => onPick(value)} />
      <span>
        <span className="label-lg">{title}</span>
        <span className="body-sm text-muted">{hint}</span>
      </span>
    </label>
  );
}

function RuleList({ rules, onRemove }: { rules: AccessRule[]; onRemove: (rule: AccessRule) => void }) {
  if (rules.length === 0) {
    return <p className="body-sm text-muted">Nobody but admins yet: add a group or a person below.</p>;
  }
  return (
    <ul className="rule-list" aria-label="Who has access">
      {rules.map((r) => (
        <li key={`${r.kind}:${r.value}`} className="rule-chip">
          <Icon name={r.kind === 'group' ? 'group' : 'person'} />
          <span className="truncate">{r.label ?? r.value}</span>
          <button type="button" className="label-remove" aria-label={`Remove ${r.label ?? r.value}`} onClick={() => onRemove(r)}>
            ×
          </button>
        </li>
      ))}
    </ul>
  );
}
