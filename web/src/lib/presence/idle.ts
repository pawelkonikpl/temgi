// Detects a user who left the tab: no input, or the tab hidden, for longer than `limitMs`.

const EVENTS = ['pointermove', 'pointerdown', 'keydown', 'touchstart', 'wheel'];
const CHECK_MS = 15_000;

interface IdleHandlers {
  onIdle: () => void;
  onActive: () => void;
}

/** Calls `onIdle()` once the user has been idle for `limitMs`, and `onActive()` on the next input. Returns a stop function. */
export function watchIdle(limitMs: number, { onIdle, onActive }: IdleHandlers): () => void {
  let last = Date.now();
  let idle = false;
  const active = () => {
    last = Date.now();
    if (idle) { idle = false; onActive(); }
  };
  // A hidden tab gets no input events, so the same clock covers "hidden for 10 minutes";
  // coming back to the tab counts as activity.
  const visibility = () => { if (!document.hidden) active(); };
  for (const name of EVENTS) window.addEventListener(name, active, { passive: true });
  document.addEventListener('visibilitychange', visibility);
  const timer = setInterval(() => {
    if (!idle && Date.now() - last >= limitMs) { idle = true; onIdle(); }
  }, CHECK_MS);
  return () => {
    for (const name of EVENTS) window.removeEventListener(name, active);
    document.removeEventListener('visibilitychange', visibility);
    clearInterval(timer);
  };
}
