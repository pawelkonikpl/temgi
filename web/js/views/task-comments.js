// Comments on a task (stored with the task, not posted to a channel) and the comment composer.
import { h, initials } from '../dom.js';
import { addComment } from '../actions.js';
import { linkTaskKeys } from './message.js';
import { dayAndTime } from '../time.js';
import { toast } from '../toast.js';

export function comments(items, s) {
  return h('section', { class: 'panel' },
    h('div', { class: 'panel-head' },
      h('h2', { class: 'headline-sm' }, 'Comments'),
      h('span', { class: 'label-md text-muted tabular' }, `${items.length} ${items.length === 1 ? 'comment' : 'comments'}`)),
    items.length > 0 && h('div', { class: 'comment-list' }, items.map(comment)),
    composer(s));
}

function comment(c) {
  return h('article', { class: 'message' },
    h('span', { class: 'avatar sz-32', title: c.author }, initials(c.author)),
    h('div', { class: 'message-body' },
      h('div', { class: 'message-meta' },
        h('span', { class: 'label-lg' }, c.author),
        h('time', { class: 'label-md text-muted tabular', datetime: c.created_at }, dayAndTime(c.created_at))),
      h('p', { class: 'body-md message-text' }, linkTaskKeys(c.body))));
}

function composer(s) {
  const canPost = !!s.user;
  const input = h('textarea', {
    id: 'ticket-comment-input', rows: 2, disabled: !canPost,
    placeholder: canPost ? 'Write a comment...' : 'Type your name at the top to comment',
  });
  const form = h('form', {
    class: 'composer',
    onsubmit: async (e) => {
      e.preventDefault();
      const body = input.value.trim();
      if (!body) return;
      try {
        await addComment(body);
      } catch (err) {
        toast(err.message, { error: true });
      }
    },
  },
  h('label', { class: 'sr-only', for: 'ticket-comment-input' }, `Add a comment to ${s.taskKey}`),
  input,
  h('div', { class: 'composer-bar composer-bar-end' },
    h('button', { class: 'btn btn-primary btn-sm', type: 'submit', disabled: !canPost }, 'Post comment')));
  return form;
}
