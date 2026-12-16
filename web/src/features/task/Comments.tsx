// Comments on a task (stored with the task, not posted to a channel) and the comment composer.
import { useState } from 'react';
import type { Comment } from '../../api/types';
import { plural } from '../../lib/text';
import { dayAndTime } from '../../lib/time';
import { toastError } from '../../store/toast';
import { useUserName } from '../auth/session';
import { RichText } from '../channel/RichText';
import { PresenceAvatar } from '../presence/PresenceDot';
import { addComment } from './actions';

export function Comments({ taskKey, items }: { taskKey: string; items: Comment[] }) {
  return (
    <section className="panel">
      <div className="panel-head">
        <h2 className="headline-sm">Comments</h2>
        <span className="label-md text-muted tabular">{plural(items.length, 'comment')}</span>
      </div>
      {items.length > 0 && <div className="comment-list">{items.map((c) => <CommentItem key={c.id} comment={c} />)}</div>}
      <CommentComposer taskKey={taskKey} />
    </section>
  );
}

function CommentItem({ comment: c }: { comment: Comment }) {
  return (
    <article className="message">
      <PresenceAvatar name={c.author} />
      <div className="message-body">
        <div className="message-meta">
          <span className="label-lg">{c.author}</span>
          <time className="label-md text-muted tabular" dateTime={c.created_at}>{dayAndTime(c.created_at)}</time>
        </div>
        <p className="body-md message-text"><RichText text={c.body} /></p>
      </div>
    </article>
  );
}

function CommentComposer({ taskKey }: { taskKey: string }) {
  const canPost = !!useUserName();
  const [body, setBody] = useState('');
  return (
    <form
      className="composer"
      onSubmit={(e) => {
        e.preventDefault();
        const text = body.trim();
        if (text) addComment(taskKey, text).then(() => setBody(''), toastError);
      }}
    >
      <label className="sr-only" htmlFor="ticket-comment-input">Add a comment to {taskKey}</label>
      <textarea
        id="ticket-comment-input" rows={2} disabled={!canPost} value={body} onChange={(e) => setBody(e.target.value)}
        placeholder={canPost ? 'Write a comment...' : 'Sign in to comment'}
      />
      <div className="composer-bar composer-bar-end">
        <button className="btn btn-primary btn-sm" type="submit" disabled={!canPost}>Post comment</button>
      </div>
    </form>
  );
}
