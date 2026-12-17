// Top application bar: brand, crumb of the open view, ticket search (⌘K / Ctrl+K), the signed-in
// user's name with a sign-out button, and their avatar with a presence dot (opens the status menu).
// Admins also get a link to Board settings.
import { useEffect, useRef } from 'react';
import { Link } from 'react-router';
import { useBoards } from '../../api/queries';
import type { Board, CurrentUser } from '../../api/types';
import { BrandMark } from '../../components/BrandMark';
import { Icon } from '../../components/Icon';
import { paths, useCurrentView, type View } from '../../lib/routes';
import { toastError } from '../../store/toast';
import { setQuery, useUiStore } from '../../store/ui';
import { logout } from '../auth/session';
import { PresenceAvatar, PresenceDot } from '../presence/PresenceDot';
import { StatusMenu, type StatusMenuHandle } from '../presence/StatusMenu';

export function Topbar({ me }: { me: CurrentUser }) {
  const view = useCurrentView();
  const boards = useBoards().data ?? [];
  const query = useUiStore((s) => s.query);
  const search = useRef<HTMLInputElement>(null);
  const statusMenu = useRef<StatusMenuHandle>(null);
  const name = me.name.trim();

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); search.current?.focus(); }
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);

  return (
    <>
      <div className="topbar-left">
        <div className="brand">
          <div className="brand-mark"><BrandMark /></div>
          <span className="headline-sm">Temgi</span>
        </div>
        <span className="crumb-sep" aria-hidden="true">/</span>
        <span className="label-lg crumb">{crumbText(view, boards)}</span>
      </div>
      <div className="search">
        <span className="msym" aria-hidden="true">search</span>
        <input
          ref={search} type="search" placeholder="Search tickets on this board..." aria-label="Search tickets"
          value={query} disabled={view.kind !== 'board'} onChange={(e) => setQuery(e.target.value)}
        />
        <kbd>⌘K</kbd>
      </div>
      <div className="topbar-right">
        {me.is_admin && (
          <Link
            className="icon-btn" to={paths.boardSettings} title="Board settings" aria-label="Board settings"
            aria-current={view.kind === 'admin' ? 'page' : undefined}
          >
            <Icon name="admin_panel_settings" />
          </Link>
        )}
        <div className="user-pill">
          <span className="pill-dot">{name && <PresenceDot name={name} />}</span>
          <span className="user-name">{name}</span>
          <button
            className="logout-btn" type="button" title="Sign out" aria-label="Sign out"
            onClick={() => { logout().catch(toastError); }}
          >
            <Icon name="logout" />
          </button>
        </div>
        <button
          className="avatar-btn" type="button" disabled={!name} title="Set your status" aria-label="Set your status"
          onClick={(e) => statusMenu.current?.open(e.currentTarget)}
        >
          <PresenceAvatar name={name || '?'} />
        </button>
      </div>
      <StatusMenu ref={statusMenu} />
    </>
  );
}

function crumbText(view: View, boards: Board[]): string {
  switch (view.kind) {
    case 'task': return view.taskKey;
    case 'channel':
    case 'call': return `#${view.channel}`;
    case 'board': return boards.find((b) => b.slug === view.board)?.name ?? 'No board';
    case 'admin': return 'Board settings';
    case 'none': return 'No board';
  }
}
