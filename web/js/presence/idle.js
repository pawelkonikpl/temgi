// Detects a user who left the tab: no input, or the tab hidden, for longer than `limitMs`.

const EVENTS = ['pointermove', 'pointerdown', 'keydown', 'touchstart', 'wheel'];
const CHECK_MS = 15_000;

/** Calls `onIdle()` once the user has been idle for `limitMs`, and `onActive()` on the next input. */
export function watchIdle(limitMs, { onIdle, onActive }) {
  let last = Date.now();
  let idle = false;
  const active = () => {
    last = Date.now();
    if (idle) { idle = false; onActive(); }
  };
  for (const name of EVENTS) window.addEventListener(name, active, { passive: true });
  // A hidden tab gets no input events, so the same clock covers "hidden for 10 minutes";
  // coming back to the tab counts as activity.
  document.addEventListener('visibilitychange', () => { if (!document.hidden) active(); });
  setInterval(() => {
    if (!idle && Date.now() - last >= limitMs) { idle = true; onIdle(); }
  }, CHECK_MS);
}
