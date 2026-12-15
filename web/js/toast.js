import { h } from './dom.js';

let current = null;

/** Shows a short message at the bottom of the screen. */
export function toast(message, { error = false } = {}) {
  current?.remove();
  current = h('div', { class: `toast${error ? ' error' : ''}`, role: 'status' }, message);
  document.body.append(current);
  const el = current;
  setTimeout(() => el.remove(), 4000);
}
