// Center pane (task view), after the "Ticket Detail View" mockup: action bar, title,
// description with acceptance criteria, linked work, comments and the Details card.
import { h, icon, mount } from '../dom.js';
import { callRoute } from '../call/actions.js';
import { subscribe } from '../store.js';
import { timeAgo, shortDate } from '../time.js';
import { toast } from '../toast.js';
import { comments } from './task-comments.js';
import { criteria } from './task-criteria.js';
import { detailsCard } from './task-details-card.js';
import { transcriptsPanel } from './task-transcripts.js';

export function renderTaskView(root) {
  subscribe(['view', 'taskKey', 'taskContext', 'taskMissing', 'boards', 'user'], (s) => {
    if (s.view !== 'task') return;
    if (s.taskMissing) {
      mount(root, h('div', { class: 'empty-state' }, h('p', { class: 'body-md text-muted' }, `Ticket ${s.taskKey} not found.`)));
      return;
    }
    if (!s.taskContext) {
      mount(root, h('p', { class: 'body-md text-muted' }, `Loading ${s.taskKey}…`));
      return;
    }
    const { task } = s.taskContext;
    const board = s.boards.find((b) => b.slug === task.board);
    mount(root,
      actionBar(task, board),
      h('div', { class: 'ticket-layout' },
        h('div', { class: 'ticket-main' },
          titleBlock(task, board),
          h('section', { class: 'panel' },
            h('h2', { class: 'headline-sm' }, 'Description'),
            task.description.trim()
              ? h('p', { class: 'body-md ticket-description' }, task.description)
              : h('p', { class: 'body-md text-muted' }, 'No description.'),
            criteria(s.taskContext.criteria)),
          linkedWork(s.taskContext.threads),
          transcriptsPanel(s.taskContext.transcripts ?? [], board?.channel),
          comments(s.taskContext.comments, s)),
        detailsCard(task, board)));
  });
}

function actionBar(task, board) {
  return h('div', { class: 'ticket-bar' },
    h('div', { class: 'ticket-bar-left' },
      h('a', { class: 'back-link', href: `#/boards/${task.board}` }, icon('arrow_back'),
        h('span', { class: 'label-lg' }, `${board?.name ?? task.board} board`)),
      h('span', { class: 'crumb-sep', 'aria-hidden': 'true' }, '/'),
      h('span', { class: 'mono-sm text-secondary key-chip' }, task.key),
      h('span', { class: 'pill pill-soft' }, task.status_name)),
    h('div', { class: 'board-actions' },
      h('button', { class: 'btn btn-secondary', type: 'button', onclick: (e) => copyLink(e.currentTarget, task.key) }, 'Copy link'),
      board?.channel && h('a', { class: 'btn btn-blue', href: callRoute(board.channel) }, icon('headset_mic'), 'Start huddle')));
}

function titleBlock(task, board) {
  const parts = [`Opened ${shortDate(task.created_at)}`, `Updated ${timeAgo(task.updated_at)}`];
  if (board?.channel) parts.push(`Linked to #${board.channel}`);
  return h('div', { class: 'ticket-title' },
    h('h1', { class: 'headline-lg' }, task.title),
    h('p', { class: 'body-sm text-muted' }, parts.join(' · ')));
}

/** Pinned chat threads; PRs are not tracked by the backend, so they are not shown. */
function linkedWork(threads) {
  return h('section', { class: 'panel' },
    h('div', { class: 'panel-head' },
      h('h2', { class: 'headline-sm' }, 'Linked work'),
      h('span', { class: 'label-md text-muted' }, `${threads.length} ${threads.length === 1 ? 'item' : 'items'}`)),
    threads.length === 0
      ? h('p', { class: 'body-sm text-muted' }, 'No chat threads are pinned to this ticket yet.')
      : h('div', { class: 'linked-grid' }, threads.map((t) => h('a', { class: 'linked-item', href: `#/channels/${t.channel}` },
        h('div', { class: 'linked-item-main' },
          icon('chat_bubble_outline', 'text-muted'),
          h('div', {},
            h('p', { class: 'label-lg truncate' }, `#${t.channel}`),
            h('p', { class: 'label-md text-muted truncate' }, `${t.root.author}: ${t.root.body}`),
            h('p', { class: 'label-md text-muted tabular' }, `${t.replies.length} thread ${t.replies.length === 1 ? 'reply' : 'replies'}`))),
        h('span', { class: 'label-md text-secondary' }, 'Open')))));
}

async function copyLink(button, key) {
  const url = `${location.origin}${location.pathname}#/tasks/${key}`;
  try {
    await navigator.clipboard.writeText(url);
    button.textContent = 'Link copied';
    setTimeout(() => { button.textContent = 'Copy link'; }, 2000);
  } catch {
    toast(`Copy this link: ${url}`);
  }
}
