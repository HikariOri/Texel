import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import fs from 'node:fs';
import { installMathCdnRoute } from './cdn_mock.mjs';

const bin = process.env.TEXEL_BIN || path.resolve('target/debug/texel' + (process.platform === 'win32' ? '.exe' : ''));
const url = 'http://127.0.0.1:18765/examples/library/dist/';

test('chapter layout links book, part, chapter, section and object anchors', async ({ page }) => {
  const external = [];
  await installMathCdnRoute(page, external);
  const project = 'tests/m11/fixtures/chapters';
  execFileSync(bin, ['build', '--project', project]);
  const root = 'http://127.0.0.1:18765/' + project + '/dist/html/';
  await page.goto(root + 'index.html');
  await page.locator('a[href="parts/part-basics.html"]').click();
  await page.locator('.tx-toc a[href="../chapters/ch-limits.html#sec-limit"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-limits.html#sec-limit');
  await expect(page.locator('h1')).toHaveCount(1);
  await expect(page.locator('article > section > h2')).toHaveCount(2);
  await page.locator('[data-section-id="sec-limit"] > p a[href="ch-derivatives.html#sec-definition"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-derivatives.html#sec-definition');
  await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
  await page.locator('.tx-toc a[href="#sec-rule"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-derivatives.html#sec-rule');
  await expect(page.locator('h2#sec-rule')).toHaveClass(/tx-jump-highlight/);
  await page.locator('[data-section-id="sec-rule"] > p a[href="#thm-smooth"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-derivatives.html#thm-smooth');
  await expect(page.locator('#thm-smooth')).toHaveClass(/tx-jump-highlight/);
  await page.locator('[data-section-id="sec-definition"] .tx-backlink-link[href="ch-limits.html#sec-limit"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-limits.html#sec-limit');
  expect(external).toEqual([]);
});

test('default site, NewCM and preview-only export', async ({ page }) => {
  const external = [];
  const requests = await installMathCdnRoute(page, external);
  for (const args of [[], ['--blog', 'svd']]) {
    execFileSync(bin, ['build', '--project', 'examples/library', ...args]);
  }
  await page.goto(url + 'html/index.html');
  await expect(page.locator('.tx-Books .tx-entry')).toHaveCount(1);
  await page.locator('.tx-Books .tx-entry').click();
  await page.locator('.tx-toc a[href="pages/spectral.html"]').click();
  await expect(page.locator('.tx-side')).toHaveCount(0);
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
  await expect(page.locator('.tx-backlink-snippet')).toHaveCount(0);
  execFileSync(bin, ['build', '--project', 'examples/library', '--math-mode', 'static',
    '--output', 'dist/static-full']);
  await page.goto(url + 'static-full/books/algebra/pages/spectral.html');
  await expect(page.locator('.tx-backlink-snippet .tx-ref-plain')).toHaveText('定理 1.1.1');
  await expect(page.locator('.tx-backlink-snippet svg')).toBeVisible();
  expect(requests).toEqual([]);
  expect(external).toEqual([]);
});

