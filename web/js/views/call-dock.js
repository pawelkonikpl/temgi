// Bottom control dock of the huddle view: mic, camera, screen share, transcription, new ticket, leave.
import { h, icon } from '../dom.js';
import { createTicket, leaveCall, toggleCam, toggleMic, toggleScreen, toggleTranscription } from '../call/actions.js';
import { get } from '../store.js';
import { openFormDialog } from './form-dialog.js';

export function dock(me, transcription, board) {
  return h('div', { class: 'call-dock-wrap' },
    h('div', { class: 'call-dock', role: 'toolbar', 'aria-label': 'Call controls' },
      button({
        iconName: me.mic ? 'mic' : 'mic_off', label: me.mic ? 'Mute' : 'Unmute', onclick: toggleMic,
        disabledHint: !me.hasAudio && 'No microphone access',
      }),
      button({
        iconName: me.cam ? 'videocam' : 'videocam_off', label: me.cam ? 'Camera' : 'Camera off', onclick: toggleCam,
        disabledHint: !me.hasVideo && 'No camera access',
      }),
      button({
        iconName: me.sharing ? 'stop_screen_share' : 'screen_share', label: me.sharing ? 'Stop sharing' : 'Share screen',
        onclick: toggleScreen, variant: 'blue',
        disabledHint: !navigator.mediaDevices?.getDisplayMedia && 'Screen sharing is not supported in this browser',
      }),
      transcribeButton(me, transcription),
      button({
        iconName: 'add_task', label: 'New ticket', onclick: () => openTicketForm(board),
        disabledHint: !board && 'Link a board to this channel to create tickets from the huddle',
      }),
      button({ iconName: 'call_end', label: 'Leave huddle', onclick: leaveCall, variant: 'danger' })));
}

function transcribeButton(me, t) {
  let hint = false;
  if (!t.enabled) hint = 'Transcription is not set up on this server';
  else if (!me.hasAudio && !t.on) hint = 'No microphone access';
  return button({
    iconName: t.on ? 'subtitles_off' : 'subtitles', label: t.on ? 'Stop transcribing' : 'Transcribe',
    onclick: toggleTranscription, disabledHint: hint,
  });
}

function button({ iconName, label, onclick, variant = '', disabledHint = false }) {
  return h('button', {
    class: `call-btn${variant ? ` call-btn-${variant}` : ''}`, type: 'button', onclick,
    disabled: !!disabledHint, title: disabledHint || null,
  }, icon(iconName), h('span', { class: 'label-md' }, label));
}

function openTicketForm(board) {
  openFormDialog({
    title: `New ticket on ${board.name}`,
    submitLabel: 'Create ticket',
    fields: [
      { name: 'title', label: 'Title', required: true },
      { name: 'description', label: 'Description', type: 'textarea' },
      { name: 'assignee', label: 'Assignee', value: get().user },
      {
        name: 'status', label: 'Column', type: 'select', value: board.columns[0]?.key,
        options: board.columns.map((c) => ({ value: c.key, label: c.name })),
      },
    ],
    onSubmit: (v) => createTicket(board.slug, {
      title: v.title, description: v.description, status: v.status, assignee: v.assignee.trim() || null,
    }),
  });
}
