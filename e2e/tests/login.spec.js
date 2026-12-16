// Login and logout through the real Keycloak (.github/task/keycloak-login.md).
import { test, expect } from '@playwright/test';
import { signIn } from './helpers.js';

test.use({ storageState: { cookies: [], origins: [] } });

test('an anonymous visitor sees the sign-in card', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Sign in to Temgi' })).toBeVisible();
});

test('signing in returns to the app and signing out ends the session', async ({ page }) => {
  await page.goto('/');
  await signIn(page, 'bartek');
  await expect(page.getByRole('button', { name: 'Sign out' })).toBeVisible();
  const me = await page.request.get('/auth/me');
  expect((await me.json()).username).toBe('bartek');

  await page.getByRole('button', { name: 'Sign out' }).click();
  await page.waitForURL((url) => !url.pathname.startsWith('/auth'));
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Sign in to Temgi' })).toBeVisible();
  expect((await page.request.get('/auth/me')).status()).toBe(401);
});

test('a wrong password keeps the user on the Keycloak form', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Sign in' }).click();
  await page.locator('#username').fill('ala');
  await page.locator('#password').fill('wrong');
  await page.locator('#kc-login').click();
  await expect(page.locator('#input-error, .kc-feedback-text, [id*="error"]').first()).toBeVisible();
  expect(new URL(page.url()).port).toBe('8080');
});
