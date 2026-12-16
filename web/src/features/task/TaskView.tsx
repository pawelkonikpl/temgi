// Center pane (task view), after the "Ticket Detail View" mockup: ticket bar, title,
// description with acceptance criteria, linked work, transcripts, comments and the Details card.
import { Link, useParams } from 'react-router';
import { isApiError } from '../../api/client';
import { useBoards, useTaskContext } from '../../api/queries';
import type { Board, Task, Thread } from '../../api/types';
import { Icon } from '../../components/Icon';
import { paths } from '../../lib/routes';
import { plural } from '../../lib/text';
import { shortDate, timeAgo } from '../../lib/time';
import { Comments } from './Comments';
import { Criteria } from './Criteria';
import { DetailsCard } from './DetailsCard';
import { TicketBar } from './TicketBar';
import { TranscriptsPanel } from './TranscriptsPanel';

export function TaskRoute() {
  const { key = '' } = useParams();
  return <TaskView key={key} taskKey={key} />;
}

function TaskView({ taskKey }: { taskKey: string }) {
  const context = useTaskContext(taskKey);
  const boards = useBoards().data ?? [];
  if (isApiError(context.error, 404)) {
    return <div className="empty-state"><p className="body-md text-muted">Ticket {taskKey} not found.</p></div>;
  }
  if (!context.data) return <p className="body-md text-muted">Loading {taskKey}…</p>;
  const { task, criteria, threads, transcripts, comments } = context.data;
  const board = boards.find((b) => b.slug === task.board);
  return (
    <>
      <TicketBar task={task} board={board} />
      <div className="ticket-layout">
        <div className="ticket-main">
          <TitleBlock task={task} board={board} />
          <section className="panel">
            <h2 className="headline-sm">Description</h2>
            {task.description.trim()
              ? <p className="body-md ticket-description">{task.description}</p>
              : <p className="body-md text-muted">No description.</p>}
            <Criteria taskKey={task.key} items={criteria} />
          </section>
          <LinkedWork threads={threads} />
          <TranscriptsPanel taskKey={task.key} pinned={transcripts} channel={board?.channel ?? null} />
          <Comments taskKey={task.key} items={comments} />
        </div>
        <DetailsCard task={task} board={board} />
      </div>
    </>
  );
}

function TitleBlock({ task, board }: { task: Task; board: Board | undefined }) {
  const parts = [`Opened ${shortDate(task.created_at)}`, `Updated ${timeAgo(task.updated_at)}`];
  if (board?.channel) parts.push(`Linked to #${board.channel}`);
  return (
    <div className="ticket-title">
      <h1 className="headline-lg">{task.title}</h1>
      <p className="body-sm text-muted">{parts.join(' · ')}</p>
    </div>
  );
}

/** Pinned chat threads; PRs are not tracked by the backend, so they are not shown. */
function LinkedWork({ threads }: { threads: Thread[] }) {
  return (
    <section className="panel">
      <div className="panel-head">
        <h2 className="headline-sm">Linked work</h2>
        <span className="label-md text-muted">{plural(threads.length, 'item')}</span>
      </div>
      {threads.length === 0
        ? <p className="body-sm text-muted">No chat threads are pinned to this ticket yet.</p>
        : (
          <div className="linked-grid">
            {threads.map((t) => (
              <Link key={t.root.id} className="linked-item" to={paths.channel(t.channel)}>
                <div className="linked-item-main">
                  <Icon name="chat_bubble_outline" className="text-secondary" />
                  <div>
                    <p className="label-lg truncate">#{t.channel}</p>
                    <p className="label-md text-muted truncate">{t.root.author}: {t.root.body}</p>
                    <p className="label-md text-muted tabular">{plural(t.replies.length, 'thread reply', 'thread replies')}</p>
                  </div>
                </div>
                <span className="label-md text-secondary">Open</span>
              </Link>
            ))}
          </div>
        )}
    </section>
  );
}
