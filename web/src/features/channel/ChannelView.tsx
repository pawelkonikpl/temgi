// Center pane (channel view), after the "Team Chat" mockup screen: header, linked-board banner,
// day-separated message stream with ticket previews, and the composer.
import { Fragment, useLayoutEffect, useRef } from 'react';
import { Link, useParams } from 'react-router';
import { useActiveCalls, useBoards, useChannels, useMessages, useTasks } from '../../api/queries';
import type { Board, Message as ChatMessage, Task } from '../../api/types';
import { Icon } from '../../components/Icon';
import { paths } from '../../lib/routes';
import { taskKeys } from '../../lib/text';
import { Composer } from './Composer';
import { Message } from './Message';

export function ChannelRoute() {
  const { name = '' } = useParams();
  const channels = useChannels().data;
  if (!channels) return null;
  if (!channels.some((c) => c.name === name)) {
    return <div className="empty-state"><p className="body-md text-muted">Channel #{name} not found.</p></div>;
  }
  return <ChannelView key={name} channel={name} />;
}

function ChannelView({ channel }: { channel: string }) {
  const board = useBoards().data?.find((b) => b.channel === channel) ?? null;
  const messagesData = useMessages(channel).data;
  const tasksData = useTasks(board?.slug ?? null).data;
  const messages = messagesData ?? [];
  const boardTasks = tasksData ?? [];
  const tasks = new Map(boardTasks.map((t) => [t.key, t]));
  const roots = messages.filter((m) => !m.parent_id);
  const stream = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    if (stream.current) stream.current.scrollTop = stream.current.scrollHeight;
  }, [messagesData, tasksData]);

  return (
    <div className="chat">
      <div className="chat-head">
        <div className="chat-head-title">
          <span className="avatar sz-32 hash-avatar" aria-hidden="true">#</span>
          <div>
            <div className="board-title">
              <h1 className="headline-md">#{channel}</h1>
              <span className="pill pill-soft">Channel</span>
            </div>
            <p className="body-sm text-muted tabular">{`${messages.length} messages · ${roots.length} threads`}</p>
          </div>
        </div>
        <div className="chat-head-actions">
          {board && <Link className="btn btn-secondary" to={paths.board(board.slug)}>Open board</Link>}
          <HuddleAction channel={channel} />
        </div>
      </div>
      <Banner board={board} roots={roots} tasks={tasks} />
      <div ref={stream} className="chat-stream"><Stream roots={roots} replies={countReplies(messages)} tasks={tasks} /></div>
      <Composer channel={channel} />
    </div>
  );
}

/** "Huddle live · N in room" and Start/Join huddle. */
function HuddleAction({ channel }: { channel: string }) {
  const size = useActiveCalls().data?.find((c) => c.channel === channel)?.participants ?? 0;
  return (
    <span className="call-channel-action">
      {size > 0 && (
        <span className="pill pill-outline label-md call-live-pill tabular">
          <span className="status-dot" aria-hidden="true" />{`Huddle live · ${size} in room`}
        </span>
      )}
      <Link className="btn btn-blue" to={paths.call(channel)}><Icon name="headset_mic" />{size > 0 ? 'Join huddle' : 'Start huddle'}</Link>
    </span>
  );
}

/** "Active on <board>: TEM-1 · TEM-2" for tasks of the linked board mentioned in this channel. */
function Banner({ board, roots, tasks }: { board: Board | null; roots: ChatMessage[]; tasks: Map<string, Task> }) {
  const keys = [...new Set(roots.flatMap((m) => taskKeys(m.body)))].filter((k) => tasks.has(k));
  if (!board || keys.length === 0) return null;
  return (
    <div className="chat-banner">
      <div className="chat-banner-keys">
        <span className="msym text-secondary" aria-hidden="true">link</span>
        <span className="label-md">Active on {board.name}:</span>
        {keys.map((k, i) => (
          <Fragment key={k}>
            {i > 0 && <span className="label-md text-muted">·</span>}
            <span className="mono-sm text-secondary">{k}</span>
          </Fragment>
        ))}
      </div>
      <span className="label-sm text-muted">Synced with {board.name}</span>
    </div>
  );
}

function Stream({ roots, replies, tasks }: { roots: ChatMessage[]; replies: Map<string, number>; tasks: Map<string, Task> }) {
  if (roots.length === 0) return <p className="body-md text-muted">No messages yet. Say hi.</p>;
  const dayOf = (m: ChatMessage | undefined) => (m ? new Date(m.created_at).toDateString() : null);
  return roots.map((m, i) => {
    const divider = dayOf(m) !== dayOf(roots[i - 1]) ? <DayDivider iso={m.created_at} /> : null;
    return (
      <Fragment key={m.id}>
        {divider}
        <Message message={m} replyCount={replies.get(m.id) ?? 0} tasks={tasks} />
      </Fragment>
    );
  });
}

function DayDivider({ iso }: { iso: string }) {
  const d = new Date(iso);
  const date = d.toLocaleDateString([], { month: 'short', day: 'numeric' });
  const label = d.toDateString() === new Date().toDateString()
    ? `Today · ${date}`
    : `${d.toLocaleDateString([], { weekday: 'long' })} · ${date}`;
  return <div className="day-divider"><span className="label-sm text-muted">{label}</span></div>;
}

function countReplies(messages: ChatMessage[]): Map<string, number> {
  const counts = new Map<string, number>();
  for (const m of messages) {
    if (m.parent_id) counts.set(m.parent_id, (counts.get(m.parent_id) ?? 0) + 1);
  }
  return counts;
}
