// Entry point: wires views to their DOM roots and maps the URL hash to the active board.
import { loadNav, selectBoard } from './actions.js';
import { get } from './store.js';
import { toast } from './toast.js';
import { renderBoard } from './views/board.js';
import { renderChat } from './views/chat.js';
import { renderNav } from './views/nav.js';
import { renderTaskPanel } from './views/task-panel.js';
import { renderTopbar } from './views/topbar.js';

const BOARD_ROUTE = /^#\/boards\/([^/]+)$/;

async function start() {
  detectIconFont();
  renderTopbar(document.getElementById('topbar'));
  renderNav(document.getElementById('nav'));
  renderBoard(document.getElementById('main'));
  const dock = document.getElementById('dock');
  renderChat(dock);
  renderTaskPanel(dock);

  await loadNav();
  window.addEventListener('hashchange', () => route().catch(report));
  await route();
}

/** `#/boards/<slug>` selects that board; anything else falls back to the first board. */
async function route() {
  const match = location.hash.match(BOARD_ROUTE);
  const { boards } = get();
  const slug = match ? decodeURIComponent(match[1]) : boards[0]?.slug;
  if (!match && slug) {
    location.replace(`#/boards/${slug}`);
    return;
  }
  if (slug) await selectBoard(slug);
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
