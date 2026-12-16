// Shared steps: signing in through the Keycloak form and seeding data through the REST API
// with the page's own session cookie (state-changing requests need the X-CSRF header).
import { expect } from '@playwright/test';

/** Signs in on the Keycloak login form; the password of every demo user is its name. */
export async function signIn(page, user) {
  await page.getByRole('button', { name: 'Sign in' }).click();
  await page.locator('#username').fill(user);
  await page.locator('#password').fill(user);
  await page.locator('#kc-login').click();
}

/** A name no other test run has used, so tests can share one database. */
export function unique(prefix) {
  return `${prefix}-${Date.now().toString(36)}${Math.floor(Math.random() * 1e4)}`;
}

/** POSTs JSON as the signed-in user and returns the parsed reply. */
export async function apiPost(request, path, data) {
  const res = await request.post(path, { data, headers: { 'x-csrf': '1' } });
  expect(res.ok(), `${path}: ${res.status()} ${await res.text()}`).toBeTruthy();
  return res.json();
}

/** Creates a board with To Do / Doing / Done columns, optionally linked to a channel. */
export async function createBoard(request, slug, channel) {
  return apiPost(request, '/boards', {
    slug, name: `Board ${slug}`, channel,
    columns: [{ key: 'todo', name: 'To Do' }, { key: 'doing', name: 'Doing' }, { key: 'done', name: 'Done' }],
  });
}
