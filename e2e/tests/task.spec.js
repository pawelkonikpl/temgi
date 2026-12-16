// The ticket view: details, acceptance criteria and comments (.github/task/ticket-detail.md).
import { test, expect } from '@playwright/test';
import { apiPost, createBoard, unique } from './helpers.js';

test.beforeEach(async ({ page }) => {
  const slug = unique('t');
  await createBoard(page.request, slug);
  const task = await apiPost(page.request, '/tasks', { board: slug, title: 'Quantize vectors' });
  await page.goto(`/#/boards/${slug}`);
  await page.locator(`[data-key="${task.key}"]`).click();
  await expect(page).toHaveURL(new RegExp(`#/tasks/${task.key}$`));
  test.info().annotations.push({ type: 'task', description: task.key });
});

test('opening a card shows the ticket and its status can change', async ({ page }) => {
  await expect(page.getByRole('heading', { name: 'Quantize vectors' })).toBeVisible();
  await page.getByLabel('Status', { exact: true }).selectOption('done');
  const key = test.info().annotations.find((a) => a.type === 'task').description;
  await expect.poll(async () => (await (await page.request.get(`/tasks/${key}`)).json()).status)
    .toBe('done');
});

test('adds and ticks an acceptance criterion', async ({ page }) => {
  await page.getByLabel('New acceptance criterion').fill('Recall within 0.4%');
  await page.getByRole('button', { name: 'Add', exact: true }).click();
  const box = page.getByRole('checkbox', { name: 'Recall within 0.4%' });
  await expect(box).toBeVisible();
  await box.check();
  await expect(box).toBeChecked();
});

test('posts a comment signed by the current user', async ({ page }) => {
  await page.getByPlaceholder('Write a comment...').fill('Soak test passed');
  await page.getByRole('button', { name: 'Post comment' }).click();
  const comments = page.locator('.panel', { has: page.getByRole('heading', { name: 'Comments' }) });
  await expect(comments.getByText('Soak test passed')).toBeVisible();
  await expect(comments.getByText('Ala Nowak').first()).toBeVisible();
});
