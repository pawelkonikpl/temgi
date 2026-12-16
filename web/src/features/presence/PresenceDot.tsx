// Presence dot next to an avatar: colored by status while the person is online, hidden while offline.
import { initials } from '../../lib/text';
import { STATUS_LABELS, usePresenceOf } from '../../store/presence';

export function PresenceDot({ name }: { name: string }) {
  const user = usePresenceOf(name);
  const label = user ? STATUS_LABELS[user.status] : '';
  return (
    <span
      className="presence-dot"
      data-presence-name={name}
      data-status={user?.status ?? 'offline'}
      title={label}
      role={user ? 'img' : 'presentation'}
      aria-label={label}
    />
  );
}

/** Initials avatar with a presence dot in its corner. */
export function PresenceAvatar({ name, size = 'sz-32' }: { name: string; size?: string }) {
  return (
    <span className="avatar-wrap">
      <span className={`avatar ${size}`} title={name} aria-hidden="true">{initials(name)}</span>
      <PresenceDot name={name} />
    </span>
  );
}
