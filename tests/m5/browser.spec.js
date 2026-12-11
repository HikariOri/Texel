import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const BIN = process.env.TEXEL_BIN || path.join(ROOT, 'target', 'debug', process.platform === 'win32' ? 'texel.exe' : 'texel');

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.ttf': 'font/ttf',
};

async function serveDir(dir) {
  const realRoot = await fs.realpath(dir);
  const server = http.createServer(async (req, res) => {
    try {
      const urlPath = decodeURIComponent(new URL(req.url, 'http://127.0.0.1').pathname);
      const target = urlPath === '/' ? 'index.html' : urlPath.replace(/^\/+/, '');
      const full = await fs.realpath(path.join(realRoot, target));
      const rel = path.relative(realRoot, full);
      if (rel.startsWith('..') || path.isAbsolute(rel)) throw new Error('outside root');
      res.setHeader('Content-Type', MIME[path.extname(full)] || 'application/octet-stream');
      res.end(await fs.readFile(full));
    } catch {
      res.writeHead(404).end('not found');
    }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  return {
    baseUrl: `http://127.0.0.1:${port}`,
    close: () => new Promise(resolve => {
      server.closeAllConnections?.();
      server.close(resolve);
    }),
  };
}

test('M5 offline reader: examples/ hover preview, backlinks, Unicode search, and interactive Cytoscape graph', async ({ page }) => {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-m5-examples-'));
  let srv;
  try {
    await fs.cp(path.join(ROOT, 'tests', 'fixtures', 'basic'), dir, { recursive: true });
    execFileSync(BIN, ['build', '--project', dir], { stdio: 'pipe' });

    srv = await serveDir(path.join(dir, 'dist', 'html'));
    const external = [];
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
    await page.route('**/*', route => {
      if (new URL(route.request().url()).hostname !== '127.0.0.1') {
        external.push(route.request().url());
        return route.abort();
      }
      return route.continue();
    });

    // 1. Open limit page: check backlinks + 250ms hover preview + offline Unicode search.
    await page.goto(`${srv.baseUrl}/pages/sec-limit.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('.tx-backlinks')).toBeVisible();
    await expect(page.locator('.tx-backlinks a[href="sec-integral.html#thm-ftc"]')).toBeVisible();

    const refLink = page.locator('a.tx-ref[data-target="thm-ftc"]');
    await refLink.hover();
    const hoverCard = page.locator('.tx-hover-card[data-preview-id="thm-ftc"]');
    await expect(hoverCard).toBeVisible({ timeout: 2000 });
    await expect(hoverCard).toContainText('牛顿—莱布尼茨公式');
    await expect(hoverCard).toContainText('1.2.1');
    await expect(hoverCard.locator('a.tx-ref')).toHaveCount(0);

    // Trigger offline search modal and search in Chinese.
    await page.click('.tx-search-trigger');
    await expect(page.locator('.tx-search-dialog')).toBeVisible();
    await page.fill('.tx-search-input', '牛顿');
    const hit = page.locator('.tx-search-results a[data-search-id="thm-ftc"]');
    await expect(hit).toBeVisible();
    await hit.click();
    await page.waitForURL(/sec-integral\.html#thm-ftc$/);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');

    // Verify backlink on integral page pointing back to sec-limit.
    await expect(page.locator('.tx-backlinks a[href="sec-limit.html"]')).toBeVisible();

    // 2. Navigate to interactive offline Cytoscape graph page.
    await page.click('.tx-graph-link');
    await page.waitForURL(/graph\.html\?focus=sec-integral$/);
    await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');

    // Verify contains edges are hidden by default and both references & depends_on are present.
    const initialStats = await page.evaluate(() => ({
      nodes: window.texelCy.nodes().map(n => n.id()),
      edgeKinds: Array.from(new Set(window.texelCy.edges().map(e => e.data('kind')))).sort(),
    }));
    expect(initialStats.nodes).toContain('thm-ftc');
    expect(initialStats.nodes).toContain('def-continuity');
    expect(initialStats.nodes).toContain('bib:rudin1976');
    expect(initialStats.edgeKinds).not.toContain('contains');
    expect(initialStats.edgeKinds).toContain('depends_on');
    expect(initialStats.edgeKinds).toContain('references');

    // Click actual Cytoscape node `thm-ftc` on canvas.
    // Force-directed `cose` can place `thm-ftc` near the bottom of the 540px canvas,
    // which sits below the 720px default viewport unless scrolled into view first.
    const canvas = page.locator('#tx-graph-canvas');
    await canvas.scrollIntoViewIfNeeded();
    const pos = await page.evaluate(() => {
      const cy = window.texelCy;
      cy.resize();
      const rp = cy.getElementById('thm-ftc').renderedPosition();
      const el = document.getElementById('tx-graph-canvas');
      const cs = getComputedStyle(el);
      return {
        x: el.clientLeft + parseFloat(cs.paddingLeft) + rp.x,
        y: el.clientTop + parseFloat(cs.paddingTop) + rp.y,
      };
    });
    await canvas.click({ position: pos });
    await expect(page.locator('#tx-graph-selected-id')).toHaveText('thm-ftc');
    await expect(page.locator('#tx-graph-open')).toHaveAttribute('href', 'pages/sec-integral.html#thm-ftc');

    // Keyboard-accessible alternative node list selection.
    const listBtn = page.locator('#tx-graph-list .tx-graph-node-btn[data-node-id="def-continuity"]');
    await listBtn.focus();
    await page.keyboard.press('Enter');
    await expect(page.locator('#tx-graph-selected-id')).toHaveText('def-continuity');
    await expect(page.locator('#tx-graph-open')).toHaveAttribute('href', 'pages/sec-limit.html#def-continuity');

    // Center local graph on selected `def-continuity`, then filter relation -> depends_on only.
    await page.click('#tx-graph-set-focus');
    await page.selectOption('#tx-graph-relation', 'depends_on');
    const filteredKinds = await page.evaluate(() => Array.from(new Set(window.texelCy.edges().map(e => e.data('kind')))));
    expect(filteredKinds).toEqual(['depends_on']);

    // Switch to global clustered mode -> Part/Chapter clusters present.
    await page.selectOption('#tx-graph-relation', 'all');
    await page.selectOption('#tx-graph-mode', 'global');
    const clusterCount = await page.evaluate(() => window.texelCy.nodes('.tx-cluster').length);
    expect(clusterCount).toBeGreaterThan(0);

    // Clicking open link jumps directly to source paragraph.
    await page.click('#tx-graph-open');
    await page.waitForURL(/pages\/sec-limit\.html#def-continuity$/);

    expect(external).toEqual([]);
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(dir, { recursive: true, force: true });
  }
});

test('M5 offline reader: local graph truncation, custom environment escaping, and XSS protection', async ({ page }) => {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-m5-custom-'));
  let srv;
  try {
    await fs.mkdir(path.join(dir, 'notes'), { recursive: true });
    await fs.writeFile(
      path.join(dir, 'texel.toml'),
      [
        'schema_version = 1',
        '[project]',
        'title = "M5 Custom & Truncation"',
        'language = "zh-CN"',
        '[graph]',
        'max_local_nodes = 5',
        '[environments.claim]',
        'title = "断言<script>window.__xss=1</script>"',
        'numbered = true',
        'counter = "theorem"',
        'style = "claim-box"',
      ].join('\n') + '\n',
      'utf-8',
    );
    await fs.writeFile(
      path.join(dir, 'book.toml'),
      [
        'schema_version = 1',
        '[[parts]]',
        'id = "part-main"',
        'title = "主部"',
        '[[parts.chapters]]',
        'id = "ch-main"',
        'title = "第一章"',
        '[[parts.chapters.sections]]',
        'id = "sec-main"',
        'title = "主节"',
        'source = "notes/main.md"',
      ].join('\n') + '\n',
      'utf-8',
    );
    let md = '# 主节\n\n::: claim {#claim-0 title="起始<img src=x onerror=window.__xss=2>"}\n引用 @claim-1。\n:::\n\n';
    for (let i = 1; i <= 10; i += 1) {
      md += `::: claim {#claim-${i} title="节点${i}" depends-on="claim-${i - 1}"}\n依赖 @claim-${i - 1}。\n:::\n\n`;
    }
    await fs.writeFile(path.join(dir, 'notes', 'main.md'), md, 'utf-8');

    execFileSync(BIN, ['build', '--project', dir], { stdio: 'pipe' });
    srv = await serveDir(path.join(dir, 'dist', 'html'));

    const external = [];
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
    await page.route('**/*', route => {
      if (new URL(route.request().url()).hostname !== '127.0.0.1') {
        external.push(route.request().url());
        return route.abort();
      }
      return route.continue();
    });

    // Check custom environment rendering and XSS escaping on section page.
    await page.goto(`${srv.baseUrl}/pages/sec-main.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('section.tx-env-claim-box#claim-0')).toBeVisible();
    await expect(page.locator('img[src="x"]')).toHaveCount(0);
    expect(await page.evaluate(() => window.__xss)).toBeUndefined();

    // Check local graph truncation at max_local_nodes = 5 when depth = 3.
    await page.goto(`${srv.baseUrl}/graph.html?focus=claim-5`);
    await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
    await page.selectOption('#tx-graph-depth', '3');
    await expect(page.locator('#tx-graph-status')).toHaveAttribute('data-truncated', 'true');
    const visibleCount = await page.evaluate(() => window.texelCy.nodes().length);
    expect(visibleCount).toBe(5);
    expect(await page.evaluate(() => window.__xss)).toBeUndefined();
    expect(external).toEqual([]);
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(dir, { recursive: true, force: true });
  }
});
