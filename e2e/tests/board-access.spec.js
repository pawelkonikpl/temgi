// Board settings (.github/task/board-access.md A3, A6, A17): Ala, an admin, restricts a board to
// the /design group; Bartek (in /developers) neither sees it nor gets Board settings.
import { expect, test } from '@playwright/test';
import { createBoard, signIn, unique } from './helpers.js';

test('an admin restricts a board to a group and others lose it', async ({ page, browser }) => {
  const slug = unique('secret');
  await createBoard(page.request, slug);
  await page.goto('/');
  await page.getByRole('link', { name: 'Board settings' }).click();
  await page.getByRole('list', { name: 'Boards' }).getByRole('button', { name: `Board ${slug}` }).click();
  const form = page.getByRole('form', { name: `Settings of Board ${slug}` });
  await form.getByText('Only selected groups and people').click();
  await form.getByRole('searchbox', { name: 'Search groups' }).fill('design');
  await form.getByRole('button', { name: '/design' }).click();
  await expect(form.getByRole('list', { name: 'Who has access' })).toContainText('/design');
  await form.getByRole('button', { name: 'Save' }).click();
  await expect(page.getByRole('list', { name: 'Boards' }).getByRole('button', { name: `Board ${slug}` }))
    .toContainText('1 rule');

  const context = await browser.newContext({ storageState: { cookies: [], origins: [] } });
  const bartek = await context.newPage();
  await bartek.goto('/');
  await signIn(bartek, 'bartek');
  await expect(bartek.getByRole('button', { name: 'Sign out' })).toBeVisible();
  await expect(bartek.getByRole('link', { name: 'Board settings' })).toHaveCount(0);
  await expect(bartek.getByRole('button', { name: 'Add board' })).toHaveCount(0);
  await expect(bartek.getByRole('link', { name: `Board ${slug}` })).toHaveCount(0);
  expect((await bartek.request.get(`/boards/${slug}`)).status()).toBe(404);
  await bartek.goto('/#/boards/default');
  await expect(bartek.getByRole('button', { name: 'Configure columns' })).toBeVisible();
  await expect(bartek.getByRole('button', { name: 'Link channel' })).toHaveCount(0);
  await bartek.goto('/#/admin/boards');
  await expect(bartek.getByText('Board settings are for admins.')).toBeVisible();
  await context.close();
});
