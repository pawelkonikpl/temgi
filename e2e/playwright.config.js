// UI tests against a running Temgi (TEMGI_URL, default http://localhost:3000) that signs in
// through the dev Keycloak (docker compose up -d db keycloak, then cargo run). See "Tests" in the README.
import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './tests',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [['list'], ['html', { open: 'never' }]] : 'list',
  use: {
    baseURL: process.env.TEMGI_URL ?? 'http://localhost:3000',
    trace: 'retain-on-failure',
  },
  projects: [
    { name: 'setup', testMatch: /auth\.setup\.js/ },
    {
      name: 'chromium',
      use: { ...devices['Desktop Chrome'], storageState: '.auth/ala.json' },
      dependencies: ['setup'],
    },
  ],
});
