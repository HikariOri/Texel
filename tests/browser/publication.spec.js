import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { installMathCdnRoute } from './cdn_mock.mjs';

const bin = process.env.TEXEL_BIN || path.resolve('target/debug/texel' + (process.platform === 'win32' ? '.exe' : ''));
const url = 'http://127.0.0.1:18765/examples/library/dist/';
test('academic site, NewCM and preview-only export', async ({ page }) => {
  const external = [];
  const requests = await installMathCdnRoute(page, external);
  for (const args of [[], ['--blog', 'svd']]) {
    execFileSync(bin, ['build', '--project', 'examples/library', ...args]);
  }
  await page.goto(url + 'html/index.html');
  await expect(page.locator('.tx-Books .tx-entry')).toHaveCount(1);
  await page.locator('.tx-Books .tx-entry').click();
  await page.locator('.tx-toc a[href="pages/spectral.html"]').click();
  await expect(page.locator('.tx-side')).toBeVisible();
  await expect(page.locator('.tx-outline')).toBeVisible();
  await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
  await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
  await expect(page.locator('.tx-math svg').first()).toBeVisible();
  expect(requests.some(r => r.includes('mathjax-newcm-font'))).toBeTruthy();
  await page.locator('.tx-theme-toggle').click();
  await page.goto(url + 'articles/svd/index.html');
  const ref = page.locator('.tx-unavailable').first();
  await expect(ref).not.toHaveAttribute('href', /.+/);
  await ref.hover();
  await expect(page.locator('.tx-hover-card')).toContainText('未包含');
  await expect(page.locator('.tx-hover-card svg').first()).toBeVisible();
  await page.setViewportSize({ width: 390, height: 844 });
  await ref.focus();
  await expect(page.locator('.tx-hover-card')).toBeVisible();
  expect(external).toEqual([]);
});

test('static NewCM previews work without a CDN or the target pages', async ({ page }) => {
  const external = [];
  const requests = await installMathCdnRoute(page, external);
  const args = ['build', '--project', 'examples/library', '--blog', 'svd',
    '--math-mode', 'static', '--output', 'dist/static-preview'];
  execFileSync(bin, args);
  await page.goto(url + 'static-preview/index.html');
  await expect(page.locator('.tx-math svg').first()).toBeVisible();
  await page.locator('.tx-unavailable').first().focus();
  await expect(page.locator('.tx-hover-card svg').first()).toBeVisible();
  expect(requests).toEqual([]);
  expect(external).toEqual([]);
});
