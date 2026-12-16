// Use cases of the huddle UI: open, join, leave and control the call.
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import { queryClient } from '../../api/query-client';
import type { NewTask } from '../../api/types';
import { CallSession } from '../../lib/call/session';
import { JoinError } from '../../lib/call/signaling';
import { absoluteUrl, paths } from '../../lib/routes';
import { setCall, useCallStore } from '../../store/call';
import { toast, toastError } from '../../store/toast';

const ERRORS: Record<string, string> = {
  room_full: 'Huddle is full (6/6).',
  not_found: 'This channel does not exist.',
  validation: 'The huddle refused your name. Sign in again and retry.',
  network: 'Could not reach the huddle server.',
};

let session: CallSession | null = null;

function refreshActiveCalls(): void {
  void queryClient.invalidateQueries({ queryKey: keys.activeCalls });
}

/** Opening `#/channels/<name>/call`: joins when the channel exists and the user has a name. */
export async function openCall(channel: string, { exists, userName }: { exists: boolean; userName: string }): Promise<void> {
  if (session && session.channel !== channel) stopSession();
  if (session) return;
  if (!exists) setCall({ status: 'error', channel, error: ERRORS.not_found ?? '' });
  else if (!userName.trim()) setCall({ status: 'needs-name', channel });
  else await joinCall(channel, userName);
}

export async function joinCall(channel: string, userName: string): Promise<void> {
  setCall({ status: 'joining', channel });
  try {
    const { ice_servers: iceServers, transcription } = await api.callConfig();
    const next = new CallSession({
      channel, iceServers, transcriptionConfig: transcription,
      uploadChunk: (ch, blob, startedAt, durationMs) => {
        api.uploadChunk(ch, blob, startedAt, durationMs)
          .catch((err: unknown) => console.warn('transcript chunk rejected', err));
      },
      onUpdate: (snapshot) => { if (session === next) setCall(snapshot); },
      onLost: () => {
        if (session !== next) return;
        session = null;
        setCall({ status: 'error', channel, error: 'Connection to the huddle was lost.' });
      },
    });
    session = next;
    await next.start(userName);
    if (session !== next) next.stop(); // the user navigated away while joining
  } catch (err) {
    session = null;
    const message = err instanceof JoinError ? ERRORS[err.code] ?? err.message : String(err instanceof Error ? err.message : err);
    setCall({ status: 'error', channel, error: message });
  }
  refreshActiveCalls();
}

/** Leaves the huddle and releases the devices; also runs when the call view closes. */
export function stopSession(): void {
  if (!session) return;
  session.stop();
  session = null;
  setCall(null);
  refreshActiveCalls();
}

export function toggleMic(): void {
  session?.toggleMic();
}

export function toggleCam(): void {
  session?.toggleCam();
}

export async function toggleScreen(): Promise<void> {
  try {
    await session?.toggleScreen();
  } catch (err) {
    if (!(err instanceof DOMException && err.name === 'NotAllowedError')) toastError(err, 'Screen sharing failed: ');
  }
}

/** Asks the server to switch transcription; every participant hears about it over the socket. */
export async function toggleTranscription(): Promise<void> {
  if (!session) return;
  try {
    await api.setTranscription(session.channel, !session.transcription.on);
  } catch (err) {
    toastError(err, 'Transcription: ');
  }
}

export async function inviteSquad(): Promise<void> {
  const channel = useCallStore.getState().call?.channel;
  if (!channel) return;
  const link = absoluteUrl(paths.call(channel));
  try {
    await navigator.clipboard.writeText(link);
    toast('Huddle link copied');
  } catch {
    toast(`Share this link: ${link}`);
  }
}

export async function createTicket(input: NewTask): Promise<void> {
  const task = await api.createTask(input);
  await queryClient.invalidateQueries({ queryKey: keys.allTasks });
  toast(`${task.key} created on ${input.board}`);
}
