// Bottom control dock of the huddle view: mic, camera, screen share, transcription, new ticket, leave.
import { useState } from 'react';
import type { Board } from '../../api/types';
import { Icon } from '../../components/Icon';
import type { LiveCall } from '../../lib/call/session';
import { TaskFormDialog } from '../board/TaskFormDialog';
import { createTicket, toggleCam, toggleMic, toggleScreen, toggleTranscription } from './actions';

interface CallDockProps {
  call: LiveCall;
  /** The board linked to the huddle's channel; tickets are created there. */
  board: Board | null;
  onLeave: () => void;
}

export function CallDock({ call, board, onLeave }: CallDockProps) {
  const { me, transcription: t } = call;
  const [creating, setCreating] = useState(false);
  let transcribeHint: string | false = false;
  if (!t.enabled) transcribeHint = 'Transcription is not set up on this server';
  else if (!me.hasAudio && !t.on) transcribeHint = 'No microphone access';
  const canShare = typeof navigator.mediaDevices.getDisplayMedia === 'function';

  return (
    <div className="call-dock-wrap">
      <div className="call-dock" role="toolbar" aria-label="Call controls">
        <DockButton icon={me.mic ? 'mic' : 'mic_off'} label={me.mic ? 'Mute' : 'Unmute'} onClick={toggleMic}
          disabledHint={!me.hasAudio && 'No microphone access'} />
        <DockButton icon={me.cam ? 'videocam' : 'videocam_off'} label={me.cam ? 'Camera' : 'Camera off'} onClick={toggleCam}
          disabledHint={!me.hasVideo && 'No camera access'} />
        <DockButton icon={me.sharing ? 'stop_screen_share' : 'screen_share'} label={me.sharing ? 'Stop sharing' : 'Share screen'}
          onClick={() => void toggleScreen()} variant="blue"
          disabledHint={!canShare && 'Screen sharing is not supported in this browser'} />
        <DockButton icon={t.on ? 'subtitles_off' : 'subtitles'} label={t.on ? 'Stop transcribing' : 'Transcribe'}
          onClick={() => void toggleTranscription()} disabledHint={transcribeHint} />
        <DockButton icon="add_task" label="New ticket" onClick={() => setCreating(true)}
          disabledHint={!board && 'Link a board to this channel to create tickets from the huddle'} />
        <DockButton icon="call_end" label="Leave huddle" onClick={onLeave} variant="danger" />
      </div>
      {creating && board && (
        <TaskFormDialog
          board={board} title={`New ticket on ${board.name}`} withPriority={false}
          onSubmit={createTicket} onClose={() => setCreating(false)}
        />
      )}
    </div>
  );
}

interface DockButtonProps {
  icon: string;
  label: string;
  onClick: () => void;
  variant?: 'blue' | 'danger';
  /** Why the button is disabled; false when it is enabled. */
  disabledHint?: string | false;
}

function DockButton({ icon, label, onClick, variant, disabledHint = false }: DockButtonProps) {
  return (
    <button
      className={`call-btn${variant ? ` call-btn-${variant}` : ''}`} type="button" onClick={onClick}
      disabled={!!disabledHint} title={disabledHint || undefined}
    >
      <Icon name={icon} /><span className="label-md">{label}</span>
    </button>
  );
}
