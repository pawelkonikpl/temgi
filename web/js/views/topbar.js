// Top application bar: brand, active board crumb, ticket search (⌘K / Ctrl+K), the signed-in
// user's name with a sign-out button, and their avatar with a presence dot (opens the status menu).
import { h, icon, mount } from '../dom.js';
import { logout } from '../auth.js';
import { activeBoard, set, subscribe } from '../store.js';
import { toast } from '../toast.js';
import { presenceAvatar, presenceDot } from './presence-dot.js';
import { statusMenu } from './status-menu.js';

export function renderTopbar(root) {
  const search = h('input', {
    type: 'search', placeholder: 'Search tickets on this board...', 'aria-label': 'Search tickets',
    oninput: (e) => set({ query: e.target.value }),
  });
  const { menu, open } = statusMenu();
  const avatar = h('button', { class: 'avatar-btn', type: 'button', onclick: () => open(avatar) });
  const pillDot = h('span', { class: 'pill-dot' });
  const name = h('span', { class: 'user-name' });
  const signOut = h('button', {
    class: 'logout-btn', type: 'button', title: 'Sign out', 'aria-label': 'Sign out',
    onclick: () => logout().catch((err) => toast(err.message, { error: true })),
  }, icon('logout'));
  const crumb = h('span', { class: 'label-lg crumb' });
  mount(root,
    h('div', { class: 'topbar-left' },
      h('div', { class: 'brand' }, h('div', { class: 'brand-mark' }, brandMark()), h('span', { class: 'headline-sm' }, 'Temgi')),
      h('span', { class: 'crumb-sep', 'aria-hidden': 'true' }, '/'),
      crumb),
    h('div', { class: 'search' }, h('span', { class: 'msym', 'aria-hidden': 'true' }, 'search'), search, h('kbd', {}, '⌘K')),
    h('div', { class: 'topbar-right' },
      h('div', { class: 'user-pill' }, pillDot, name, signOut),
      avatar),
    menu);
  document.addEventListener('keydown', (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); search.focus(); }
  });
  subscribe(['view', 'boards', 'board', 'channel', 'taskKey'], (s) => {
    crumb.textContent = crumbText(s);
    search.disabled = s.view !== 'board';
  });
  subscribe(['user'], (s) => {
    const me = s.user.trim();
    mount(avatar, presenceAvatar(me || '?'));
    mount(pillDot, me && presenceDot(me));
    name.textContent = me;
    avatar.disabled = !me;
    avatar.title = 'Set your status';
    avatar.setAttribute('aria-label', avatar.title);
  });
  subscribe(['query'], (s) => { if (search.value !== s.query) search.value = s.query; });
}

/** The four-square mark from the mockup, built as SVG nodes. */
function brandMark() {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  for (const [k, v] of Object.entries({ width: 18, height: 18, viewBox: '0 0 20 20', fill: 'none', 'aria-hidden': 'true' })) svg.setAttribute(k, v);
  for (const [x, y, o] of [[2.5, 2.5, 1], [11.5, 2.5, 0.65], [2.5, 11.5, 0.65], [11.5, 11.5, 1]]) {
    const r = document.createElementNS(ns, 'rect');
    for (const [k, v] of Object.entries({ x, y, width: 6, height: 6, rx: 1.5, fill: 'currentColor', 'fill-opacity': o })) r.setAttribute(k, v);
    svg.append(r);
  }
  return svg;
}

function crumbText(s) {
  if (s.view === 'task') return s.taskKey;
  if (s.view === 'board') return activeBoard()?.name ?? 'No board';
  return `#${s.channel}`;
}
