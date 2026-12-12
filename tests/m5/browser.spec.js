import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { installMathCdnRoute } from '../browser/cdn_mock.mjs';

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
    await installMathCdnRoute(page, external);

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
    await installMathCdnRoute(page, external);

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

test('M5 rich hover previews render math, code blocks, figures, and tables on examples/textbook', async ({ page }) => {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-demo-rich-hover-'));
  let srv;
  try {
    await fs.cp(path.join(ROOT, 'examples', 'textbook'), dir, {
      recursive: true,
      filter: src => !src.includes(`${path.sep}dist`) && !src.includes(`${path.sep}.texel`),
    });
    execFileSync(BIN, ['build', '--project', dir, '--renderer', 'mathjax', '--math-mode', 'dynamic'], { stdio: 'pipe' });
    srv = await serveDir(path.join(dir, 'dist', 'html'));

    const external = [];
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
    await installMathCdnRoute(page, external);

    await page.goto(`${srv.baseUrl}/chapters/ch-limits.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');

    // 1. Theorem with aligned equation -> renders real MathJax SVG inside hover card (not raw TeX).
    await page.locator('a.tx-ref[data-target="thm-product"]').first().hover();
    const thmCard = page.locator('.tx-hover-card[data-preview-id="thm-product"]');
    await expect(thmCard).toBeVisible({ timeout: 2000 });
    await expect(thmCard).toHaveAttribute('data-preview-math-ready', 'true');
    await expect(thmCard.locator('mjx-container svg')).toHaveCount(1);
    await expect(thmCard.locator('a.tx-ref')).toHaveCount(0);

    // 2. Algorithm with Python code fence + math -> renders <pre><code> and math inside hover card.
    await page.locator('a.tx-ref[data-target="alg-diff"]').first().hover();
    const algCard = page.locator('.tx-hover-card[data-preview-id="alg-diff"]');
    await expect(algCard).toBeVisible({ timeout: 2000 });
    await expect(algCard).toHaveAttribute('data-preview-math-ready', 'true');
    await expect(algCard.locator('pre code.language-python')).toContainText('def derivative');
    await expect(algCard.locator('pre code.language-python .tx-hl-kw').first()).toHaveText('def');
    await expect(algCard.locator('mjx-container svg').first()).toBeVisible();

    // 3. Figure -> renders loaded <img> inside hover card.
    await page.locator('a.tx-ref[data-target="fig-circle"]').first().hover();
    const figCard = page.locator('.tx-hover-card[data-preview-id="fig-circle"]');
    await expect(figCard).toBeVisible({ timeout: 2000 });
    const imgLoaded = await figCard.locator('img').first().evaluate(img => img.complete && img.naturalWidth > 0);
    expect(imgLoaded).toBe(true);

    // 4. Three-line table -> renders <table> with rendered math cells inside hover card.
    await page.locator('a.tx-ref[data-target="tbl-derivatives"]').first().hover();
    const tblCard = page.locator('.tx-hover-card[data-preview-id="tbl-derivatives"]');
    await expect(tblCard).toBeVisible({ timeout: 2000 });
    await expect(tblCard).toHaveAttribute('data-preview-math-ready', 'true');
    await expect(tblCard.locator('table.tx-table')).toHaveCount(1);
    await expect(tblCard.locator('table.tx-table mjx-container svg').first()).toBeVisible();

    // 5. Dedicated Markdown + GFM showcase page renders all core CommonMark/GFM blocks & inlines cleanly.
    await page.goto(`${srv.baseUrl}/chapters/ch-markdown.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
    // v2 chapter pages place the chapter H1 before the article body.
    await expect(page.locator('main > h1')).toBeVisible();
    for (const tag of ['h2', 'h3', 'h4', 'h5', 'h6']) {
      await expect(page.locator(`article ${tag}`).first()).toBeVisible();
    }
    await expect(page.locator('pre code.language-python').first()).toContainText('def trapezoidal');
    await expect(page.locator('pre code.language-python .tx-hl-kw').first()).toBeVisible();
    await expect(page.locator('li pre code.language-python')).toContainText('squares');
    await expect(page.locator('pre code.language-rust')).toContainText('pub fn safe_div');
    await expect(page.locator('pre code.language-rust .tx-hl-kw').first()).toBeVisible();
    await expect(page.locator('pre code.language-bash')).toContainText('texel build');
    await expect(page.locator('pre code.language-bash .tx-hl-key').first()).toBeVisible();
    await expect(page.locator('pre code.language-markdown')).toContainText('@thm-ftc');
    await expect(page.locator('pre code.language-markdown .tx-hl-fn').first()).toBeVisible();
    await expect(page.locator('pre code:not([class])').last()).toContainText('Hello from an indented code block!');
    await expect(page.locator('pre code:not([class]) .tx-hl-kw')).toHaveCount(0);
    await expect(page.locator('ul ul ul li').first()).toBeVisible();
    await expect(page.locator('ol[start="5"] li')).toHaveCount(2);
    await expect(page.locator('input[type="checkbox"][checked]').first()).toBeVisible();
    await expect(page.locator('blockquote blockquote blockquote')).toHaveCount(1);
    await expect(page.locator('article hr').first()).toBeVisible();
    await expect(page.locator('article table.tx-table')).toHaveCount(2);
    await expect(page.locator('article img.tx-inline-img')).toHaveCount(1);
    await expect(page.locator('article aside.tx-footnote')).toHaveCount(2);
    await expect(page.locator('article br').first()).toBeAttached();
    expect(await page.evaluate(() => window.__demo_xss)).toBeUndefined();

    // 6. Backlinks on the limits chapter group cross-page entries, color relation badges, and fold intra-page relations.
    await page.goto(`${srv.baseUrl}/chapters/ch-limits.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    // Same-page section self-references are excluded from backlink clutter.
    await expect(page.locator('.tx-backlinks li[data-backlink-from="sec-limit"]')).toHaveCount(0);
    // Cross-page object backlink renders rich MathJax SVG + colored localized relation badge.
    const blDeriv = page.locator('.tx-backlinks li[data-backlink-from="def-derivative"]');
    await expect(blDeriv.locator('.tx-badge.tx-rel-depends_on')).toHaveText('依赖于');
    await expect(blDeriv.locator('.tx-backlink-snippet mjx-container svg').first()).toBeVisible();
    // Cross-page prose reference renders resolved target label (not raw @def-limit).
    const blRefText = await page.locator('.tx-backlinks li[data-backlink-from="sec-md-math-link"][data-backlink-target="def-limit"] .tx-backlink-snippet').textContent();
    expect(blRefText).not.toContain('@def-limit');
    expect(blRefText).toContain('定义 1.1.1');
    // Intra-page object relations are collapsed by default in <details> and expandable.
    const localDetails = page.locator('.tx-backlinks details.tx-backlinks-local');
    await expect(localDetails).toBeVisible();
    await expect(localDetails).not.toHaveAttribute('open', '');
    await localDetails.locator('summary').click();
    await expect(localDetails).toHaveAttribute('open', '');
    await expect(localDetails.locator('.tx-badge.tx-rel-illustrates').first()).toHaveText('举例说明');
    // Environment titles render without hardcoded outer parentheses (Style 1).
    await expect(page.locator('#thm-squeeze .tx-env-title')).toHaveText('夹逼定理');
    // Distinct semantic colors for definition (teal) vs theorem (blue) vs example (emerald).
    const envColors = await page.evaluate(() => ({
      def: getComputedStyle(document.querySelector('#def-limit')).borderLeftColor,
      thm: getComputedStyle(document.querySelector('#thm-squeeze')).borderLeftColor,
      ex: getComputedStyle(document.querySelector('#ex-abs')).borderLeftColor,
    }));
    expect(envColors.def).not.toEqual(envColors.thm);
    expect(envColors.thm).not.toEqual(envColors.ex);
    expect(envColors.def).not.toEqual(envColors.ex);

    // 7. Clicking a same-page anchor link highlights the target element.
    await page.locator('a.tx-ref[data-target="def-limit"]').first().click();
    await expect(page.locator('#def-limit')).toHaveAttribute('data-jump-highlighted', 'true');
    await expect(page.locator('#def-limit')).toHaveClass(/tx-jump-highlight/);

    // 8. Search dialog on index.html renders rich HTML (math SVG + syntax-highlighted code) and equation context/titles.
    await page.goto(`${srv.baseUrl}/index.html`);
    await page.click('.tx-search-trigger');
    await expect(page.locator('.tx-search-dialog')).toBeVisible();
    await page.fill('.tx-search-input', '乘积法则');
    await expect(page.locator('.tx-search-results')).toHaveAttribute('data-search-math-ready', 'true');
    const eqProductSearch = page.locator('.tx-search-results a[data-search-id="eq-product"]');
    await expect(eqProductSearch.locator('.tx-search-item-context')).toContainText('乘积法则');
    await expect(eqProductSearch.locator('.tx-search-item-context')).toContainText('乘积法则与数值微分');
    await page.fill('.tx-search-input', '几何级数求和公式');
    await expect(page.locator('.tx-search-results a[data-search-id="eq-geom"] .tx-search-item-head')).toContainText('几何级数求和公式');
    await page.fill('.tx-search-input', 'alg-diff');
    await expect(page.locator('.tx-search-results')).toHaveAttribute('data-search-math-ready', 'true');
    const algSearchItem = page.locator('.tx-search-results a[data-search-id="alg-diff"] .tx-search-item-preview');
    await expect(algSearchItem.locator('pre code.language-python .tx-hl-kw').first()).toHaveText('def');
    await expect(algSearchItem.locator('mjx-container svg').first()).toBeVisible();

    // Cross-page jump from search result highlights the landed target.
    await page.locator('.tx-search-results a[data-search-id="alg-diff"]').click();
    await page.waitForURL(/chapters\/ch-derivative\.html#alg-diff$/);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('#alg-diff')).toHaveAttribute('data-jump-highlighted', 'true');

    // 9. Clicking a figure opens the image lightbox with zoom, gallery navigation, and Esc close.
    await page.goto(`${srv.baseUrl}/chapters/ch-linear.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await page.locator('#fig-circle img').click();
    const lightbox = page.locator('.tx-lightbox-backdrop');
    await expect(lightbox).toBeVisible();
    await expect(lightbox.locator('.tx-lightbox-caption')).toContainText('单位圆');
    await lightbox.locator('.tx-lightbox-zoom-in').click();
    await expect(lightbox).toHaveAttribute('data-zoom', '1.25');
    await lightbox.locator('.tx-lightbox-next').click();
    await expect(lightbox.locator('.tx-lightbox-caption')).toContainText('单位圆参考');
    await page.keyboard.press('Escape');
    await expect(lightbox).toBeHidden();

    expect(external).toEqual([]);
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(dir, { recursive: true, force: true });
  }
});