test('default glossary aligns column text and fits narrow screens', async ({ page }, info) => {
  await installMathCdnRoute(page, []);
  execFileSync(bin, ['build', '--project', 'examples/library', '--renderer', 'katex', '--output', 'dist/katex']);
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.goto(url + 'katex/books/algebra/pages/glossary.html');
  for (const width of [1440, 914, 390]) {
    await page.setViewportSize({ width, height: 800 });
    await expect(page.locator('.tx-outline')).toBeVisible();
    await page.screenshot({ path: info.outputPath('glossary-' + width + '.png') });
    const table = await page.locator('table.tx-table').boundingBox();
    const article = await page.locator('article').boundingBox();
    expect(Math.abs(table.x + table.width / 2 - article.x - article.width / 2)).toBeLessThan(1);
    expect(table.width).toBe(article.width);
    const offsets = await page.locator('table.tx-table').evaluate(table => {
      const start = cell => {
        const range = document.createRange();
        range.selectNodeContents(cell);
        return range.getBoundingClientRect().left;
      };
      return [...table.rows[0].cells].map((cell, i) =>
        Math.abs(start(cell) - start(table.rows[1].cells[i])));
    });
    for (const offset of offsets) expect(offset).toBeLessThan(1);
    if (width === 914) {
      await page.locator('.tx-theme-toggle').click();
      await page.screenshot({ path: info.outputPath('glossary-light.png') });
      await page.locator('.tx-theme-toggle').click();
    }
    expect.soft(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
});

test('explicit Markdown alignment applies to headers and data', async ({ page }) => {
  await installMathCdnRoute(page, []);
  execFileSync(bin, ['build', '--project', 'examples/demo']);
  await page.goto('http://127.0.0.1:18765/examples/demo/dist/html/pages/sec-derivative.html');
  const table = page.locator('table.tx-table').filter({ hasText: '导数' }).first();
  for (const row of ['thead tr', 'tbody tr']) {
    const alignment = await table.locator(row).first().evaluate(tr =>
      [...tr.cells].map(cell => getComputedStyle(cell).textAlign));
    expect(alignment).toEqual(['left', 'center', 'right']);
  }
});

test('cross-work backlinks reuse rendered paragraphs and jump highlights expire', async ({ page }, info) => {
  await installMathCdnRoute(page, []);
  execFileSync(bin, ['build', '--project', 'examples/library', '--renderer', 'katex', '--output', 'dist/katex']);
  await page.goto(url + 'katex/articles/svd/index.html');
  await page.setViewportSize({ width: 1440, height: 980 });
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.locator('[data-target="algebra::thm-spectral"]').click();
  const target = page.locator('#thm-spectral');
  await expect(target).toHaveClass(/tx-jump-highlight/);
  await expect(target).not.toHaveClass(/tx-jump-highlight/);
  expect.soft(await target.evaluate(el => getComputedStyle(el).outlineStyle)).toBe('none');
  expect.soft(await target.getAttribute('data-jump-highlighted')).toBeNull();
  expect(page.url()).toContain('#thm-spectral');
  const card = page.locator('[data-backlink-from="svd::sec-texel-post"]');
  expect.soft(await card.innerText()).not.toContain('@ref(');
  expect.soft(await card.locator('.tx-ref-plain').allTextContents()).toContain('定理 1.1.1');
  expect.soft(await card.locator('.katex').count()).toBe(1);
  await page.screenshot({ path: info.outputPath('backlink.png'), fullPage: true });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.locator('.tx-backlink-target-link').click();
  await expect(target).toHaveClass(/tx-jump-highlight/);
  await expect(target).not.toHaveClass(/tx-jump-highlight/);
  await expect(target).toHaveCSS('box-shadow', 'none');
  await card.locator('.tx-backlink-link').click();
  await expect(page.locator('[data-backlink-from="algebra::spectral"] .tx-backlink-snippet')).toContainText('公式 (1)');
  await expect(page.locator('.tx-backlink-snippet .katex')).toBeVisible();
});

test('Academic uses the v1 derivative chapter layout', async ({ page }, info) => {
  await installMathCdnRoute(page, []);
  await page.setViewportSize({ width: 1440, height: 1280 });
  await page.emulateMedia({ colorScheme: 'dark' });
  const root = info.outputPath('comparison');
  fs.mkdirSync(root, { recursive: true });
  for (const name of ['notes', 'figures', 'references.bib', 'book.toml', 'texel.toml']) {
    fs.cpSync(path.join('site', name), path.join(root, name), { recursive: true });
  }
  const render = async version => {
    execFileSync(bin, ['build', '--project', root]);
    const rel = path.relative(process.cwd(), root).split(path.sep).join('/');
    await page.goto('http://127.0.0.1:18765/' + rel + '/dist/html/pages/sec-demo-derivative.html?' + version);
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
    await page.evaluate(() => document.fonts.ready);
    const table = await page.locator('#tbl-derivatives').boundingBox();
    await page.evaluate(y => window.scrollTo(0, Math.round(y) - 100), table.y);
    const shot = await page.screenshot({ path: info.outputPath(version + '.png') });
    return { width: table.width, shot };
  };
  const original = await render('v1');
  for (const file of ['texel.toml', 'book.toml']) {
    const name = path.join(root, file);
    let config = fs.readFileSync(name, 'utf8').replace('schema_version = 1', 'schema_version = 2');
    if (file === 'texel.toml') {
      config = config.replace('[project]', '[project]\nkind = "book"').replace('name = "default"', 'name = "academic"');
    } else {
      config += '\n[book]\nid = "manual"\ntitle = "Texel 文档与完整示例"\n';
    }
    fs.writeFileSync(name, config);
  }
  const current = await render('v2');
  expect(original.width).toBe(832);
  expect(current.width).toBe(original.width);
  expect(current.shot.equals(original.shot)).toBe(true);
});
