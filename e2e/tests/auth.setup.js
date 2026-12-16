// Signs in once as ala and saves the session for the other tests.
import { test as setup, expect } from '@playwright/test';
import { signIn } from './helpers.js';

setup('sign in as ala', async ({ page }) => {
  await page.goto('/');
  await signIn(page, 'ala');
  await expect(page.getByRole('button', { name: 'Sign out' })).toBeVisible();
  await page.context().storageState({ path: '.auth/ala.json' });
});
