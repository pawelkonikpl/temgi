// Presence use cases: stay connected as the signed-in user, publish my status,
// switch to Away when idle and to In huddle while in a call.
import { openPresence, type PresenceConnection, type PresenceMessage, type PresenceUpdate } from '../../lib/presence/socket';
import { watchIdle } from '../../lib/presence/idle';
import { saveMyStatus, type ChosenStatus } from '../../lib/presence/my-status';
import { useCallStore } from '../../store/call';
import { sortPresence, usePresenceStore } from '../../store/presence';

const IDLE_MS = 10 * 60_000;
const RETRY_MIN_MS = 2_000;
const RETRY_MAX_MS = 30_000;

let socket: PresenceConnection | null = null;
let autoAway = false;

/** What this tab tells the server right now. */
function currentUpdate(): PresenceUpdate {
  const { myStatus } = usePresenceStore.getState();
  return {
    status: autoAway ? 'away' : myStatus.status,
    text: myStatus.text,
    in_huddle: useCallStore.getState().call?.status === 'live',
  };
}

function publish(): void {
  socket?.send(currentUpdate());
}

/** Saves and publishes the status I chose; clears auto-away. */
export function setMyStatus(status: ChosenStatus, text: string): void {
  const myStatus = { status, text: text.trim() };
  saveMyStatus(myStatus);
  autoAway = false;
  usePresenceStore.setState({ myStatus });
  publish();
}

function onMessage(msg: PresenceMessage, resetRetry: () => void): void {
  const { users } = usePresenceStore.getState();
  if (msg.type === 'snapshot') {
    resetRetry();
    usePresenceStore.setState({ users: sortPresence(msg.users) });
  } else if (msg.type === 'presence') {
    usePresenceStore.setState({ users: sortPresence([...users.filter((u) => u.id !== msg.user.id), msg.user]) });
  } else if (msg.type === 'offline') {
    usePresenceStore.setState({ users: users.filter((u) => u.id !== msg.id) });
  } else if (msg.type === 'error') {
    console.warn('presence:', msg.code, msg.message);
  }
}

/** Connects while the app is signed in (reconnecting with backoff); returns the stop function. */
export function startPresence(): () => void {
  let retryMs = RETRY_MIN_MS;
  let retryTimer: ReturnType<typeof setTimeout> | undefined;

  const connect = () => {
    socket = openPresence(currentUpdate(), {
      onMessage: (msg) => onMessage(msg, () => { retryMs = RETRY_MIN_MS; }),
      onClose: () => {
        socket = null;
        usePresenceStore.setState({ users: [] });
        retryTimer = setTimeout(connect, retryMs);
        retryMs = Math.min(retryMs * 2, RETRY_MAX_MS);
      },
    });
  };
  const stopIdle = watchIdle(IDLE_MS, {
    onIdle: () => { if (usePresenceStore.getState().myStatus.status !== 'away') { autoAway = true; publish(); } },
    onActive: () => { if (autoAway) { autoAway = false; publish(); } },
  });
  const stopCallWatch = useCallStore.subscribe((s, prev) => { if (s.call !== prev.call) publish(); });
  const closeSocket = () => socket?.close();
  window.addEventListener('pagehide', closeSocket);
  connect();

  return () => {
    clearTimeout(retryTimer);
    stopIdle();
    stopCallWatch();
    window.removeEventListener('pagehide', closeSocket);
    closeSocket();
    socket = null;
    usePresenceStore.setState({ users: [] });
  };
}
