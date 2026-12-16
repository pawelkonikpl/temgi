// Top bar of the task view: back to the board, the key, the status pill, Copy link and the
// huddle button of the board's linked channel ("Join huddle" while one is live there).
import { useState } from 'react';
import { Link } from 'react-router';
import { useActiveCalls } from '../../api/queries';
import type { Board, Task } from '../../api/types';
import { Icon } from '../../components/Icon';
import { absoluteUrl, paths } from '../../lib/routes';
import { toast } from '../../store/toast';

const COPIED_MS = 2000;

export function TicketBar({ task, board }: { task: Task; board: Board | undefined }) {
  return (
    <div className="ticket-bar">
      <div className="ticket-bar-left">
        <Link className="back-link" to={paths.board(task.board)}>
          <Icon name="arrow_back" /><span className="label-lg">{backLabel(board?.name ?? task.board)}</span>
        </Link>
        <span className="crumb-sep" aria-hidden="true">/</span>
        <span className="mono-sm key-chip">{task.key}</span>
        <span className="pill pill-status">{task.status_name}</span>
      </div>
      <div className="ticket-bar-actions">
        <CopyLinkButton taskKey={task.key} />
        {board?.channel && <HuddleButton channel={board.channel} />}
      </div>
    </div>
  );
}

/** "Sprint 31" → "Sprint 31 board"; a name that already ends in "board" is kept as it is. */
export function backLabel(boardName: string): string {
  return /\bboard$/i.test(boardName.trim()) ? boardName : `${boardName} board`;
}

function CopyLinkButton({ taskKey }: { taskKey: string }) {
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    const url = absoluteUrl(paths.task(taskKey));
    try {
      await navigator.clipboard.writeText(url);
      setCopied(true);
      setTimeout(() => setCopied(false), COPIED_MS);
    } catch {
      toast(`Copy this link: ${url}`);
    }
  };
  return <button className="btn btn-secondary" type="button" onClick={() => void copy()}>{copied ? 'Link copied' : 'Copy link'}</button>;
}

function HuddleButton({ channel }: { channel: string }) {
  const live = useActiveCalls().data?.find((c) => c.channel === channel && c.participants > 0);
  return (
    <Link className="btn btn-primary btn-huddle" to={paths.call(channel)} title={`Huddle in #${channel}`}>
      <Icon name="headset_mic" />
      {live ? `Join huddle · ${live.participants}` : 'Start huddle'}
    </Link>
  );
}
