import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';

const root = process.cwd();
const bin = process.env.TEXEL_BIN || path.join(root, 'target/debug', process.platform === 'win32' ? 'texel.exe' : 'texel');

const relProject = `target/m34/browser-${process.pid}`;
const project = path.join(root, relProject);
const base = `http://127.0.0.1:18765/${relProject}/dist/html`;

test.describe('M34 React/Vite web UI & unified minimalist single-column layout', () => {
  test.beforeAll(async () => {
    await fs.rm(project, { recursive: true, force: true });
    await fs.cp(path.join(root, 'examples/site'), project, {
      recursive: true,
      filter: (src) => !src.includes(`${path.sep}dist`) && !src.includes(`${path.sep}.texel`),
    });
    execFileSync(bin, ['build', '--project', project], { stdio: 'inherit' });
  });

  test.afterAll(async () => {
    await fs.rm(project, { recursive: true, force: true });
  });

  test.beforeEach(async ({ page }) => {
    await page.route('**/*', (route) => {
      const host = new URL(route.request().url()).hostname;
      if (host !== '127.0.0.1') return route.abort();
      return route.continue();
    });
  });

  test('unifies topbar width across ALL 10 site pages, single-column blog/collections, and book-only collapsible sidebar', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'light' });
    await page.setViewportSize({ width: 1440, height: 900 });

    const allPages = [
      `${base}/index.html`,
      `${base}/books/index.html`,
      `${base}/books/algebra/index.html`,
      `${base}/books/algebra/chapters/ch-matrices.html`,
      `${base}/blog/index.html`,
      `${base}/blog/archives/index.html`,
      `${base}/articles/svd/index.html`,
      `${base}/tags/index.html`,
      `${base}/about/index.html`,
      `${base}/graph.html`,
    ];

    const topbarWidths = [];
    for (const url of allPages) {
      await page.goto(url, { waitUntil: 'domcontentloaded' });
      const box = await page.locator('.tx-topbar-inner').boundingBox();
      topbarWidths.push(Math.round(box.width));
      await expect(page.locator('.tx-topbar .tx-nav-links a')).toHaveCount(6);
      await expect(page.locator('.tx-topbar .tx-brand-title')).toBeVisible();
      await expect(page.locator('body')).toHaveCSS('background-color', 'rgb(255, 255, 255)');
    }
    for (const w of topbarWidths) {
      expect(Math.abs(w - topbarWidths[0])).toBeLessThanOrEqual(2);
    }

    // All non-book editorial pages share identical single-column width & ZERO sidebars
    const singleColPages = [
      { url: `${base}/index.html`, sel: 'main.tx-home' },
      { url: `${base}/books/index.html`, sel: 'main.tx-home' },
      { url: `${base}/blog/index.html`, sel: 'main.tx-home' },
      { url: `${base}/blog/archives/index.html`, sel: 'main.tx-home' },
      { url: `${base}/articles/svd/index.html`, sel: 'main.tx-post-main' },
      { url: `${base}/tags/index.html`, sel: 'main.tx-home' },
      { url: `${base}/about/index.html`, sel: 'main.tx-home' },
    ];
    const colWidths = [];
    for (const p of singleColPages) {
      await page.goto(p.url, { waitUntil: 'domcontentloaded' });
      await expect(page.locator('.tx-post-sidebar')).toHaveCount(0);
      await expect(page.locator('.tx-book-sidebar')).toHaveCount(0);
      const box = await page.locator(p.sel).boundingBox();
      colWidths.push(Math.round(box.width));
    }
    for (const w of colWidths) {
      expect(Math.abs(w - colWidths[0])).toBeLessThanOrEqual(2);
    }

    // Blog article has collapsible inline outline and React islands mounted
    await page.goto(`${base}/articles/svd/index.html`, { waitUntil: 'domcontentloaded' });
    await expect(page.locator('#tx-react-islands')).toHaveCount(1);
    await expect(page.locator('details.tx-article-toc')).toBeVisible();
    await page.locator('details.tx-article-toc summary').click();
    await expect(page.locator('details.tx-article-toc .tx-outline a').first()).toBeVisible();

    // React Command Palette Search opens via button on site root and filters cleanly
    await page.goto(`${base}/index.html`, { waitUntil: 'domcontentloaded' });
    await page.locator('.tx-search-trigger').click();
    await expect(page.locator('.tx-search-dialog')).toBeVisible();
    await page.locator('.tx-search-input').fill('spectral');
    await expect(page.locator('.tx-search-results a').first()).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.locator('.tx-search-dialog')).toBeHidden();

    // Book chapter retains collapsible sidebar + right-hand sticky On-This-Page outline
    await page.goto(`${base}/books/algebra/chapters/ch-matrices.html`, { waitUntil: 'domcontentloaded' });
    await expect(page.locator('.tx-book-sidebar')).toBeVisible();
    await expect(page.locator('.tx-book-aside')).toBeVisible();
    expect(await page.locator('.tx-book-aside .tx-outline a').count()).toBeGreaterThanOrEqual(2);

    // Light/dark Zinc & Blue tokens + theme toggle
    await page.goto(`${base}/index.html`);
    const lightTokens = await page.evaluate(() => {
      const s = getComputedStyle(document.documentElement);
      return {
        bg: getComputedStyle(document.body).backgroundColor,
        accent: s.getPropertyValue('--tx-accent').trim().toLowerCase(),
      };
    });
    expect(lightTokens.bg).toBe('rgb(255, 255, 255)');
    expect(lightTokens.accent).toBe('#2563eb');

    await page.locator('.tx-theme-toggle').click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    await expect(page.locator('body')).toHaveCSS('background-color', 'rgb(12, 12, 14)');
  });

  test('mobile viewport keeps single-row 56px topbar, working nav drawer, and zero overflow', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(`${base}/index.html`, { waitUntil: 'domcontentloaded' });

    const topbarBox = await page.locator('.tx-topbar').boundingBox();
    expect(topbarBox.height).toBeLessThanOrEqual(64);
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(overflow).toBeLessThanOrEqual(1);

    await page.locator('.tx-nav-menu-toggle').click();
    await expect(page.locator('body')).toHaveClass(/tx-nav-mobile-open/);
    await expect(page.locator('.tx-nav-links')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.locator('body')).not.toHaveClass(/tx-nav-mobile-open/);
  });

  test('graph defaults to connected focus node with single-line open links & styled buttons', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(`${base}/graph.html`, { waitUntil: 'domcontentloaded' });
    await page.waitForFunction(() => document.body.dataset.graphReady === 'true');

    const edgeCount = await page.locator('#tx-graph-status').evaluate((el) => Number(el.dataset.edgeCount || '0'));
    expect(edgeCount).toBeGreaterThan(0);

    const linkMetrics = await page.locator('.tx-graph-node-list li a').first().evaluate((el) => {
      const s = getComputedStyle(el);
      return { whiteSpace: s.whiteSpace, height: el.getBoundingClientRect().height };
    });
    expect(linkMetrics.whiteSpace).toBe('nowrap');
    expect(linkMetrics.height).toBeLessThanOrEqual(36);
  });
});
