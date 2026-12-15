// Generic modal form. Keeps the dialog open and shows the error when onSubmit rejects.
import { h } from '../dom.js';

/**
 * fields: [{ name, label, type?: 'text'|'textarea'|'select'|'date', options?: [{value,label}],
 *            value?, placeholder?, required?, hint? }]
 * onSubmit(values) -> Promise; resolves to close the dialog.
 */
export function openFormDialog({ title, fields, submitLabel = 'Save', onSubmit }) {
  const error = h('p', { class: 'form-error hidden', role: 'alert' });
  const inputs = Object.fromEntries(fields.map((f) => [f.name, fieldInput(f)]));
  const submit = h('button', { class: 'btn btn-primary', type: 'submit' }, submitLabel);
  const dialog = h('dialog', {},
    h('form', { class: 'dialog-form', method: 'dialog', onsubmit: handleSubmit },
      h('h2', { class: 'headline-md' }, title),
      fields.map((f) => h('label', { class: 'label-lg' }, f.label, inputs[f.name],
        f.hint && h('span', { class: 'label-md text-muted' }, f.hint))),
      error,
      h('div', { class: 'dialog-actions' },
        h('button', { class: 'btn btn-secondary', type: 'button', onclick: () => dialog.close() }, 'Cancel'),
        submit)));
  dialog.addEventListener('close', () => dialog.remove());
  document.body.append(dialog);
  dialog.showModal();

  async function handleSubmit(event) {
    event.preventDefault();
    const values = Object.fromEntries(Object.entries(inputs).map(([k, el]) => [k, el.value]));
    submit.disabled = true;
    try {
      await onSubmit(values);
      dialog.close();
    } catch (err) {
      error.textContent = err.message;
      error.classList.remove('hidden');
    } finally {
      submit.disabled = false;
    }
  }
}

function fieldInput(f) {
  if (f.type === 'select') {
    return h('select', { name: f.name, class: 'input' },
      f.options.map((o) => h('option', { value: o.value, selected: o.value === f.value }, o.label)));
  }
  const tag = f.type === 'textarea' ? 'textarea' : 'input';
  return h(tag, {
    class: 'input', name: f.name, type: tag === 'input' ? (f.type ?? 'text') : null, value: f.value ?? '',
    placeholder: f.placeholder ?? '', required: f.required ?? false,
  });
}
