// Message composer from the mockup: rounded box, textarea, bottom bar with Send.
// Enter sends, Shift+Enter adds a new line.
import { useRef, useState } from 'react';
import { Icon } from '../../components/Icon';
import { toastError } from '../../store/toast';
import { useUserName } from '../auth/session';
import { postMessage } from './actions';

export function Composer({ channel }: { channel: string }) {
  const user = useUserName();
  const canPost = !!user;
  const [body, setBody] = useState('');
  const form = useRef<HTMLFormElement>(null);
  return (
    <div className="composer-wrap">
      <form
        ref={form} className="composer"
        onSubmit={(e) => {
          e.preventDefault();
          const text = body.trim();
          if (text) postMessage(channel, text).then(() => setBody(''), toastError);
        }}
      >
        <label className="sr-only" htmlFor="channel-composer">Message #{channel}</label>
        <textarea
          id="channel-composer" rows={2} disabled={!canPost} value={body} onChange={(e) => setBody(e.target.value)}
          placeholder={canPost ? `Message #${channel}` : 'Sign in to post'}
          onKeyDown={(e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); form.current?.requestSubmit(); } }}
        />
        <div className="composer-bar">
          <span className="label-md text-muted">{canPost ? `Posting as ${user}` : ''}</span>
          <button className="btn btn-primary btn-sm" type="submit" disabled={!canPost}><Icon name="send" />Send</button>
        </div>
      </form>
    </div>
  );
}
