// Adds access rules: searches Keycloak groups or users through the admin API, or, when the
// directory is not configured (503), takes a group path typed by hand.
import { useQuery } from '@tanstack/react-query';
import { useEffect, useState } from 'react';
import { isApiError } from '../../api/client';
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import type { AccessRule } from '../../api/types';
import { Icon } from '../../components/Icon';

type Kind = AccessRule['kind'];

interface RulePickerProps {
  /** Rules already on the board; their entries are not offered again. */
  taken: AccessRule[];
  onAdd: (rule: AccessRule) => void;
}

export function RulePicker({ taken, onAdd }: RulePickerProps) {
  const [kind, setKind] = useState<Kind>('group');
  const [query, setQuery] = useState('');
  const q = useDebounced(query.trim(), 250);
  const results = useDirectory(kind, q);
  const unavailable = isApiError(results.error, 503);
  const isTaken = (value: string) => taken.some((r) => r.kind === kind && r.value === value);

  return (
    <div className="rule-picker">
      <div className="rule-picker-bar">
        <div className="rule-kind" role="group" aria-label="Rule type">
          {(['group', 'user'] as const).map((k) => (
            <button
              key={k} type="button" className="chip" aria-pressed={kind === k}
              onClick={() => { setKind(k); setQuery(''); }}
            >
              <Icon name={k === 'group' ? 'group' : 'person'} />{k === 'group' ? 'Groups' : 'Users'}
            </button>
          ))}
        </div>
        <input
          className="input" type="search" value={query} onChange={(e) => setQuery(e.target.value)}
          placeholder={kind === 'group' ? 'Search Keycloak groups…' : 'Search Keycloak users…'}
          aria-label={kind === 'group' ? 'Search groups' : 'Search users'}
        />
      </div>
      {unavailable ? (
        <ManualGroup kind={kind} value={q} onAdd={onAdd} taken={isTaken(q)} />
      ) : (
        <ul className="rule-results" aria-label="Search results">
          {results.isPending && <li className="body-sm text-muted">Searching…</li>}
          {results.data?.length === 0 && <li className="body-sm text-muted">Nothing found in Keycloak.</li>}
          {results.data?.map((r) => (
            <li key={r.value}>
              <button
                type="button" className="rule-result" disabled={isTaken(r.value)}
                onClick={() => onAdd(r)}
              >
                <span className="label-lg truncate">{r.label ?? r.value}</span>
                <span className="body-sm text-muted truncate">{r.hint}</span>
                <Icon name={isTaken(r.value) ? 'check' : 'add'} />
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

/** `value`, once it has stopped changing for `ms`. */
function useDebounced(value: string, ms: number): string {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(value), ms);
    return () => clearTimeout(timer);
  }, [value, ms]);
  return settled;
}

interface Found extends AccessRule {
  hint?: string;
}

/** Directory search results as rules; a 503 means no service account is configured. */
function useDirectory(kind: Kind, q: string) {
  return useQuery({
    queryKey: keys.directory(kind, q),
    queryFn: async (): Promise<Found[]> => {
      if (kind === 'group') {
        const groups = await api.directoryGroups(q);
        return groups.map((g) => ({ kind, value: g.path, label: g.path }));
      }
      const users = await api.directoryUsers(q);
      return users.map((u) => ({ kind, value: u.id, label: u.username, hint: u.name }));
    },
    staleTime: 30_000,
    retry: false,
    meta: { silent: true },
  });
}

interface ManualGroupProps {
  kind: Kind;
  value: string;
  taken: boolean;
  onAdd: (rule: AccessRule) => void;
}

function ManualGroup({ kind, value, taken, onAdd }: ManualGroupProps) {
  if (kind === 'user') {
    return <p className="body-sm text-muted">Keycloak search is not configured, so users can't be picked here.</p>;
  }
  const path = value.startsWith('/') ? value : `/${value}`;
  return (
    <div className="rule-manual">
      <p className="body-sm text-muted">Keycloak search is not configured: type the group's full path, e.g. /design.</p>
      <button
        type="button" className="btn btn-secondary btn-sm" disabled={!value || taken}
        onClick={() => onAdd({ kind: 'group', value: path })}
      >
        <Icon name="add" />Add {value ? path : 'group'}
      </button>
    </div>
  );
}
