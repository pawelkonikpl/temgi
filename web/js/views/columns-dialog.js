// "Configure columns": edit names, add, remove and reorder; saved as one PUT of the whole list.
import { h, icon, mount, toKey } from '../dom.js';

/**
 * columns: current [{key, name}] of the board.
 * onSave(columns) -> Promise; on rejection the error is shown and the edits are kept.
 */
export function openColumnsDialog(columns, onSave) {
  let rows = columns.map((c) => ({ key: c.key, name: c.name, isNew: false }));
  const list = h('div', { class: 'col-rows' });
  const error = h('p', { class: 'form-error hidden', role: 'alert' });
  const newName = h('input', {
    class: 'input', type: 'text', placeholder: 'Column name',
    onkeydown: (e) => { if (e.key === 'Enter') { e.preventDefault(); addRow(); } },
  });
  const newKey = h('input', { type: 'text', placeholder: 'key (auto)', class: 'input mono-sm' });
  const save = h('button', { class: 'btn btn-primary', type: 'submit' }, 'Save');

  const dialog = h('dialog', {},
    h('form', { class: 'dialog-form', onsubmit: submit },
      h('h2', { class: 'headline-md' }, 'Configure columns'),
      h('p', { class: 'body-sm text-muted' }, 'A column that still holds tickets cannot be removed. Keys identify columns and become task statuses.'),
      list,
      h('div', { class: 'col-add' }, newKey, newName,
        h('button', { class: 'btn btn-secondary', type: 'button', onclick: addRow }, 'Add')),
      error,
      h('div', { class: 'dialog-actions' },
        h('button', { class: 'btn btn-secondary', type: 'button', onclick: () => dialog.close() }, 'Cancel'),
        save)));
  dialog.addEventListener('close', () => dialog.remove());
  document.body.append(dialog);
  renderRows();
  dialog.showModal();

  function renderRows() {
    mount(list, rows.map((row, i) => h('div', { class: 'col-row' },
      h('span', { class: 'mono-sm text-muted truncate', title: row.key }, row.key),
      h('input', { class: 'input', type: 'text', value: row.name, 'aria-label': `Name of ${row.key}`, oninput: (e) => { row.name = e.target.value; } }),
      h('button', { class: 'icon-btn', type: 'button', 'aria-label': 'Move earlier', disabled: i === 0, onclick: () => move(i, -1) }, icon('arrow_upward'), h('span', { class: 'fallback' }, '↑')),
      h('button', { class: 'icon-btn', type: 'button', 'aria-label': 'Move later', disabled: i === rows.length - 1, onclick: () => move(i, 1) }, icon('arrow_downward'), h('span', { class: 'fallback' }, '↓')),
      h('button', { class: 'icon-btn btn-danger', type: 'button', 'aria-label': `Remove ${row.key}`, onclick: () => remove(i) }, icon('delete'), h('span', { class: 'fallback' }, '✕')))));
  }

  function move(i, delta) {
    const [row] = rows.splice(i, 1);
    rows.splice(i + delta, 0, row);
    renderRows();
  }

  function remove(i) {
    rows = rows.filter((_, j) => j !== i);
    renderRows();
  }

  function addRow() {
    const name = newName.value.trim();
    if (!name) return;
    rows.push({ key: newKey.value.trim() || toKey(name), name, isNew: true });
    newName.value = '';
    newKey.value = '';
    renderRows();
    newName.focus();
  }

  async function submit(event) {
    event.preventDefault();
    save.disabled = true;
    try {
      await onSave(rows.map(({ key, name }) => ({ key, name })));
      dialog.close();
    } catch (err) {
      error.textContent = err.message;
      error.classList.remove('hidden');
    } finally {
      save.disabled = false;
    }
  }
}
