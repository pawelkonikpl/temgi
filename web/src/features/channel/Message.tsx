// One chat message, with clickable task keys and inline previews of known tasks (mockup "card-action").
import { useNavigate } from 'react-router';
import type { Message as ChatMessage, Task } from '../../api/types';
import { Icon } from '../../components/Icon';
import { paths } from '../../lib/routes';
import { plural, taskKeys } from '../../lib/text';
import { clockTime } from '../../lib/time';
import { PresenceAvatar } from '../presence/PresenceDot';
import { RichText } from './RichText';

interface MessageProps {
  message: ChatMessage;
  replyCount: number;
  /** Tasks of the linked board by key; mentioned ones get a preview card. */
  tasks: Map<string, Task>;
}

export function Message({ message: m, replyCount, tasks }: MessageProps) {
  const previews = taskKeys(m.body).map((k) => tasks.get(k)).filter((t): t is Task => !!t);
  return (
    <article className="message">
      <PresenceAvatar name={m.author} />
      <div className="message-body">
        <div className="message-meta">
          <span className="label-lg">{m.author}</span>
          <time className="label-md text-muted tabular" dateTime={m.created_at}>{clockTime(m.created_at)}</time>
        </div>
        <p className="body-md message-text"><RichText text={m.body} /></p>
        {previews.map((t) => <TicketPreview key={t.key} task={t} />)}
        {replyCount > 0 && (
          <div className="message-actions">
            <span className="chip chip-static"><Icon name="forum" />{plural(replyCount, 'reply', 'replies')} in thread</span>
          </div>
        )}
      </div>
    </article>
  );
}

function TicketPreview({ task }: { task: Task }) {
  const navigate = useNavigate();
  return (
    <article className="ticket-preview">
      <header>
        <div>
          <span className="mono-sm text-secondary">{task.key}</span>
          <h3 className="label-lg truncate">{task.title}</h3>
        </div>
        <span className="pill pill-outline">{task.status_name}</span>
      </header>
      <footer>
        <span className="label-md text-muted">{task.assignee ? `Assigned to ${task.assignee}` : 'Unassigned'}</span>
        <button className="link-btn" type="button" onClick={() => void navigate(paths.task(task.key))}>Open ticket</button>
      </footer>
    </article>
  );
}
