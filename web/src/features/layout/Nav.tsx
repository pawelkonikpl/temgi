// Left rail: "My tickets" quick view, active huddles, channels, boards, sprints and who is online.
import { useState, type ReactNode } from 'react';
import { Link } from 'react-router';
import { useActiveCalls, useAllSprints, useBoards, useChannels, useTasks } from '../../api/queries';
import type { CurrentUser } from '../../api/types';
import { Icon, IconWithFallback } from '../../components/Icon';
import { paths, useCurrentView } from '../../lib/routes';
import { setFilter, useUiStore } from '../../store/ui';
import { BoardFormDialog } from '../board/BoardFormDialog';
import { ChannelFormDialog } from '../channel/ChannelFormDialog';
import { SquadOnline } from '../presence/SquadOnline';
import { SprintFormDialog } from '../sprints/SprintFormDialog';
import { SprintNav } from '../sprints/SprintNav';

type OpenDialog = 'channel' | 'board' | 'sprint' | null;

export function Nav({ me }: { me: CurrentUser }) {
  const view = useCurrentView();
  const boards = useBoards().data ?? [];
  const channels = useChannels().data ?? [];
  const sprints = useAllSprints().data ?? [];
  const activeCalls = useActiveCalls().data ?? [];
  const { filter, lastBoard, lastSprint } = useUiStore();
  const tasks = useTasks(lastBoard, lastSprint).data ?? [];
  const [dialog, setDialog] = useState<OpenDialog>(null);
  const close = () => setDialog(null);

  const onBoard = view.kind === 'board';
  const mineOpen = onBoard && filter === 'mine';
  const mine = tasks.filter((t) => me.name && t.assignee === me.name).length;
  const firstHuddle = activeCalls[0]?.channel;

  return (
    <>
      <nav className="nav-section" aria-label="Workspace views">
        <Link
          className="nav-item" to={lastBoard ? paths.board(lastBoard) : '/'}
          aria-current={mineOpen ? 'page' : undefined} onClick={() => setFilter(mineOpen ? 'all' : 'mine')}
        >
          <span className="nav-item-main"><Icon name="assignment_ind" /><span className="label-lg">My tickets</span></span>
          <span className="label-sm text-muted tabular">{mine}</span>
        </Link>
        <NavLink
          to={firstHuddle ? paths.channel(firstHuddle) : null} current={view.kind === 'call'}
          title={firstHuddle ? undefined : 'No huddle is live right now'}
        >
          <span className="nav-item-main"><Icon name="headset_mic" /><span className="label-lg">Active huddles</span></span>
          <span className="label-sm text-muted tabular">{activeCalls.length}</span>
        </NavLink>
      </nav>
      <NavSection title="Channels" addLabel="Add channel" onAdd={() => setDialog('channel')} emptyText="No channels yet">
        {channels.map((c) => (
          <NavLink key={c.id} to={paths.channel(c.name)} current={view.kind === 'channel' && view.channel === c.name}>
            <span className="nav-item-main"><span className="hash">#</span><span className="label-lg truncate">{c.name}</span></span>
          </NavLink>
        ))}
      </NavSection>
      <NavSection
        title="Boards" addLabel="Add board" onAdd={me.is_admin ? () => setDialog('board') : undefined}
        emptyText="No boards yet"
      >
        {boards.map((b) => (
          <NavLink key={b.id} to={paths.board(b.slug)} current={onBoard && view.board === b.slug && !view.sprint}>
            <span className="nav-item-main">
              <Icon name={b.slug === lastBoard ? 'view_kanban' : 'schedule'} className="board-icon" />
              <span className="label-lg truncate">{b.name}</span>
            </span>
          </NavLink>
        ))}
      </NavSection>
      {boards.length > 0 && (
        <NavSection title="Sprints" addLabel="Add sprint" onAdd={() => setDialog('sprint')}>
          <SprintNav boards={boards} sprints={sprints} openSprint={onBoard ? view.sprint : null} />
        </NavSection>
      )}
      <SquadOnline myId={me.id} />
      {dialog === 'channel' && <ChannelFormDialog onClose={close} />}
      {dialog === 'board' && <BoardFormDialog onClose={close} />}
      {dialog === 'sprint' && <SprintFormDialog board={lastBoard} onClose={close} />}
    </>
  );
}

interface NavLinkProps {
  /** Route to open; null renders an inert item. */
  to: string | null;
  current: boolean;
  title?: string;
  children: ReactNode;
}

function NavLink({ to, current, title, children }: NavLinkProps) {
  const ariaCurrent = current ? 'page' : undefined;
  if (to === null) return <a className="nav-item" aria-current={ariaCurrent} title={title}>{children}</a>;
  return <Link className="nav-item" to={to} aria-current={ariaCurrent} title={title}>{children}</Link>;
}

interface NavSectionProps {
  title: string;
  addLabel: string;
  /** Omit to hide the add button (e.g. boards, which only admins create). */
  onAdd?: () => void;
  /** Shown instead of the children when there are none; omit when the children render their own. */
  emptyText?: string;
  children: ReactNode;
}

function NavSection({ title, addLabel, onAdd, emptyText, children }: NavSectionProps) {
  const empty = emptyText !== undefined && Array.isArray(children) && children.length === 0;
  return (
    <section className="nav-section">
      <div className="nav-head">
        <h2>{title}</h2>
        {onAdd && (
          <button className="icon-btn" type="button" aria-label={addLabel} title={addLabel} onClick={onAdd}>
            <IconWithFallback name="add" fallback="+" />
          </button>
        )}
      </div>
      {empty ? <p className="nav-empty">{emptyText}</p> : children}
    </section>
  );
}
