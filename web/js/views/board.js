// Center pane (board view): board header, filter chips and the columns configured for the active board.
import { h, icon, mount } from '../dom.js';
import { createTask, linkChannel, moveTask, openTask, saveColumns } from '../actions.js';
import { FILTERS, filterContext, matchesQuery } from '../filters.js';
import { activeBoard, activeSprint, get, set, subscribe } from '../store.js';
import { toast } from '../toast.js';
import { card } from './card.js';
import { openColumnsDialog } from './columns-dialog.js';
import { openFormDialog } from './form-dialog.js';
import { openBoardForm } from './nav.js';
import { PRIORITIES } from './task-fields.js';
import { sprintHeadText, sprintNotFound, sprintStateButton } from './sprint-header.js';

export function renderBoard(root) {
  subscribe(['view', 'boards', 'board', 'tasks', 'filter', 'user', 'query', 'linkedMessages', 'sprints', 'sprint', 'sprintMissing'], (s) => {
    if (s.view !== 'board') return;
    const board = activeBoard();
    if (!board) {
      mount(root, emptyState(s));
      return;
    }
    if (s.sprintMissing) {
      mount(root, sprintNotFound(board.slug));
      return;
    }
    const sprint = activeSprint();
    if (s.sprint && !sprint) return; // sprint list still loading
    const ctx = filterContext(s);
    const filters = FILTERS.filter((f) => f.id !== 'discussed' || board.channel);
    const active = filters.find((f) => f.id === s.filter) ?? filters[0];
    const visible = s.tasks.filter((t) => active.test(t, ctx) && matchesQuery(t, s.query));
    mount(root,
      header(board, s.tasks, sprint),
      chips(filters, active, s.tasks, ctx),
      columns(board, visible, ctx));
  });
}

function emptyState(s) {
  const text = s.boards.length ? 'Pick a board on the left.' : 'There are no boards yet.';
  return h('div', { class: 'empty-state' },
    h('p', { class: 'body-md text-muted' }, text),
    h('button', { class: 'btn btn-primary', type: 'button', onclick: () => openBoardForm(s.channels) }, 'Create board'));
}

/** Board title and counts, or the sprint's title and progress when a sprint is open. */
function header(board, tasks, sprint) {
  return h('div', { class: 'board-head' },
    sprint ? sprintHeadText(board, sprint, tasks) : h('div', { class: 'board-head-text' },
      h('div', { class: 'board-title' },
        h('h1', { class: 'headline-lg' }, board.name),
        board.channel && h('span', { class: 'pill pill-soft' }, `Synced with #${board.channel}`)),
      h('p', { class: 'body-sm text-muted tabular' },
        `${tasks.length} ${tasks.length === 1 ? 'ticket' : 'tickets'} · ${board.columns.length} columns`)),
    h('div', { class: 'board-actions' },
      sprint && sprintStateButton(sprint),
      h('button', { class: 'btn btn-secondary', type: 'button', onclick: () => openChannelLink(board) }, icon('forum'), 'Link channel'),
      h('button', { class: 'btn btn-secondary', type: 'button', onclick: () => openColumnsDialog(board.columns, saveColumns) },
        icon('view_week'), 'Configure columns'),
      h('button', { class: 'btn btn-primary', type: 'button', onclick: () => openTaskForm(board, null) }, 'Create ticket')));
}

function chips(filters, active, tasks, ctx) {
  return h('div', { class: 'filters', role: 'toolbar', 'aria-label': 'Filter tickets' },
    filters.map((f) => h('button', {
      class: 'chip', type: 'button', 'aria-pressed': String(f === active),
      onclick: () => set({ filter: f.id }),
    }, `${f.label} (${tasks.filter((t) => f.test(t, ctx)).length})`)));
}

function columns(board, tasks, ctx) {
  return h('div', { class: 'columns' },
    board.columns.map((col) => column(board, col, tasks.filter((t) => t.status === col.key), ctx)));
}

function column(board, col, tasks, ctx) {
  const el = h('section', { class: 'column', 'aria-label': col.name },
    h('header', { class: 'column-head' },
      h('div', { class: 'column-head-title' },
        h('h2', { class: 'label-lg truncate' }, col.name),
        h('span', { class: 'pill' }, tasks.length)),
      h('button', {
        class: 'icon-btn', type: 'button', 'aria-label': `Add ticket to ${col.name}`,
        onclick: () => openTaskForm(board, col.key),
      }, icon('add'), h('span', { class: 'fallback' }, '+'))),
    h('div', { class: 'column-cards' },
      tasks.length
        ? tasks.map((t) => card(t, { onOpen: openTask, linkedChannel: ctx.discussed.has(t.key) ? board.channel : null }))
        : h('p', { class: 'body-sm column-empty' }, 'No tickets')));
  enableDrop(el, col.key);
  return el;
}

function enableDrop(el, status) {
  el.addEventListener('dragover', (e) => { e.preventDefault(); el.classList.add('drop-target'); });
  el.addEventListener('dragleave', (e) => { if (!el.contains(e.relatedTarget)) el.classList.remove('drop-target'); });
  el.addEventListener('drop', (e) => {
    e.preventDefault();
    el.classList.remove('drop-target');
    const key = e.dataTransfer.getData('text/plain');
    const task = get().tasks.find((t) => t.key === key);
    if (task && task.status !== status) {
      moveTask(key, status).catch((err) => toast(err.message, { error: true }));
    }
  });
}

function openTaskForm(board, status) {
  openFormDialog({
    title: 'New ticket',
    submitLabel: 'Create ticket',
    fields: [
      { name: 'title', label: 'Title', required: true },
      { name: 'description', label: 'Description', type: 'textarea' },
      { name: 'assignee', label: 'Assignee', value: get().user },
      {
        name: 'status', label: 'Column', type: 'select', value: status ?? board.columns[0]?.key,
        options: board.columns.map((c) => ({ value: c.key, label: c.name })),
      },
      { name: 'priority', label: 'Priority', type: 'select', value: 'medium', options: PRIORITIES },
    ],
    onSubmit: (v) => createTask({
      title: v.title, description: v.description, status: v.status, priority: v.priority,
      assignee: v.assignee.trim() || null,
    }),
  });
}

function openChannelLink(board) {
  openFormDialog({
    title: 'Link a channel',
    fields: [{
      name: 'channel', label: 'Channel shown next to this board', type: 'select', value: board.channel ?? '',
      options: [{ value: '', label: '— none —' }, ...get().channels.map((c) => ({ value: c.name, label: `#${c.name}` }))],
    }],
    onSubmit: (v) => linkChannel(v.channel),
  });
}
