// Left rail: "My tickets" quick view, channels and boards, all from the API.
import { h, icon, mount, toKey } from '../dom.js';
import { createBoard, createChannel } from '../actions.js';
import { set, subscribe } from '../store.js';
import { activeHuddlesItem } from './call-hooks.js';
import { openFormDialog } from './form-dialog.js';
import { openSprintForm, sprintItems } from './sprint-nav.js';
import { squadOnline } from './squad-online.js';

export function renderNav(root) {
  subscribe(['view', 'boards', 'channels', 'board', 'channel', 'tasks', 'user', 'filter', 'activeCalls', 'sprints', 'sprint', 'presence'], (s) => {
    const mine = s.tasks.filter((t) => s.user && t.assignee === s.user).length;
    mount(root,
      h('nav', { class: 'nav-section', 'aria-label': 'Workspace views' },
        h('a', {
          class: 'nav-item', href: s.board ? `#/boards/${s.board}` : '#',
          'aria-current': s.view === 'board' && s.filter === 'mine' ? 'page' : null,
          onclick: () => set({ filter: s.view === 'board' && s.filter === 'mine' ? 'all' : 'mine' }),
        },
        h('span', { class: 'nav-item-main' }, icon('assignment_ind'), h('span', { class: 'label-lg' }, 'My tickets')),
        h('span', { class: 'label-sm text-muted tabular' }, mine)),
        activeHuddlesItem(s)),
      section('Channels', 'Add channel', openChannelForm,
        s.channels.map((c) => h('a', {
          class: 'nav-item', href: `#/channels/${c.name}`,
          'aria-current': s.view === 'channel' && c.name === s.channel ? 'page' : null,
        }, h('span', { class: 'nav-item-main' }, h('span', { class: 'hash' }, '#'), h('span', { class: 'label-lg truncate' }, c.name)))),
        'No channels yet'),
      section('Boards', 'Add board', () => openBoardForm(s.channels),
        s.boards.map((b) => h('a', {
          class: 'nav-item', href: `#/boards/${b.slug}`,
          'aria-current': s.view === 'board' && b.slug === s.board && !s.sprint ? 'page' : null,
        }, h('span', { class: 'nav-item-main' },
          icon(b.slug === s.board ? 'view_kanban' : 'schedule', 'board-icon'),
          h('span', { class: 'label-lg truncate' }, b.name)))),
        'No boards yet'),
      s.boards.length > 0 && section('Sprints', 'Add sprint', () => openSprintForm(s), sprintItems(s), 'No sprints yet'),
      squadOnline(s));
  });
}

function section(title, addLabel, onAdd, items, emptyText) {
  return h('section', { class: 'nav-section' },
    h('div', { class: 'nav-head' },
      h('h2', {}, title),
      h('button', { class: 'icon-btn', type: 'button', 'aria-label': addLabel, title: addLabel, onclick: onAdd },
        icon('add'), h('span', { class: 'fallback' }, '+'))),
    items.length ? items : h('p', { class: 'nav-empty' }, emptyText));
}

function openChannelForm() {
  openFormDialog({
    title: 'New channel',
    submitLabel: 'Create channel',
    fields: [{ name: 'name', label: 'Name', required: true, hint: 'a-z, 0-9 and "-"' }],
    onSubmit: ({ name }) => createChannel(name.trim()),
  });
}

/** Columns are typed by the user; nothing is pre-filled. */
export function openBoardForm(channels) {
  openFormDialog({
    title: 'New board',
    submitLabel: 'Create board',
    fields: [
      { name: 'name', label: 'Name', required: true },
      { name: 'slug', label: 'Slug', hint: 'Used in the URL. Leave empty to derive it from the name.' },
      { name: 'columns', label: 'Columns', required: true, hint: 'Comma-separated, left to right.' },
      {
        name: 'channel', label: 'Linked channel', type: 'select', value: '',
        options: [{ value: '', label: '— none —' }, ...channels.map((c) => ({ value: c.name, label: `#${c.name}` }))],
      },
    ],
    onSubmit: (v) => createBoard({
      name: v.name.trim(),
      slug: v.slug.trim() || toKey(v.name, '-'),
      channel: v.channel || null,
      columns: v.columns.split(',').map((n) => n.trim()).filter(Boolean)
        .map((name) => ({ key: toKey(name), name })),
    }),
  });
}
