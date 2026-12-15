// Acceptance criteria checklist: toggle, add and remove; progress "k of n done".
import { h, icon } from '../dom.js';
import { addCriterion, deleteCriterion, setCriterionDone } from '../actions.js';
import { toast } from '../toast.js';

export function criteria(items) {
  const done = items.filter((c) => c.done).length;
  const input = h('input', { class: 'input', type: 'text', placeholder: 'Add an acceptance criterion', 'aria-label': 'New acceptance criterion', maxlength: 300 });
  return h('div', { class: 'criteria' },
    h('div', { class: 'panel-head' },
      h('h3', { class: 'label-lg' }, 'Acceptance criteria'),
      h('span', { class: 'label-md text-muted tabular' }, items.length ? `${done} of ${items.length} done` : 'None yet')),
    items.map(row),
    h('form', {
      class: 'criteria-add',
      onsubmit: (e) => {
        e.preventDefault();
        const text = input.value.trim();
        if (text) run(addCriterion(text));
      },
    }, input, h('button', { class: 'btn btn-secondary', type: 'submit' }, 'Add')));
}

function row(c) {
  return h('div', { class: 'criterion' },
    h('label', { class: 'criterion-label' },
      h('input', { type: 'checkbox', checked: c.done, onchange: (e) => run(setCriterionDone(c.id, e.target.checked)) }),
      h('span', { class: `body-sm${c.done ? ' criterion-done' : ''}` }, c.text)),
    h('button', { class: 'icon-btn criterion-remove', type: 'button', 'aria-label': `Remove "${c.text}"`, onclick: () => run(deleteCriterion(c.id)) },
      icon('close'), h('span', { class: 'fallback' }, '✕')));
}

function run(promise) {
  promise.catch((err) => toast(err.message, { error: true }));
}
