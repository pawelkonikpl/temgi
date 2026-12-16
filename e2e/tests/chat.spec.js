// Channels: posting, the signed-in author and inline ticket previews (.github/task/board-ui.md).
import { test, expect } from '@playwright/test';
import { apiPost, createBoard, unique } from './helpers.js';

test('a message appears with the signed-in author', async ({ page }) => {
  const name = unique('c');
  await apiPost(page.request, '/channels', { name });
  await page.goto(`/#/channels/${name}`);
  await page.getByPlaceholder(`Message #${name}`).fill('Hello from Playwright');
  await page.getByRole('button', { name: 'Send' }).click();
  const message = page.locator('article, li, .message').filter({ hasText: 'Hello from Playwright' }).last();
  await expect(message).toBeVisible();
  await expect(message).toContainText('Ala Nowak');
});

test('mentioning a ticket of the linked board shows its preview', async ({ page }) => {
  const name = unique('c');
  await apiPost(page.request, '/channels', { name });
  const board = await createBoard(page.request, unique('b'), name);
  const task = await apiPost(page.request, '/tasks', { board: board.slug, title: 'Preview me' });
  await page.goto(`/#/channels/${name}`);
  await page.getByPlaceholder(`Message #${name}`).fill(`Can someone look at ${task.key}?`);
  await page.getByRole('button', { name: 'Send' }).click();
  await expect(page.locator('.ticket-preview').getByText('Preview me')).toBeVisible();
  await page.getByRole('button', { name: 'Open ticket' }).click();
  await expect(page).toHaveURL(new RegExp(`#/tasks/${task.key}$`));
});

test('a ticket key in a message links to the ticket', async ({ page }) => {
  const name = unique('c');
  await apiPost(page.request, '/channels', { name });
  const task = await apiPost(page.request, '/tasks', { board: 'default', title: 'Linked by key' });
  await page.goto(`/#/channels/${name}`);
  await page.getByPlaceholder(`Message #${name}`).fill(`See ${task.key}`);
  await page.getByRole('button', { name: 'Send' }).click();
  await page.getByRole('button', { name: task.key, exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`#/tasks/${task.key}$`));
});
