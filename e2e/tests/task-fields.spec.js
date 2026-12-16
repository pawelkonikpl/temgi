// Priority and labels in the UI (.github/task/task-fields.md, P18-P22).
import { test, expect } from '@playwright/test';
import { apiPost, createBoard, unique } from './helpers.js';

async function openTask(page, slug, task) {
  await page.goto(`/#/boards/${slug}`);
  await page.locator(`[data-key="${task.key}"]`).click();
  await expect(page).toHaveURL(new RegExp(`#/tasks/${task.key}$`));
}

test('changing the priority shows a badge on the board card', async ({ page }) => {
  const slug = unique('f');
  await createBoard(page.request, slug);
  const task = await apiPost(page.request, '/tasks', { board: slug, title: 'Crash on start' });
  await openTask(page, slug, task);
  await page.getByLabel('Priority').selectOption('high');
  await expect.poll(async () => (await (await page.request.get(`/tasks/${task.key}`)).json()).priority)
    .toBe('high');
  await page.goto(`/#/boards/${slug}`);
  await expect(page.locator(`[data-key="${task.key}"] .priority-badge`)).toHaveText(/High/);
});

test('adding the same label twice keeps one chip', async ({ page }) => {
  const slug = unique('f');
  await createBoard(page.request, slug);
  const task = await apiPost(page.request, '/tasks', { board: slug, title: 'Labels' });
  await openTask(page, slug, task);
  const add = page.getByLabel('Add label');
  await add.fill('Bug');
  await add.press('Enter');
  await expect(page.getByRole('button', { name: 'Remove label bug' })).toBeVisible();
  await page.getByLabel('Add label').fill('bug');
  await page.getByLabel('Add label').press('Enter');
  await expect.poll(async () => (await (await page.request.get(`/tasks/${task.key}`)).json()).labels)
    .toEqual(['bug']);
  await expect(page.getByRole('button', { name: /^Remove label / })).toHaveCount(1);
});

test('an invalid label shows an error and changes nothing', async ({ page }) => {
  const slug = unique('f');
  await createBoard(page.request, slug);
  const task = await apiPost(page.request, '/tasks', { board: slug, title: 'Bad label' });
  await openTask(page, slug, task);
  await page.getByLabel('Add label').fill('ui/ux');
  await page.getByLabel('Add label').press('Enter');
  await expect(page.getByText(/invalid label 'ui\/ux'/)).toBeVisible();
  expect((await (await page.request.get(`/tasks/${task.key}`)).json()).labels).toEqual([]);
});

test('search matches labels and a card shows three chips plus the rest', async ({ page }) => {
  const slug = unique('f');
  await createBoard(page.request, slug);
  const many = await apiPost(page.request, '/tasks', {
    board: slug, title: 'Many labels', labels: ['frontend', 'a', 'b', 'c', 'd'],
  });
  await apiPost(page.request, '/tasks', { board: slug, title: 'Backend only', labels: ['api'] });
  await page.goto(`/#/boards/${slug}`);
  const card = page.locator(`[data-key="${many.key}"]`);
  await expect(card.locator('.label-chip')).toHaveText(['frontend', 'a', 'b', '+2']);
  await page.getByRole('searchbox', { name: 'Search tickets' }).fill('frontend');
  await expect(card).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Backend only' })).toBeHidden();
});

test('the ticket form sets the priority', async ({ page }) => {
  const slug = unique('f');
  await createBoard(page.request, slug);
  await page.goto(`/#/boards/${slug}`);
  await page.getByRole('button', { name: 'Create ticket' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByLabel('Title').fill('Urgent fix');
  await expect(dialog.getByLabel('Priority')).toHaveValue('medium');
  await dialog.getByLabel('Priority').selectOption('urgent');
  await dialog.getByRole('button', { name: 'Create ticket' }).click();
  await expect(page.locator('.card', { hasText: 'Urgent fix' }).locator('.priority-badge')).toHaveText(/Urgent/);
});
