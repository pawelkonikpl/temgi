// Popover under the top-bar avatar: choose Online / In focus / Away and an optional description.
import { h } from '../dom.js';
import { setMyStatus } from '../presence/actions.js';
import { get } from '../store.js';
import { STATUS_LABELS } from './presence-dot.js';

const CHOICES = ['online', 'focus', 'away'];
const MAX_TEXT = 80;

/** Builds the popover element; `open(anchor)` shows it below `anchor`. */
export function statusMenu() {
  const text = h('input', {
    class: 'input', type: 'text', maxLength: MAX_TEXT, placeholder: 'What are you working on?',
    'aria-label': 'Status description',
  });
  const radios = CHOICES.map((status) => h('input', { type: 'radio', name: 'my-status', value: status }));
  const menu = h('div', { class: 'status-menu', popover: 'auto', id: 'status-menu' },
    h('form', {
      class: 'status-form',
      onsubmit: (e) => {
        e.preventDefault();
        const status = radios.find((r) => r.checked)?.value ?? 'online';
        setMyStatus(status, text.value);
        menu.hidePopover();
      },
    },
    h('h2', { class: 'label-sm status-menu-head' }, 'Set your status'),
    CHOICES.map((status, i) => h('label', { class: 'status-choice label-lg' },
      radios[i], h('span', { class: 'presence-dot', 'data-status': status, 'aria-hidden': 'true' }), STATUS_LABELS[status])),
    text,
    h('div', { class: 'status-actions' },
      h('button', { class: 'btn btn-secondary btn-sm', type: 'button', onclick: () => { text.value = ''; } }, 'Clear'),
      h('button', { class: 'btn btn-primary btn-sm', type: 'submit' }, 'Save'))));

  function open(anchor) {
    const { status, text: saved } = get().myStatus;
    for (const r of radios) r.checked = r.value === status;
    text.value = saved;
    menu.showPopover();
    const box = anchor.getBoundingClientRect();
    menu.style.top = `${box.bottom + 8}px`;
    menu.style.right = `${Math.max(8, window.innerWidth - box.right)}px`;
  }
  return { menu, open };
}
