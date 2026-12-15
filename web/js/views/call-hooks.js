// Entry points into the huddle from other views: the channel header button and the nav count.
import { h, icon } from '../dom.js';
import { callRoute } from '../call/actions.js';
import { registerChannelAction } from './channel.js';

/** Participants in the channel's huddle, 0 when there is none. */
export function huddleSize(activeCalls, channel) {
  return activeCalls.find((c) => c.channel === channel)?.participants ?? 0;
}

export function registerCallHooks() {
  registerChannelAction((s, channel) => {
    if (s.channelMissing) return null;
    const size = huddleSize(s.activeCalls, channel);
    return h('span', { class: 'call-channel-action' },
      size > 0 && h('span', { class: 'pill pill-outline label-md call-live-pill tabular' },
        h('span', { class: 'status-dot', 'aria-hidden': 'true' }), `Huddle live · ${size} in room`),
      h('a', { class: 'btn btn-blue', href: callRoute(channel) }, icon('headset_mic'), size > 0 ? 'Join huddle' : 'Start huddle'));
  });
}

/** "Active huddles" nav item; links to the first channel with a live huddle. */
export function activeHuddlesItem(s) {
  const first = s.activeCalls[0]?.channel;
  return h('a', {
    class: 'nav-item', href: first ? `#/channels/${encodeURIComponent(first)}` : null,
    'aria-current': s.view === 'call' ? 'page' : null,
    title: first ? null : 'No huddle is live right now',
  },
  h('span', { class: 'nav-item-main' }, icon('headset_mic'), h('span', { class: 'label-lg' }, 'Active huddles')),
  h('span', { class: 'label-sm text-muted tabular' }, s.activeCalls.length));
}
