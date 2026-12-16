// Entry point: wires views to their DOM roots and maps the URL hash to the center view.
import { loadNav, selectBoard, selectChannel, selectTask } from './actions.js';
import { setUnauthenticatedHandler } from './api.js';
import { loadMe } from './auth.js';
import { initCalls, openCall } from './call/actions.js';
import { initPresence } from './presence/actions.js';
import { get, subscribe } from './store.js';
import { toast } from './toast.js';
import { renderBoard } from './views/board.js';
import { renderCall } from './views/call.js';
import { registerCallHooks } from './views/call-hooks.js';
import { renderChannel } from './views/channel.js';
import { showLoginScreen } from './views/login-screen.js';
import { renderNav } from './views/nav.js';
import { registerPresenceDots } from './views/presence-dot.js';
import { registerSprintRow } from './views/sprint-select.js';
import { registerTaskFieldRows } from './views/task-fields.js';
import { renderTaskView } from './views/task-view.js';
import { renderTopbar } from './views/topbar.js';

const ROUTES = [
  { pattern: /^#\/boards\/([^/]+)$/, open: selectBoard },
  { pattern: /^#\/boards\/([^/]+)\/sprints\/([^/]+)$/, open: selectBoard },
  { pattern: /^#\/channels\/([^/]+)\/call$/, open: openCall },
  { pattern: /^#\/channels\/([^/]+)$/, open: selectChannel },
  { pattern: /^#\/tasks\/([^/]+)$/, open: selectTask },
];

async function start() {
  detectIconFont();
  if (!(await loadMe())) return showLoginScreen();
  let expired = false;
  setUnauthenticatedHandler(() => {
    if (!expired) showLoginScreen({ expired: (expired = true) });
  });
  if (location.search.includes('login_error')) history.replaceState(null, '', location.pathname + location.hash);
  const main = document.getElementById('main');
  renderTopbar(document.getElementById('topbar'));
  renderNav(document.getElementById('nav'));
  renderBoard(main);
  registerCallHooks();
  registerPresenceDots();
  registerTaskFieldRows();
  registerSprintRow();
  renderChannel(main);
  renderCall(main);
  renderTaskView(main);
  subscribe(['view'], (s) => main.classList.toggle('main-chat', s.view === 'channel'));

  await loadNav();
  initCalls();
  initPresence();
  window.addEventListener('hashchange', () => route().catch(report));
  await route();
}

/** `#/boards/<slug>`, `#/boards/<slug>/sprints/<id>`, `#/channels/<name>`, `#/channels/<name>/call` or `#/tasks/<key>`; anything else falls back to the first board. */
async function route() {
  for (const { pattern, open } of ROUTES) {
    const match = location.hash.match(pattern);
    if (match) return open(...match.slice(1).map(decodeURIComponent));
  }
  const first = get().boards[0]?.slug;
  if (first) location.replace(`#/boards/${first}`);
  else await selectBoard(null);
}

/** Without the icon font (offline), icons are hidden and text fallbacks shown instead. */
function detectIconFont() {
  document.body.classList.add('no-icons');
  document.fonts.load('18px "Material Symbols Outlined"', 'add')
    .then((faces) => { if (faces.length) document.body.classList.remove('no-icons'); })
    .catch(() => {});
}

function report(err) {
  toast(err.message, { error: true });
}

start().catch(report);
