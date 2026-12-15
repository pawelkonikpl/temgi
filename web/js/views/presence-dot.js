// Presence dots next to avatars. Dots repaint themselves whenever presence changes,
// so views that render avatars do not need to re-render.
import { h, initials } from '../dom.js';
import { presenceOf } from '../presence/actions.js';
import { subscribe } from '../store.js';

export const STATUS_LABELS = { online: 'Online', huddle: 'In huddle', focus: 'In focus', away: 'Away' };

/** A dot for `name`: colored by status while they are online, hidden while offline. */
export function presenceDot(name) {
  const dot = h('span', { class: 'presence-dot', 'data-presence-name': name });
  paint(dot);
  return dot;
}

/** Initials avatar with a presence dot in its corner. */
export function presenceAvatar(name, size = 'sz-32') {
  return h('span', { class: 'avatar-wrap' },
    h('span', { class: `avatar ${size}`, title: name, 'aria-hidden': 'true' }, initials(name)),
    presenceDot(name));
}

/** Repaints every dot on the page when the presence list changes. */
export function registerPresenceDots() {
  subscribe(['presence'], () => {
    for (const dot of document.querySelectorAll('.presence-dot[data-presence-name]')) paint(dot);
  });
}

function paint(dot) {
  const user = presenceOf(dot.dataset.presenceName);
  dot.dataset.status = user?.status ?? 'offline';
  dot.title = user ? STATUS_LABELS[user.status] : '';
  dot.setAttribute('role', user ? 'img' : 'presentation');
  dot.setAttribute('aria-label', user ? STATUS_LABELS[user.status] : '');
}
