import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir: '.',
  testIgnore: ['**/target/**', '**/node_modules/**'],
  testMatch: ['tests/m37/*.spec.js', 'tests/m38/*.spec.js', 'tests/m39/*.spec.js', 'tests/m41/*.spec.js', 'tests/m43/*.spec.js', 'tests/m44/*.spec.js', 'tests/m46/*.spec.js'],
  timeout: 30000,
  workers: 1,
  use: { channel: process.platform === 'win32' ? 'msedge' : undefined },
  webServer: { command: 'node tests/browser/server.mjs', port: 18765, reuseExistingServer: false },
});
