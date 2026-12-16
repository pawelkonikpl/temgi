// Read-only view of one huddle transcript: status, summary notes and every segment.
import { api } from '../api.js';
import { h, icon } from '../dom.js';
import { toast } from '../toast.js';

const STATUS = {
  recording: 'Recording…',
  processing: 'Writing notes…',
  done: 'Done',
  summary_failed: 'Notes could not be written',
};

export async function openTranscriptDialog(id) {
  let transcript;
  try {
    transcript = await api.getTranscript(id);
  } catch (err) {
    toast(`Transcript: ${err.message}`, { error: true });
    return;
  }
  const dialog = h('dialog', { class: 'transcript-dialog', 'aria-label': 'Huddle transcript' });
  const render = (t) => dialog.replaceChildren(body(t, dialog, render));
  render(transcript);
  const closeOnNavigation = () => dialog.close();
  window.addEventListener('hashchange', closeOnNavigation, { once: true });
  dialog.addEventListener('close', () => {
    window.removeEventListener('hashchange', closeOnNavigation);
    dialog.remove();
  });
  document.body.append(dialog);
  dialog.showModal();
}

function body(t, dialog, render) {
  return h('div', { class: 'dialog-form' },
    h('div', { class: 'transcript-head' },
      h('h2', { class: 'headline-md' }, `#${t.channel} huddle`),
      h('span', { class: `pill pill-outline transcript-status-${t.status}` }, STATUS[t.status] ?? t.status)),
    h('p', { class: 'body-sm text-muted' }, `Started by ${t.started_by} · ${new Date(t.started_at).toLocaleString()}`),
    t.summary && h('section', { class: 'transcript-summary' },
      h('h3', { class: 'label-lg' }, 'Notes'),
      h('p', { class: 'body-md transcript-pre' }, t.summary)),
    t.status === 'summary_failed' && h('button', {
      class: 'btn btn-secondary', type: 'button', onclick: (e) => retry(e.currentTarget, t.id, render),
    }, icon('refresh'), 'Retry summary'),
    h('section', { class: 'transcript-segments' },
      h('h3', { class: 'label-lg' }, 'Transcript'),
      t.segments.length === 0
        ? h('p', { class: 'body-sm text-muted' }, 'Nothing was said, or nothing could be recognized.')
        : t.segments.map(segment)),
    h('div', { class: 'dialog-actions' },
      h('button', { class: 'btn btn-secondary', type: 'button', onclick: () => dialog.close() }, 'Close')));
}

function segment(s) {
  return h('p', { class: 'body-sm transcript-line' },
    h('time', { class: 'mono-sm text-muted', datetime: s.started_at },
      new Date(s.started_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })),
    h('span', { class: 'label-lg' }, s.author), ' ', s.text);
}

async function retry(button, id, render) {
  button.disabled = true;
  try {
    render(await api.retrySummary(id));
  } catch (err) {
    toast(`Notes: ${err.message}`, { error: true });
    button.disabled = false;
  }
}
