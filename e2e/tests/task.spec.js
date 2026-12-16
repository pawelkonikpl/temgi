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

test('the ticket bar shows the key and follows the status chosen in Details', async ({ page }) => {
  const key = test.info().annotations.find((a) => a.type === 'task').description;
  const bar = page.locator('.ticket-bar');
  await expect(bar.getByText(key, { exact: true })).toBeVisible();
  await expect(bar.locator('.pill-status')).toHaveText('To Do');
  await page.getByLabel('Status', { exact: true }).selectOption('doing');
  await expect(bar.locator('.pill-status')).toHaveText('Doing');
  await expect(bar.getByRole('link', { name: /board$/ })).toBeVisible();
});

test('priority shows as a pill and labels as chips under their heading', async ({ page }) => {
  const priority = page.getByLabel('Priority');
  await expect(priority).toHaveClass(/priority-pill-medium/);
  await priority.selectOption('high');
  await expect(page.getByLabel('Priority')).toHaveClass(/priority-pill-high/);
  await page.getByLabel('Add label').fill('latency');
  await page.getByLabel('Add label').press('Enter');
  await expect(page.locator('.details-row-stacked .label-chip', { hasText: 'latency' })).toBeVisible();
  await expect(page.locator('.details-card')).not.toContainText(/story points/i);
});
