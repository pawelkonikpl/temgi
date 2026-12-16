// Center pane (task view), after the "Ticket Detail View" mockup: action bar, title,
// description with acceptance criteria, linked work, transcripts, comments and the Details card.
import { useState } from 'react';
import { Link, useParams } from 'react-router';
import { isApiError } from '../../api/client';
import { useBoards, useTaskContext } from '../../api/queries';
import type { Board, Task, Thread } from '../../api/types';
import { Icon } from '../../components/Icon';
import { absoluteUrl, paths } from '../../lib/routes';
import { plural } from '../../lib/text';
import { shortDate, timeAgo } from '../../lib/time';
import { toast } from '../../store/toast';
import { Comments } from './Comments';
import { Criteria } from './Criteria';
import { DetailsCard } from './DetailsCard';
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
      <ActionBar task={task} board={board} />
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

function ActionBar({ task, board }: { task: Task; board: Board | undefined }) {
  const [copied, setCopied] = useState(false);
  const copyLink = async () => {
    const url = absoluteUrl(paths.task(task.key));
    try {
      await navigator.clipboard.writeText(url);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      toast(`Copy this link: ${url}`);
    }
  };
  return (
    <div className="ticket-bar">
      <div className="ticket-bar-left">
        <Link className="back-link" to={paths.board(task.board)}>
          <Icon name="arrow_back" /><span className="label-lg">{board?.name ?? task.board} board</span>
        </Link>
        <span className="crumb-sep" aria-hidden="true">/</span>
        <span className="mono-sm text-secondary key-chip">{task.key}</span>
        <span className="pill pill-soft">{task.status_name}</span>
      </div>
      <div className="board-actions">
        <button className="btn btn-secondary" type="button" onClick={() => void copyLink()}>{copied ? 'Link copied' : 'Copy link'}</button>
        {board?.channel && (
          <Link className="btn btn-blue" to={paths.call(board.channel)}><Icon name="headset_mic" />Start huddle</Link>
        )}
      </div>
    </div>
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
                  <Icon name="chat_bubble_outline" className="text-muted" />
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
