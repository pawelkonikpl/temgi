// Board settings (#/admin/boards), admins only: every board with who may open it, and the form
// that edits the selected one. New boards come from the "New board" dialog.
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import type { AdminBoard, CurrentUser } from '../../api/types';
import { Icon } from '../../components/Icon';
import { BoardFormDialog } from '../board/BoardFormDialog';
import { BoardAccessForm } from './BoardAccessForm';

export function BoardSettingsRoute({ me }: { me: CurrentUser }) {
  if (!me.is_admin) {
    return (
      <div className="empty-state">
        <Icon name="lock" />
        <p className="body-md text-muted">Board settings are for admins. Ask an admin for access to a board.</p>
      </div>
    );
  }
  return <BoardSettings />;
}

function BoardSettings() {
  const boards = useQuery({ queryKey: keys.adminBoards, queryFn: api.adminBoards });
  const [picked, setPicked] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const list = boards.data ?? [];
  const selected = list.find((b) => b.slug === picked) ?? list[0];

  return (
    <>
      <div className="board-head">
        <div className="board-head-text">
          <h1 className="headline-lg">Board settings</h1>
          <p className="body-md text-muted">Name boards and choose which Keycloak groups and people can open each one.</p>
        </div>
        <div className="board-actions">
          <button className="btn btn-primary" type="button" onClick={() => setCreating(true)}>
            <Icon name="add" />New board
          </button>
        </div>
      </div>
      {!boards.data && <p className="body-md text-muted">Loading boards…</p>}
      {boards.data && (
        <div className="settings-layout">
          <ul className="settings-boards" aria-label="Boards">
            {list.map((b) => (
              <li key={b.id}>
                <button
                  type="button" className="settings-board" aria-current={b.slug === selected?.slug ? 'true' : undefined}
                  onClick={() => setPicked(b.slug)}
                >
                  <span className="label-lg truncate">{b.name}</span>
                  <AccessBadge board={b} />
                </button>
              </li>
            ))}
          </ul>
          {selected && <BoardAccessForm key={selected.slug} board={selected} />}
        </div>
      )}
      {creating && <BoardFormDialog onClose={() => { setCreating(false); void boards.refetch(); }} stay />}
    </>
  );
}

function AccessBadge({ board }: { board: AdminBoard }) {
  if (board.access === 'everyone') return <span className="pill pill-soft">Everyone</span>;
  const n = board.rules.length;
  return (
    <span className="pill pill-outline">
      <Icon name="lock" />{n === 0 ? 'Admins only' : `${n} ${n === 1 ? 'rule' : 'rules'}`}
    </span>
  );
}
