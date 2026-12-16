// "Huddle transcripts" panel of the task view: transcripts pinned to the task, and a picker
// that pins a finished transcript of the board's linked channel.
import { api } from '../api.js';
import { pinTranscript } from '../actions.js';
import { h, icon } from '../dom.js';
import { toast } from '../toast.js';
import { openTranscriptDialog } from './transcript-dialog.js';

const FINISHED = new Set(['done', 'summary_failed']);

export function transcriptsPanel(pinned, channel) {
  return h('section', { class: 'panel', 'aria-label': 'Huddle transcripts' },
    h('div', { class: 'panel-head' },
      h('h2', { class: 'headline-sm' }, 'Huddle transcripts'),
      channel && h('button', {
        class: 'link-btn', type: 'button', onclick: (e) => showPicker(e.currentTarget, channel, pinned),
      }, icon('push_pin'), 'Pin transcript')),
    pinned.length === 0
      ? h('p', { class: 'body-sm text-muted' }, 'No huddle transcript is pinned to this ticket yet.')
      : h('div', { class: 'linked-grid' }, pinned.map(item)));
}

function item(t) {
  return h('button', { class: 'linked-item', type: 'button', onclick: () => openTranscriptDialog(t.id) },
    h('div', { class: 'linked-item-main' },
      icon('subtitles', 'text-muted'),
      h('div', {},
        h('p', { class: 'label-lg truncate' }, `#${t.channel} · ${new Date(t.started_at).toLocaleString()}`),
        h('p', { class: 'label-md text-muted truncate' }, firstLine(t.summary) ?? `${t.segments.length} segments`))),
    h('span', { class: 'label-md text-secondary' }, 'Open'));
}

/** Replaces the button with a select of the channel's finished, not yet pinned transcripts. */
async function showPicker(button, channel, pinned) {
  const taken = new Set(pinned.map((t) => t.id));
  let options;
  try {
    options = (await api.listTranscripts(channel)).filter((t) => FINISHED.has(t.status) && !taken.has(t.id));
  } catch (err) {
    toast(`Transcripts: ${err.message}`, { error: true });
    return;
  }
  if (options.length === 0) {
    toast(`No finished #${channel} transcript left to pin`);
    return;
  }
  const select = h('select', { class: 'input', 'aria-label': 'Transcript to pin', onchange: () => pin(select) },
    h('option', { value: '' }, 'Choose a transcript…'),
    options.map((t) => h('option', { value: t.id }, `${new Date(t.started_at).toLocaleString()} · ${t.started_by}`)));
  button.replaceWith(select);
  select.focus();
}

async function pin(select) {
  if (!select.value) return;
  select.disabled = true;
  try {
    await pinTranscript(select.value);
  } catch (err) {
    toast(`Pin failed: ${err.message}`, { error: true });
    select.disabled = false;
  }
}

function firstLine(summary) {
  const lines = summary?.split('\n').filter((l) => !l.trim().startsWith('#')) ?? [];
  return lines.map((l) => l.replace(/^[*\-\s]+/, '').trim()).find(Boolean) ?? null;
}
