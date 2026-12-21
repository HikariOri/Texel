import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { startPreviewServer, themePresets } from '../../packages/texel/dist/index.js';

test('Pages serves the docs and a separate playground under the project path', async ({page}) => {
  test.setTimeout(120000);
  const origin = 'https://example.test/Texel';
  execFileSync(process.execPath, ['scripts/build-pages.mjs'], {
    env: {...process.env, TEXEL_PAGES_URL: origin},
  });
  const server = await startPreviewServer({rootDir: 'target/pages', port: 0});
  try {
    const missing = [];
    page.on('response', r => {
      if (r.url().startsWith(server.url) && !r.ok()) missing.push(r.url());
    });
    await page.goto(server.url);
    const entry = page.getByRole('link', {name: 'Playground', exact: true});
    await expect(entry).toBeVisible({timeout: 2000});
    await expect(page.locator('.tx-preset-trigger')).toHaveCount(0);
    await page.locator('.tx-lead a[href^="books/"]').first().click();
    await page.locator('.tx-contents a').first().click();
    await expect(entry).toBeVisible();
    await entry.click();
    await expect(page).toHaveURL(server.url+'playground/index.html');
    await page.goto(server.url+'playground/');
    await expect(page.locator('link[rel=canonical]')).toHaveAttribute('href',origin+'/playground/index.html');
    await expect(page.locator('[data-choice]')).toHaveCount(Object.keys(themePresets).length);
    await page.locator('.tx-preset-trigger').click();
    await page.locator('[data-choice=folio]').click();
    await page.locator('[data-nav=syntax]').click();
    await expect(page.locator('html')).toHaveAttribute('data-preset','folio');
    await expect(page.locator('.tx-catalog')).toBeVisible();
    await expect(page.locator('link[rel=canonical]')).toHaveAttribute('href',origin+'/playground/books/syntax/index.html');
    for (const feed of ['rss.xml','atom.xml']) {
      const response = await page.request.get(server.url+'playground/'+feed);
      expect(response.ok()).toBeTruthy();
      expect(await response.text()).toContain(origin+'/playground/blog/');
    }
    expect(missing).toEqual([]);
  } finally {
    await server.close();
  }
});
