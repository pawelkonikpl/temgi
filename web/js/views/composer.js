// Message composer from the mockup: rounded box, textarea, bottom bar with Send.
// Enter sends, Shift+Enter adds a new line.
import { h, icon } from '../dom.js';
import { postMessage } from '../actions.js';
import { toast } from '../toast.js';

export function composer(s) {
  const canPost = !!s.user;
  const input = h('textarea', {
    id: 'channel-composer', rows: 2, disabled: !canPost,
    placeholder: canPost ? `Message #${s.channel}` : 'Type your name at the top to post',
    onkeydown: (e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); form.requestSubmit(); } },
  });
  const form = h('form', { class: 'composer', onsubmit: send },
    h('label', { class: 'sr-only', for: 'channel-composer' }, `Message #${s.channel}`),
    input,
    h('div', { class: 'composer-bar' },
      h('span', { class: 'label-md text-muted' }, canPost ? `Posting as ${s.user}` : ''),
      h('button', { class: 'btn btn-primary btn-sm', type: 'submit', disabled: !canPost }, icon('send'), 'Send')));

  async function send(e) {
    e.preventDefault();
    const body = input.value.trim();
    if (!body) return;
    try {
      await postMessage(body);
    } catch (err) {
      toast(err.message, { error: true });
    }
  }

  return h('div', { class: 'composer-wrap' }, form);
}
