// "Squad online" at the bottom of the left rail: everyone online with their status and description.
import type { PresenceUser } from '../../api/types';
import { STATUS_LABELS, usePresenceStore } from '../../store/presence';
import { PresenceAvatar } from './PresenceDot';

export function SquadOnline({ myId }: { myId: string }) {
  const users = usePresenceStore((s) => s.users);
  return (
    <section className="nav-section squad" aria-label="Squad online">
      <div className="nav-head"><h2>Squad online</h2></div>
      {users.length === 0
        ? <p className="nav-empty">Connecting…</p>
        : <ul className="squad-list">{users.map((u) => <Member key={u.id} user={u} isMe={u.id === myId} />)}</ul>}
    </section>
  );
}

function Member({ user, isMe }: { user: PresenceUser; isMe: boolean }) {
  const note = user.status === 'huddle' ? STATUS_LABELS.huddle : user.text;
  return (
    <li className="squad-member">
      <PresenceAvatar name={user.name} size="sz-24" />
      <span className="squad-name">
        <span className="body-sm truncate">{user.name}{isMe && <span className="text-muted"> (you)</span>}</span>
        {note && <span className="label-md text-muted truncate" title={note}>{note}</span>}
      </span>
    </li>
  );
}
