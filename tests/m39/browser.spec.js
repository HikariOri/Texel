import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import fsSync from 'node:fs';
import path from 'node:path';

const root = process.cwd();
const cliPath = path.join(root, 'packages', 'texel', 'dist', 'cli.js');
const exeName = process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine';
const releaseBin = path.join(root, 'target', 'release', exeName);
const debugBin = path.join(root, 'target', 'debug', exeName);
const engineBin = process.env.TEXEL_ENGINE_BIN || (fsSync.existsSync(releaseBin) ? releaseBin : debugBin);

const relWork = `target/m39/browser-${process.pid}`;
const workDir = path.join(root, relWork);
const urlBase = `http://127.0.0.1:18765/${relWork}`;

function buildProject(srcRel, outName) {
  const outDir = path.join(workDir, outName);
  const srcDir = path.join(root, srcRel);
  execFileSync(process.execPath, [cliPath, 'build', '--project', srcDir, '--output', outDir], {
    stdio: 'inherit',
    env: { ...process.env, TEXEL_ENGINE_BIN: engineBin },
  });
  return outDir;
}

test.describe('M39: Migrated Texel v2 examples and official site offline browser E2E', () => {
  test.beforeAll(async () => {
    await fs.rm(workDir, { recursive: true, force: true });
    await fs.mkdir(workDir, { recursive: true });
    buildProject('examples/site', 'ex-site');
    buildProject('examples/textbook', 'ex-textbook');
    buildProject('site', 'official-site');
  });

  test.afterAll(async () => {
    await fs.rm(workDir, { recursive: true, force: true });
    // Clean transient `.texel` caches inside repo source directories
    for (const rel of ['examples/site/.texel', 'examples/textbook/.texel', 'site/.texel']) {
      await fs.rm(path.join(root, rel), { recursive: true, force: true });
    }
  });

  test('examples/site renders unified single-column blog, collapsible book sidebar, KaTeX, and Knowledge Graph offline', async ({
    page,
  }) => {
    const external = [];
    const errors = [];
    await page.route('**/*', (route) => {
      const host = new URL(route.request().url()).hostname;
      if (host !== '127.0.0.1') {
        external.push(route.request().url());
        return route.abort();
      }
      return route.continue();
    });
    page.on('pageerror', (e) => errors.push(e.message));
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text());
    });

    const base = `${urlBase}/ex-site`;
    await page.setViewportSize({ width: 1440, height: 900 });

    // Home -> Blog -> Book -> About -> Graph
    await page.goto(`${base}/index.html`, { waitUntil: 'load' });
    await expect(page.locator('.tx-brand-title')).toContainText('数学札记');

    await page.goto(`${base}/blog/svd/index.html`, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.mathReady === 'true');
    expect(await page.evaluate(() => document.body.dataset.mathErrors)).toBe('0');
    await expect(page.locator('#tx-book-sidebar')).toHaveCount(0);
    await expect(page.locator('#eq-svd mjx-container').first()).toBeVisible();

    const rotation = page.locator('a.tx-ref[data-target="geometry::def-rotation"]');
    await expect(rotation).toHaveText(/定义\s*1/);
    await rotation.hover();
    const preview = page.locator('.tx-hover-card[data-preview-id="geometry::def-rotation"]');
    await expect(preview).toContainText('平面上的旋转', { timeout: 2500 });
    await page.keyboard.press('Escape');
    await expect(preview).toHaveCount(0);
    await rotation.click();
    await expect(page.locator('#def-rotation')).toBeVisible();
    await expect(page).toHaveURL(/geometry\/index.html#def-rotation$/);

    await page.waitForFunction(() => document.body.dataset.mathReady === 'true');
    await page.mouse.move(0, 0);
    const formula = page.locator('a.tx-ref[data-target="svd::eq-svd"]');
    await formula.scrollIntoViewIfNeeded();
    await formula.focus();
    await expect(page.locator('.tx-hover-card[data-preview-id="svd::eq-svd"] mjx-container')).toBeVisible();

    const chDir = path.join(workDir, 'ex-site', 'books', 'algebra', 'chapters');
    const chFile = fsSync.readdirSync(chDir).find((f) => f.includes('matrices'));
    await page.goto(`${base}/books/algebra/chapters/${chFile}`, { waitUntil: 'load' });
    await expect(page.locator('#tx-book-sidebar')).toBeVisible();
    await expect(page.locator('#thm-spectral mjx-container').first()).toBeVisible();

    await page.goto(`${base}/graph.html`, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.graphReady === 'true');
    const count = await page.locator('#tx-graph-status').evaluate((el) => Number(el.dataset.nodeCount || '0'));
    expect(count).toBeGreaterThan(0);

    expect(external).toEqual([]);
    expect(errors).toEqual([]);
  });

  test('examples/textbook and official site/ render Notebook outputs, figure-group, BibTeX CSL, and trilingual guides offline', async ({
    page,
  }) => {
    const external = [];
    const errors = [];
    await page.route('**/*', (route) => {
      const host = new URL(route.request().url()).hostname;
      if (host !== '127.0.0.1') {
        external.push(route.request().url());
        return route.abort();
      }
      return route.continue();
    });
    page.on('pageerror', (e) => errors.push(e.message));
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text());
    });

    // Textbook: check Notebook chapter + figure-group + BibTeX references
    const tbBase = `${urlBase}/ex-textbook`;
    const tbChDir = path.join(workDir, 'ex-textbook', 'books', 'notes', 'chapters');
    const nbCh = fsSync.readdirSync(tbChDir).find((f) => f.includes('integral'));
    await page.goto(`${tbBase}/books/notes/chapters/${nbCh}`, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.mathReady === 'true');
    expect(await page.evaluate(() => document.body.dataset.mathErrors)).toBe('0');
    await expect(page.locator('#eq-ftc .katex').first()).toBeVisible();
    await expect(page.locator('.tx-nb-output').first()).toBeVisible();

    await page.goto(`${tbBase}/books/notes/references.html`, { waitUntil: 'load' });
    await expect(page.locator('.tx-bib-entry').first()).toBeVisible();

    // Official site: 4 books (zh/en/ja guides + notes)
    const siteBase = `${urlBase}/official-site`;
    await page.goto(`${siteBase}/books/index.html`, { waitUntil: 'load' });
    await expect(page.locator('main')).toContainText('Texel 使用说明');
    await expect(page.locator('main')).toContainText('Texel user guide');
    await expect(page.locator('main')).toContainText('Texel ガイド');
    await expect(page.locator('main')).toContainText('数学笔记');

    await page.goto(`${siteBase}/books/guide/chapters/ch-overview.html`, { waitUntil: 'load' });
    await expect(page.locator('figure img').first()).toBeVisible();

    expect(external).toEqual([]);
    expect(errors).toEqual([]);
  });
});
