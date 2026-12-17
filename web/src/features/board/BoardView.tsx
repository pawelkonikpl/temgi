// Center pane (board view): board header, filter chips and the columns configured for the board.
// With a sprint in the address only that sprint's tasks are shown.
import { useEffect, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { useAllSprints, useBoards, useMessages, useTasks } from '../../api/queries';
import type { Board, Sprint, Task } from '../../api/types';
import { Icon } from '../../components/Icon';
import { discussedKeys, FILTERS, matchesQuery, type FilterContext } from '../../lib/filters';
import { paths } from '../../lib/routes';
import { plural } from '../../lib/text';
import { toastError } from '../../store/toast';
import { setFilter, useUiStore } from '../../store/ui';
import { useIsAdmin, useUserName } from '../auth/session';
import { SprintHeadText, SprintNotFound, SprintStateButton } from '../sprints/SprintHeader';
import { createTask, moveTask, saveColumns } from './actions';
import { BoardFormDialog } from './BoardFormDialog';
import { ChannelLinkDialog } from './ChannelLinkDialog';
import { Column } from './Column';
import { ColumnsDialog } from './ColumnsDialog';
import { TaskFormDialog } from './TaskFormDialog';

/** `#/boards/<slug>` and `#/boards/<slug>/sprints/<id>`; an unknown board shows the empty state. */
export function BoardRoute() {
  const { slug = null, sprintId = null } = useParams();
  const boards = useBoards();
  const sprints = useAllSprints();
  const board = boards.data?.find((b) => b.slug === slug) ?? null;

  // Sprint counts change as tasks move: refresh them whenever a board or sprint opens.
  const refetchSprints = sprints.refetch;
  useEffect(() => { void refetchSprints(); }, [slug, sprintId, refetchSprints]);

  useEffect(() => {
    if (boards.data) useUiStore.setState({ lastBoard: board?.slug ?? null, lastSprint: board ? sprintId : null });
  }, [boards.data, board, sprintId]);

  if (!boards.data) return null;
  if (!board) return <EmptyBoards hasBoards={boards.data.length > 0} />;
  if (!sprintId) return <BoardView key={board.slug} board={board} sprint={null} />;
  if (!sprints.data) return null; // sprint list still loading
  const sprint = sprints.data.find((s) => s.id === sprintId && s.board === board.slug);
  if (!sprint) return <SprintNotFound board={board.slug} />;
  return <BoardView key={`${board.slug}/${sprint.id}`} board={board} sprint={sprint} />;
}

function EmptyBoards({ hasBoards }: { hasBoards: boolean }) {
  const [creating, setCreating] = useState(false);
  const isAdmin = useIsAdmin();
  let hint = hasBoards ? 'Pick a board on the left.' : 'There are no boards yet.';
  if (!hasBoards && !isAdmin) hint = 'No boards are shared with you yet. Ask an admin for access.';
  return (
    <div className="empty-state">
      <p className="body-md text-muted">{hint}</p>
      {isAdmin && <button className="btn btn-primary" type="button" onClick={() => setCreating(true)}>Create board</button>}
      {creating && <BoardFormDialog onClose={() => setCreating(false)} />}
    </div>
  );
}

type Dialog = { kind: 'task'; status: string | null } | { kind: 'link' } | { kind: 'columns' } | null;

function BoardView({ board, sprint }: { board: Board; sprint: Sprint | null }) {
  const navigate = useNavigate();
  const isAdmin = useIsAdmin();
  const user = useUserName();
  const { filter, query } = useUiStore();
  const tasks = useTasks(board.slug, sprint?.id ?? null).data ?? [];
  const linked = useMessages(board.channel).data ?? [];
  const [dialog, setDialog] = useState<Dialog>(null);
  const close = () => setDialog(null);

  const ctx: FilterContext = { user, discussed: discussedKeys(linked) };
  const filters = FILTERS.filter((f) => f.id !== 'discussed' || board.channel);
  const active = filters.find((f) => f.id === filter) ?? FILTERS[0];
  const visible = tasks.filter((t) => (active ? active.test(t, ctx) : true) && matchesQuery(t, query));
  const open = (key: string) => void navigate(paths.task(key));
  const drop = (key: string, status: string) => {
    const task = tasks.find((t) => t.key === key);
    if (task && task.status !== status) moveTask(board.slug, key, status).catch(toastError);
  };

  return (
    <>
      <div className="board-head">
        {sprint ? <SprintHeadText board={board} sprint={sprint} tasks={tasks} /> : <BoardHeadText board={board} tasks={tasks} />}
        <div className="board-actions">
          {sprint && <SprintStateButton sprint={sprint} />}
          {isAdmin && (
            <button className="btn btn-secondary" type="button" onClick={() => setDialog({ kind: 'link' })}><Icon name="forum" />Link channel</button>
          )}
          <button className="btn btn-secondary" type="button" onClick={() => setDialog({ kind: 'columns' })}><Icon name="view_week" />Configure columns</button>
          <button className="btn btn-primary" type="button" onClick={() => setDialog({ kind: 'task', status: null })}>Create ticket</button>
        </div>
      </div>
      <div className="filters" role="toolbar" aria-label="Filter tickets">
        {filters.map((f) => (
          <button key={f.id} className="chip" type="button" aria-pressed={f === active} onClick={() => setFilter(f.id)}>
            {`${f.label} (${tasks.filter((t) => f.test(t, ctx)).length})`}
          </button>
        ))}
      </div>
      <div className="columns">
        {board.columns.map((col) => (
          <Column
            key={col.key} column={col} tasks={visible.filter((t) => t.status === col.key)}
            channel={board.channel} discussed={ctx.discussed} onOpen={open} onDrop={drop}
            onAdd={(status) => setDialog({ kind: 'task', status })}
          />
        ))}
      </div>
      {dialog?.kind === 'task' && (
        <TaskFormDialog
          board={board} status={dialog.status} onClose={close}
          onSubmit={(task) => createTask({ ...task, ...(sprint ? { sprint: sprint.id } : {}) })}
        />
      )}
      {dialog?.kind === 'link' && <ChannelLinkDialog board={board} onClose={close} />}
      {dialog?.kind === 'columns' && (
        <ColumnsDialog columns={board.columns} onSave={(columns) => saveColumns(board.slug, columns)} onClose={close} />
      )}
    </>
  );
}

function BoardHeadText({ board, tasks }: { board: Board; tasks: Task[] }) {
  return (
    <div className="board-head-text">
      <div className="board-title">
        <h1 className="headline-lg">{board.name}</h1>
        {board.channel && <span className="pill pill-soft">Synced with #{board.channel}</span>}
      </div>
      <p className="body-sm text-muted tabular">{`${plural(tasks.length, 'ticket')} · ${board.columns.length} columns`}</p>
    </div>
  );
}
