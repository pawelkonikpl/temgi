// Board, ticket creation, moving between columns and search (.github/task/board-ui.md).
import { test, expect } from '@playwright/test';
import { apiPost, createBoard, unique } from './helpers.js';

test('creates a ticket from the board and shows it in the first column', async ({ page }) => {
  const slug = unique('b');
  await createBoard(page.request, slug);
  await page.goto(`/#/boards/${slug}`);
  await page.getByRole('button', { name: 'Create ticket' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByLabel('Title').fill('Write the release notes');
  await dialog.getByRole('button', { name: 'Create ticket' }).click();
  await expect(dialog).toBeHidden();
  const todo = page.getByRole('region', { name: 'To Do' });
  await expect(todo.getByRole('heading', { name: 'Write the release notes' })).toBeVisible();
});

test('an empty title keeps the dialog open', async ({ page }) => {
  const slug = unique('b');
  await createBoard(page.request, slug);
  await page.goto(`/#/boards/${slug}`);
  await page.getByRole('button', { name: 'Create ticket' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('button', { name: 'Create ticket' }).click();
  await expect(dialog).toBeVisible();
});

test('dragging a card to another column changes its status', async ({ page }) => {
  const slug = unique('b');
  await createBoard(page.request, slug);
  const task = await apiPost(page.request, '/tasks', { board: slug, title: 'Drag me' });
  await page.goto(`/#/boards/${slug}`);
  const card = page.locator(`[data-key="${task.key}"]`);
  await card.dragTo(page.getByRole('region', { name: 'Doing' }));
  await expect(page.getByRole('region', { name: 'Doing' }).locator(`[data-key="${task.key}"]`)).toBeVisible();
  await expect.poll(async () => (await (await page.request.get(`/tasks/${task.key}`)).json()).status)
    .toBe('doing');
});

test('search narrows the board to matching tickets', async ({ page }) => {
  const slug = unique('b');
  await createBoard(page.request, slug);
  await apiPost(page.request, '/tasks', { board: slug, title: 'Alpha feature' });
  await apiPost(page.request, '/tasks', { board: slug, title: 'Beta bug' });
  await page.goto(`/#/boards/${slug}`);
  await page.getByRole('searchbox', { name: 'Search tickets' }).fill('alpha');
  await expect(page.getByRole('heading', { name: 'Alpha feature' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Beta bug' })).toBeHidden();
});
