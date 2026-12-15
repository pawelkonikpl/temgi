// "Squad online" at the bottom of the left rail: everyone online with their status and description.
import { h } from '../dom.js';
import { presenceAvatar, STATUS_LABELS } from './presence-dot.js';

export function squadOnline(s) {
  const me = s.user.trim();
  return h('section', { class: 'nav-section squad', 'aria-label': 'Squad online' },
    h('div', { class: 'nav-head' }, h('h2', {}, 'Squad online')),
    s.presence.length === 0
      ? h('p', { class: 'nav-empty' }, me ? 'Connecting…' : 'Nobody online yet')
      : h('ul', { class: 'squad-list' }, s.presence.map((u) => member(u, u.name === me))));
}

function member(user, isMe) {
  const note = user.status === 'huddle' ? STATUS_LABELS.huddle : user.text;
  return h('li', { class: 'squad-member' },
    presenceAvatar(user.name, 'sz-24'),
    h('span', { class: 'squad-name' },
      h('span', { class: 'body-sm truncate' }, user.name, isMe && h('span', { class: 'text-muted' }, ' (you)')),
      note && h('span', { class: 'label-md text-muted truncate', title: note }, note)));
}
