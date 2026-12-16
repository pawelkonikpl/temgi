// Center pane (huddle view), after the "Video Call & Screen Sharing" mockup screen:
// call header, shared-screen stage, participant tiles and the control dock.
// Opening the view joins the huddle; leaving the view leaves it.
import { useEffect, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { useBoards, useChannels } from '../../api/queries';
import type { Board } from '../../api/types';
import { Icon } from '../../components/Icon';
import type { LiveCall } from '../../lib/call/session';
import type { TranscriptionState } from '../../lib/call/transcription';
import { paths } from '../../lib/routes';
import { setCall, useCallStore, type CallState } from '../../store/call';
import { useUserName } from '../auth/session';
import { inviteSquad, joinCall, openCall, stopSession } from './actions';
import { CallDock } from './CallDock';
import { presenter, Stage, Tiles } from './CallTiles';

const TICK_MS = 1000;

export function CallRoute() {
  const { name = '' } = useParams();
  const channels = useChannels().data;
  const user = useUserName();
  const exists = channels?.some((c) => c.name === name);

  useEffect(() => {
    if (exists === undefined) return undefined;
    void openCall(name, { exists, userName: user });
    return () => {
      stopSession();
      setCall(null); // also forget a failed join, so another channel never shows its error
    };
  }, [name, exists, user]);

  useEffect(() => {
    window.addEventListener('pagehide', stopSession);
    return () => window.removeEventListener('pagehide', stopSession);
  }, []);

  return <CallView channel={name} />;
}

function CallView({ channel }: { channel: string }) {
  const call = useCallStore((s) => s.call);
  const board = useBoards().data?.find((b) => b.channel === channel) ?? null;
  const navigate = useNavigate();
  if (call?.status !== 'live') return <Waiting channel={call?.channel ?? channel} call={call} />;
  const everyone = [call.me, ...call.peers];
  const onStage = presenter(everyone);
  const leave = () => {
    stopSession();
    void navigate(paths.channel(call.channel));
  };
  return (
    <div className="call">
      <div className="call-body">
        <CallHeader call={call} count={everyone.length} board={board} />
        <TranscriptionBanner t={call.transcription} />
        {onStage && <Stage participant={onStage} />}
        <Tiles everyone={everyone} />
      </div>
      <CallDock call={call} board={board} onLeave={leave} />
    </div>
  );
}

function CallHeader({ call, count, board }: { call: LiveCall; count: number; board: Board | null }) {
  return (
    <div className="call-head">
      <div className="call-head-title">
        <div className="board-title">
          <h1 className="headline-lg">#{call.channel} huddle</h1>
          <LiveTimer joinedAt={call.joinedAt} />
        </div>
        <p className="body-sm text-muted">Linked to #{call.channel}{board && ` · Board: ${board.name}`}</p>
      </div>
      <div className="call-head-actions">
        <span className="pill pill-outline label-md tabular">{`${count} participant${count === 1 ? '' : 's'}`}</span>
        <button className="btn btn-secondary" type="button" onClick={() => void inviteSquad()}><Icon name="link" />Invite squad</button>
      </div>
    </div>
  );
}

/** "Live · 03:15" since joining, ticking every second. */
function LiveTimer({ joinedAt }: { joinedAt: number }) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), TICK_MS);
    return () => clearInterval(timer);
  }, []);
  const secs = Math.max(0, Math.floor((now - joinedAt) / 1000));
  const mm = String(Math.floor(secs / 60)).padStart(2, '0');
  const ss = String(secs % 60).padStart(2, '0');
  return <span className="pill call-live tabular" data-joined-at={joinedAt}>{`Live · ${mm}:${ss}`}</span>;
}

/** Everyone in the huddle sees that their own microphone is being transcribed. */
function TranscriptionBanner({ t }: { t: TranscriptionState }) {
  if (!t.on) return null;
  return (
    <div className="call-transcribing" role="status">
      <Icon name="subtitles" />
      <span className="label-lg">Transcription on · started by {t.by}</span>
      <span className="body-sm text-muted">Your microphone is transcribed while it is unmuted. Notes are posted to the channel when it stops.</span>
    </div>
  );
}

/** Everything before the call is live: asking to join, joining, or an error. */
function Waiting({ channel, call }: { channel: string; call: CallState | null }) {
  const user = useUserName().trim();
  const back = <Link className="btn btn-secondary" to={paths.channel(channel)}>Back to #{channel}</Link>;
  let body;
  if (call?.status === 'needs-name') {
    body = (
      <>
        <p className="body-md">{user ? `Ready to join the #${channel} huddle.` : 'Sign in to join the huddle.'}</p>
        <div className="call-wait-actions">
          {back}
          <button className="btn btn-blue" type="button" disabled={!user} onClick={() => void joinCall(channel, user)}>
            <Icon name="headset_mic" />Join huddle
          </button>
        </div>
      </>
    );
  } else if (call?.status === 'error') {
    body = (
      <>
        <p className="body-md call-error" role="alert">{call.error}</p>
        <div className="call-wait-actions">
          {back}
          <button className="btn btn-blue" type="button" onClick={() => void joinCall(channel, user)}>Try again</button>
        </div>
      </>
    );
  } else {
    body = <p className="body-md text-muted">Joining the huddle… allow camera and microphone if the browser asks.</p>;
  }
  return (
    <div className="call-wait">
      <Icon name="headset_mic" className="call-wait-icon" />
      <h1 className="headline-md">#{channel} huddle</h1>
      {body}
    </div>
  );
}
