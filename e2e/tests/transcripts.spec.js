// Huddle transcription in the UI (.github/task/transcripts.md). Needs Temgi started against the
// fake speech server (e2e/fake-speech.mjs, see "Tests" in the README); CI does that.
import { test, expect } from '@playwright/test';
import { apiPost, createBoard, signIn, unique } from './helpers.js';

// Fixed answers of e2e/fake-speech.mjs.
const SPOKEN = 'We agreed to ship the login fix on Friday.';
const NOTES_LINE = 'The team planned the login fix.';

test.use({
  permissions: ['microphone', 'camera'],
  launchOptions: { args: ['--use-fake-ui-for-media-stream', '--use-fake-device-for-media-stream'] },
});

test.beforeEach(async ({ page }) => {
  const config = await (await page.request.get('/call-config')).json();
  test.skip(!config.transcription?.enabled, 'Temgi runs without STT_URL and OLLAMA_URL (see README "Tests")');
});

async function seed(page) {
  const channel = unique('t');
  await apiPost(page.request, '/channels', { name: channel });
  const slug = unique('tb');
  await createBoard(page.request, slug, channel);
  const task = await apiPost(page.request, '/tasks', { board: slug, title: 'Login fix' });
  return { channel, task };
}

/** The chat has no live updates yet, so reload the channel until the notes are posted. */
async function waitForNotes(page, channel) {
  const notes = page.locator('.message').filter({ hasText: 'Huddle transcript' });
  await expect(async () => {
    await page.goto(`/#/channels/${channel}`);
    await page.reload();
    await expect(notes).toContainText(NOTES_LINE, { timeout: 2_000 });
  }).toPass({ timeout: 30_000 });
  return notes;
}

async function transcribeShortHuddle(page, channel) {
  await page.goto(`/#/channels/${channel}/call`);
  await page.getByRole('button', { name: 'Transcribe' }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Transcription on · started by Ala Nowak' })).toBeVisible();
  await page.waitForTimeout(2_000); // let the fake microphone record something
  await page.getByRole('button', { name: 'Stop transcribing' }).click();
  await expect(page.getByRole('button', { name: 'Transcribe' })).toBeVisible();
  await page.getByRole('button', { name: 'Leave huddle' }).click();
}

test('a transcribed huddle posts notes with a link to the full transcript', async ({ page }) => {
  const { channel } = await seed(page);
  await transcribeShortHuddle(page, channel);

  const notes = await waitForNotes(page, channel);
  await notes.getByRole('button', { name: 'Open transcript' }).click();
  const dialog = page.getByRole('dialog', { name: 'Huddle transcript' });
  await expect(dialog).toContainText('Done');
  await expect(dialog).toContainText(`Ala Nowak ${SPOKEN}`);
  await dialog.getByRole('button', { name: 'Close' }).click();
  await expect(dialog).toBeHidden();
});

test('everyone in the huddle sees the banner and each speaker is transcribed under their own name', async ({ page, browser }) => {
  const { channel } = await seed(page);
  await page.goto(`/#/channels/${channel}/call`);
  await expect(page.getByRole('button', { name: 'Transcribe' })).toBeEnabled();

  const bartekContext = await browser.newContext({ storageState: { cookies: [], origins: [] }, permissions: ['microphone', 'camera'] });
  const bartek = await bartekContext.newPage();
  await bartek.goto('/');
  await signIn(bartek, 'bartek');
  await expect(bartek.getByRole('button', { name: 'Sign out' })).toBeVisible();
  await bartek.goto(`/#/channels/${channel}/call`);
  await expect(bartek.getByText('2 participants')).toBeVisible();

  await page.getByRole('button', { name: 'Transcribe' }).click();
  const banner = 'Transcription on · started by Ala Nowak';
  await expect(bartek.getByRole('status').filter({ hasText: banner })).toBeVisible();
  await bartek.waitForTimeout(2_000);
  await page.getByRole('button', { name: 'Stop transcribing' }).click();
  await expect(bartek.getByRole('button', { name: 'Transcribe' })).toBeVisible();
  await bartek.getByRole('button', { name: 'Leave huddle' }).click();
  await page.getByRole('button', { name: 'Leave huddle' }).click();

  const notes = await waitForNotes(page, channel);
  await expect(notes).toContainText('Ala Nowak');
  await expect(notes).toContainText('Bartek Wiśniewski');
  await notes.getByRole('button', { name: 'Open transcript' }).click();
  const dialog = page.getByRole('dialog', { name: 'Huddle transcript' });
  await expect(dialog).toContainText(`Ala Nowak ${SPOKEN}`);
  await expect(dialog).toContainText(`Bartek Wiśniewski ${SPOKEN}`);
  await bartekContext.close();
});

test('a finished transcript can be pinned to a ticket and opened from it', async ({ page }) => {
  const { channel, task } = await seed(page);
  await transcribeShortHuddle(page, channel);
  await waitForNotes(page, channel);

  await page.goto(`/#/tasks/${task.key}`);
  const panel = page.getByRole('region', { name: 'Huddle transcripts' });
  await expect(panel).toContainText('No huddle transcript is pinned');
  await panel.getByRole('button', { name: 'Pin transcript' }).click();
  await panel.getByLabel('Transcript to pin').selectOption({ index: 1 });
  await expect(panel).toContainText(NOTES_LINE);
  await panel.getByRole('button', { name: /Open$/ }).click();
  await expect(page.getByRole('dialog', { name: 'Huddle transcript' })).toContainText(SPOKEN);

  const context = await (await page.request.get(`/tasks/${task.key}/context`)).json();
  expect(context.transcripts).toHaveLength(1);
});

test('the transcribe button is offered only inside a huddle and nothing is recorded before it is pressed', async ({ page }) => {
  const { channel } = await seed(page);
  await page.goto(`/#/channels/${channel}/call`);
  await expect(page.getByRole('button', { name: 'Transcribe' })).toBeEnabled();
  await expect(page.getByRole('status').filter({ hasText: 'Transcription on' })).toHaveCount(0);
  const list = await (await page.request.get(`/channels/${channel}/transcripts`)).json();
  expect(list).toEqual([]);
  await page.getByRole('button', { name: 'Leave huddle' }).click();
});
