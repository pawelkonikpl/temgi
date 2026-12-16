// Center pane (huddle view), after the "Video Call & Screen Sharing" mockup screen:
// call header, shared-screen stage, participant tiles and the control dock.
import { h, icon, mount } from '../dom.js';
import { inviteSquad, joinCall } from '../call/actions.js';
import { channelBoard, subscribe } from '../store.js';
import { dock } from './call-dock.js';
import { presenter, resumeVideos, stage, tiles } from './call-tiles.js';

export function renderCall(root) {
  subscribe(['view', 'call', 'boards', 'user'], (s) => {
    if (s.view !== 'call') return;
    const call = s.call;
    if (call?.status === 'live') {
      const everyone = [call.me, ...call.peers];
      mount(root,
        h('div', { class: 'call' },
          h('div', { class: 'call-body' },
            header(call, everyone.length), transcriptionBanner(call.transcription),
            stage(presenter(everyone)), tiles(everyone)),
          dock(call.me, call.transcription, channelBoard())));
      resumeVideos(root);
    } else {
      mount(root, waiting(s, call));
    }
  });
  setInterval(tickTimer, 1000);
}

function header(call, count) {
  const board = channelBoard();
  return h('div', { class: 'call-head' },
    h('div', { class: 'call-head-title' },
      h('div', { class: 'board-title' },
        h('h1', { class: 'headline-lg' }, `#${call.channel} huddle`),
        h('span', { class: 'pill call-live tabular', 'data-joined-at': call.joinedAt }, liveLabel(call.joinedAt))),
      h('p', { class: 'body-sm text-muted' },
        `Linked to #${call.channel}`, board && ` · Board: ${board.name}`)),
    h('div', { class: 'call-head-actions' },
      h('span', { class: 'pill pill-outline label-md tabular' }, `${count} participant${count === 1 ? '' : 's'}`),
      h('button', { class: 'btn btn-secondary', type: 'button', onclick: inviteSquad }, icon('link'), 'Invite squad')));
}

/** Everyone in the huddle sees that their own microphone is being transcribed. */
function transcriptionBanner(t) {
  if (!t.on) return null;
  return h('div', { class: 'call-transcribing', role: 'status' },
    icon('subtitles'),
    h('span', { class: 'label-lg' }, `Transcription on · started by ${t.by}`),
    h('span', { class: 'body-sm text-muted' }, 'Your microphone is transcribed while it is unmuted. Notes are posted to the channel when it stops.'));
}

/** Everything before the call is live: asking for a name, joining, or an error. */
function waiting(s, call) {
  const channel = call?.channel ?? s.channel;
  const back = h('a', { class: 'btn btn-secondary', href: `#/channels/${encodeURIComponent(channel)}` }, `Back to #${channel}`);
  let body;
  if (call?.status === 'needs-name') {
    body = [
      h('p', { class: 'body-md' }, s.user.trim() ? `Ready to join the #${channel} huddle.` : 'Sign in to join the huddle.'),
      h('div', { class: 'call-wait-actions' }, back,
        h('button', { class: 'btn btn-blue', type: 'button', disabled: !s.user.trim(), onclick: joinCall }, icon('headset_mic'), 'Join huddle')),
    ];
  } else if (call?.status === 'error') {
    body = [
      h('p', { class: 'body-md call-error', role: 'alert' }, call.error),
      h('div', { class: 'call-wait-actions' }, back,
        h('button', { class: 'btn btn-blue', type: 'button', onclick: joinCall }, 'Try again')),
    ];
  } else {
    body = [h('p', { class: 'body-md text-muted' }, 'Joining the huddle… allow camera and microphone if the browser asks.')];
  }
  return h('div', { class: 'call-wait' }, icon('headset_mic', 'call-wait-icon'), h('h1', { class: 'headline-md' }, `#${channel} huddle`), body);
}

function liveLabel(joinedAt) {
  const secs = Math.max(0, Math.floor((Date.now() - joinedAt) / 1000));
  const mm = String(Math.floor(secs / 60)).padStart(2, '0');
  const ss = String(secs % 60).padStart(2, '0');
  return `Live · ${mm}:${ss}`;
}

function tickTimer() {
  const pill = document.querySelector('.call-live[data-joined-at]');
  if (pill) pill.textContent = liveLabel(Number(pill.dataset.joinedAt));
}
