// Huddle media through the embedded TURN server (.github/task/turn.md, T11). Needs Temgi with
// TURN_SECRET and TURN_PUBLIC_IP set to this machine's own non-loopback address (Chrome sends
// from it once camera access is granted), see README "Tests"; CI does that.
import { test, expect } from '@playwright/test';
import { apiPost, signIn, unique } from './helpers.js';

test.use({
  permissions: ['microphone', 'camera'],
  launchOptions: { args: ['--use-fake-ui-for-media-stream', '--use-fake-device-for-media-stream'] },
});

// Forces every connection through TURN and keeps the connections for inspection.
function forceRelay() {
  const Native = window.RTCPeerConnection;
  window.__pcs = [];
  window.RTCPeerConnection = function RelayOnly(config = {}) {
    const pc = new Native({ ...config, iceTransportPolicy: 'relay' });
    window.__pcs.push(pc);
    return pc;
  };
  window.RTCPeerConnection.prototype = Native.prototype;
}

const remoteVideoPlays = () => [...document.querySelectorAll('video')].some((v) => !v.muted && v.videoWidth > 0);

const usesRelay = async () => {
  for (const pc of window.__pcs) {
    const stats = [...(await pc.getStats()).values()];
    const pair = stats.find((s) => s.type === 'candidate-pair' && s.nominated && s.state === 'succeeded');
    const local = pair && stats.find((s) => s.id === pair.localCandidateId);
    if (local?.candidateType === 'relay') return true;
  }
  return false;
};

test.beforeEach(async ({ page }) => {
  const config = await (await page.request.get('/call-config')).json();
  test.skip(!config.ice_servers.some((s) => s.credential), 'Temgi runs without TURN_SECRET and TURN_PUBLIC_IP (see README "Tests")');
});

test('two people forced through TURN see each other', async ({ page, browser }) => {
  const channel = unique('turn');
  await apiPost(page.request, '/channels', { name: channel });

  await page.addInitScript(forceRelay);
  await page.goto(`/#/channels/${channel}/call`);
  await expect(page.getByRole('button', { name: 'Leave huddle' })).toBeVisible();

  const context = await browser.newContext({ storageState: { cookies: [], origins: [] }, permissions: ['microphone', 'camera'] });
  const bartek = await context.newPage();
  await bartek.addInitScript(forceRelay);
  await bartek.goto('/');
  await signIn(bartek, 'bartek');
  await expect(bartek.getByRole('button', { name: 'Sign out' })).toBeVisible();
  await bartek.goto(`/#/channels/${channel}/call`);

  await expect.poll(() => page.evaluate(remoteVideoPlays), { timeout: 15_000 }).toBe(true);
  await expect.poll(() => bartek.evaluate(remoteVideoPlays), { timeout: 15_000 }).toBe(true);
  expect(await page.evaluate(usesRelay)).toBe(true);

  await bartek.getByRole('button', { name: 'Leave huddle' }).click();
  await page.getByRole('button', { name: 'Leave huddle' }).click();
  await context.close();
});
