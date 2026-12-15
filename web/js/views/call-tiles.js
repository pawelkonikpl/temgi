// Participant tiles and the shared-screen stage of the huddle view.
// <video> elements are cached per MediaStream so re-renders move them instead of restarting playback.
import { h, icon, initials } from '../dom.js';

const videos = new WeakMap();

/** The cached <video> playing `stream`; muted for local streams to avoid echo. */
export function videoFor(stream, { muted = false, className = '' } = {}) {
  let el = videos.get(stream);
  if (!el) {
    el = h('video', { autoplay: true, playsInline: true, muted, class: className });
    el.srcObject = stream;
    videos.set(stream, el);
  }
  return el;
}

/** Moving a <video> in the DOM pauses it; resume every one that is back in the page. */
export function resumeVideos(root) {
  root.querySelectorAll('video').forEach((v) => { if (v.paused) v.play().catch(() => {}); });
}

/** The participant whose screen the stage shows: the one who started sharing last. */
export function presenter(everyone) {
  return everyone.filter((p) => p.sharing)
    .sort((a, b) => (b.sharedAt ?? 0) - (a.sharedAt ?? 0))[0] ?? null;
}

export function stage(p) {
  if (!p) return null;
  const who = p.self ? 'You are sharing' : `${p.name} is sharing`;
  const video = p.screen ? videoFor(p.screen, { muted: true, className: 'call-stage-video' }) : null;
  const size = h('span', { class: 'label-sm text-emerald tabular' });
  if (video) {
    const update = () => { size.textContent = video.videoWidth ? `${video.videoWidth}×${video.videoHeight}` : ''; };
    video.onresize = update;
    update();
  }
  return h('section', { class: 'call-stage', 'aria-label': 'Shared screen' },
    h('div', { class: 'call-stage-bar' },
      h('div', { class: 'call-stage-who' }, icon('present_to_all', 'text-secondary'), h('span', { class: 'label-lg' }, who)),
      h('div', { class: 'call-stage-tools' }, size,
        video && h('button', {
          class: 'icon-btn', type: 'button', 'aria-label': 'Fullscreen screen share', title: 'Fullscreen',
          onclick: () => video.requestFullscreen?.(),
        }, icon('fullscreen'), h('span', { class: 'fallback' }, '⛶')))),
    h('div', { class: 'call-stage-screen' },
      video ?? h('p', { class: 'body-sm call-stage-wait' }, 'Connecting to the shared screen…')));
}

export function tiles(everyone) {
  return h('section', { class: 'call-tiles', 'aria-label': 'Call participants' }, everyone.map(tile));
}

function tile(p) {
  const showVideo = p.cam && p.camera;
  // Remote audio plays through this element, so it stays in the page even when the camera is off.
  const video = p.camera ? videoFor(p.camera, { muted: !!p.self, className: p.self ? 'mirror' : '' }) : null;
  if (video) video.hidden = !showVideo;
  return h('div', { class: `call-tile${p.sharing ? ' is-sharing' : ''}`, 'data-peer': p.peer_id },
    h('div', { class: 'call-video' },
      video,
      !showVideo && h('span', { class: 'avatar call-avatar', 'aria-hidden': 'true' }, initials(p.name)),
      h('span', { class: `call-mic${p.mic ? '' : ' off'}`, title: p.mic ? 'Microphone on' : 'Muted' },
        icon(p.mic ? 'mic' : 'mic_off'), h('span', { class: 'fallback' }, p.mic ? '🎙' : '×'))),
    h('div', { class: 'call-tile-meta' },
      h('p', { class: 'label-lg truncate' }, p.self ? `${p.name} (You)` : p.name),
      h('p', { class: `label-sm ${p.sharing ? 'text-secondary' : 'text-muted'}` }, status(p))));
}

function status(p) {
  if (!p.self && !p.connected) return 'Connecting…';
  if (p.sharing) return 'Sharing screen';
  if (!p.mic) return 'Muted';
  if (p.cam) return 'Camera on';
  return 'Listening';
}
