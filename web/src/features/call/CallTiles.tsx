// Participant tiles and the shared-screen stage of the huddle view.
import { useCallback, useState } from 'react';
import type { CallParticipant } from '../../lib/call/session';
import { Icon, IconWithFallback } from '../../components/Icon';
import { initials } from '../../lib/text';
import { Video } from './Video';

/** The participant whose screen the stage shows: the one who started sharing last. */
export function presenter(everyone: CallParticipant[]): CallParticipant | null {
  return everyone.filter((p) => p.sharing).sort((a, b) => (b.sharedAt ?? 0) - (a.sharedAt ?? 0))[0] ?? null;
}

export function Stage({ participant: p }: { participant: CallParticipant }) {
  const [video, setVideo] = useState<HTMLVideoElement | null>(null);
  const [size, setSize] = useState('');
  const onElement = useCallback((el: HTMLVideoElement | null) => setVideo(el), []);
  const updateSize = () => setSize(video?.videoWidth ? `${video.videoWidth}×${video.videoHeight}` : '');
  return (
    <section className="call-stage" aria-label="Shared screen">
      <div className="call-stage-bar">
        <div className="call-stage-who">
          <Icon name="present_to_all" className="text-secondary" />
          <span className="label-lg">{p.self ? 'You are sharing' : `${p.name} is sharing`}</span>
        </div>
        <div className="call-stage-tools">
          <span className="label-sm text-emerald tabular">{size}</span>
          {p.screen && (
            <button
              className="icon-btn" type="button" aria-label="Fullscreen screen share" title="Fullscreen"
              onClick={() => void video?.requestFullscreen()}
            >
              <IconWithFallback name="fullscreen" fallback="⛶" />
            </button>
          )}
        </div>
      </div>
      <div className="call-stage-screen">
        {p.screen
          ? <Video stream={p.screen} muted className="call-stage-video" onElement={onElement} onResize={updateSize} onLoadedMetadata={updateSize} />
          : <p className="body-sm call-stage-wait">Connecting to the shared screen…</p>}
      </div>
    </section>
  );
}

export function Tiles({ everyone }: { everyone: CallParticipant[] }) {
  return (
    <section className="call-tiles" aria-label="Call participants">
      {everyone.map((p) => <Tile key={p.peer_id} participant={p} />)}
    </section>
  );
}

function Tile({ participant: p }: { participant: CallParticipant }) {
  const showVideo = p.cam && !!p.camera;
  return (
    <div className={`call-tile${p.sharing ? ' is-sharing' : ''}`} data-peer={p.peer_id}>
      <div className="call-video">
        {/* Remote audio plays through this element, so it stays in the page even when the camera is off. */}
        {p.camera && <Video stream={p.camera} muted={p.self} className={p.self ? 'mirror' : ''} hidden={!showVideo} />}
        {!showVideo && <span className="avatar call-avatar" aria-hidden="true">{initials(p.name)}</span>}
        <span className={`call-mic${p.mic ? '' : ' off'}`} title={p.mic ? 'Microphone on' : 'Muted'}>
          <IconWithFallback name={p.mic ? 'mic' : 'mic_off'} fallback={p.mic ? '🎙' : '×'} />
        </span>
      </div>
      <div className="call-tile-meta">
        <p className="label-lg truncate">{p.self ? `${p.name} (You)` : p.name}</p>
        <p className={`label-sm ${p.sharing ? 'text-secondary' : 'text-muted'}`}>{tileStatus(p)}</p>
      </div>
    </div>
  );
}

function tileStatus(p: CallParticipant): string {
  if (!p.self && !p.connected) return 'Connecting…';
  if (p.sharing) return 'Sharing screen';
  if (!p.mic) return 'Muted';
  if (p.cam) return 'Camera on';
  return 'Listening';
}
