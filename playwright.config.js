import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir: '.',
  testIgnore: ['**/target/**', '**/node_modules/**', '**/web/**'],
  testMatch: ['tests/m1/*.spec.js', 'tests/m2/*.spec.js', 'tests/m3/*.spec.js', 'tests/m4/*.spec.js', 'tests/m5/*.spec.js', 'tests/m28/*.spec.js', 'tests/m30/*.spec.js', 'tests/m31/*.spec.js', 'tests/m32a/*.spec.js', 'tests/m32b/*.spec.js', 'tests/m33/*.spec.js', 'tests/m34/*.spec.js', 'tests/m37/*.spec.js', 'tests/m38/*.spec.js', 'tests/browser/publication.spec.js'],
  timeout: 30000,
  workers: 1,
  use: { channel: process.platform === 'win32' ? 'msedge' : undefined },
  webServer: { command: 'node tests/browser/server.mjs', port: 18765, reuseExistingServer: false },
});
