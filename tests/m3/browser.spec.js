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

const SAFE_SVG = '<svg xmlns="http://www.w3.org/2000/svg" width="120" height="60"><rect width="120" height="60" fill="#1d4ed8"/></svg>\n';

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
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
    close: () => {
      server.closeAllConnections?.();
      return new Promise(resolve => server.close(resolve));
    },
  };
}

for (const renderer of ['katex', 'mathjax']) {
  test(`M3 ${renderer}: offline three-line table, figure-group, CSL citation, and identical anchors`, async ({ page }) => {
    const tmp = await fs.mkdtemp(path.join(os.tmpdir(), `texel-m3-${renderer}-`));
    let srv;
    try {
      const bib = await fs.readFile(path.join(ROOT, 'tests/fixtures/csl/references.bib'), 'utf-8');
      await fs.mkdir(path.join(tmp, 'notes'), { recursive: true });
      await fs.writeFile(path.join(tmp, 'references.bib'), bib, 'utf-8');
      await fs.writeFile(path.join(tmp, 'notes/a.svg'), SAFE_SVG, 'utf-8');
      await fs.writeFile(path.join(tmp, 'notes/b.svg'), SAFE_SVG, 'utf-8');
      await fs.writeFile(path.join(tmp, 'notes/c.svg'), SAFE_SVG, 'utf-8');
      await fs.writeFile(
        path.join(tmp, 'texel.toml'),
        `schema_version = 1\n[project]\ntitle = "数学出版"\nlanguage = "zh-CN"\noutput = "dist/html"\n[math]\nrenderer = "${renderer}"\nstrict = true\n[math.macros]\nRR = "\\\\mathbb{R}"\n[bibliography]\nsources = ["references.bib"]\nscope = "book"\n[theme]\nname = "default"\n`,
        'utf-8',
      );
      await fs.writeFile(
        path.join(tmp, 'book.toml'),
        'schema_version = 1\n[[parts]]\nid = "part-main"\ntitle = "正文"\n[[parts.chapters]]\nid = "ch-one"\ntitle = "第一章"\n[[parts.chapters.sections]]\nid = "sec-main"\ntitle = "主节"\nsource = "notes/main.md"\n',
        'utf-8',
      );
      await fs.writeFile(
        path.join(tmp, 'notes/main.md'),
        [
          '# 主节',
          '',
          '::: theorem {#thm-ftc title="微积分基本定理"}',
          '设 $x \\in \\RR$，则',
          '$$',
          '\\int_a^b f(x)\\,dx = F(b) - F(a)',
          '$$ {#eq-ftc}',
          ':::',
          '',
          '::: table {#tbl-deriv caption="常见导数"}',
          '| 函数 | 导数 |',
          '|---|---|',
          '| $x^2$ | $2x$ |',
          ':::',
          '',
          '::: figure-group {#fig-cmp columns="1fr 1fr 1fr" areas="a a b; a a c" gap="16px" caption="对比"}',
          '![主图](a.svg){#fig-a area="a"}',
          '![局部](b.svg){#fig-b area="b"}',
          '![结果](c.svg){#fig-c area="c"}',
          ':::',
          '',
          '参见 @tbl-deriv、@fig-a 以及文献 [@zh, pp. 8-10; @rudin]。',
        ].join('\n') + '\n',
        'utf-8',
      );

      execFileSync(BIN, ['build', '--project', tmp], { stdio: 'pipe' });
      srv = await serveDir(path.join(tmp, 'dist', 'html'));

      const external = [];
      const failed = [];
      const errors = [];
      page.on('pageerror', e => errors.push(e.message));
      page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
      page.on('response', r => { if (r.status() >= 400) failed.push(`${r.status()} ${r.url()}`); });
      const cdnReqs = await installMathCdnRoute(page, external);

      await page.goto(`${srv.baseUrl}/pages/sec-main.html`);
      await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true')
        .catch(err => { throw new Error(`${err.message}\nFailed: ${JSON.stringify(failed)}\nErrors: ${JSON.stringify(errors)}\nExternal: ${JSON.stringify(external)}`); });
      await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0')
        .catch(async err => {
          const mathErrs = await page.locator('.tx-math-error').allInnerTexts();
          throw new Error(`${err.message}\nMathErrors: ${JSON.stringify(mathErrs)}\nFailed: ${JSON.stringify(failed)}\nErrors: ${JSON.stringify(errors)}`);
        });
      await expect(page.locator(renderer === 'katex' ? '.katex' : 'mjx-container')).toHaveCount(4);
      await expect(page.locator('.katex-error, .tx-math-error, [data-mml-node="merror"]')).toHaveCount(0);

      // Anchors & compiler-owned numbers identical across both renderers.
      await expect(page.locator('#thm-ftc .tx-env-num')).toHaveText('1.1.1');
      await expect(page.locator('#eq-ftc .tx-equation-number')).toHaveText('(1.1)');
      await expect(page.locator('#tbl-deriv caption .tx-table-label')).toHaveText('表 1.1');
      await expect(page.locator('#fig-a .tx-fig-label')).toHaveText('图 1.1(a)');

      // Three-line table has no vertical cell borders.
      const borders = await page.locator('#tbl-deriv td').first().evaluate(el => {
        const s = getComputedStyle(el);
        return { left: s.borderLeftStyle, right: s.borderRightStyle };
      });
      expect(borders).toEqual({ left: 'none', right: 'none' });

      // Narrow viewport degrades figure-group grid to single column.
      await page.setViewportSize({ width: 420, height: 800 });
      const cols = await page.locator('.tx-figure-group-grid').evaluate(el =>
        getComputedStyle(el).gridTemplateColumns.trim().split(/\s+/).length
      );
      expect(cols).toBe(1);

      // Click citation -> lands on references.html#bib-...
      await page.locator('a.tx-cite').first().click();
      await expect(page).toHaveURL(/\/references\.html#bib-[0-9a-f]{12}$/);
      await expect(page.locator('.tx-bib-list li')).toHaveCount(2);

      expect(cdnReqs.length).toBeGreaterThan(0);
      expect(external).toEqual([]);
      expect(failed).toEqual([]);
      expect(errors).toEqual([]);
    } finally {
      if (srv) await srv.close();
      await fs.rm(tmp, { recursive: true, force: true });
    }
  });
}

async function setupMathProject(tmp, renderer, mode) {
  await fs.mkdir(path.join(tmp, 'notes'), { recursive: true });
  await fs.writeFile(
    path.join(tmp, 'texel.toml'),
    [
      'schema_version = 1',
      '[project]',
      'title = "Math Modes"',
      'language = "zh-CN"',
      'output = "dist/html"',
      '[math]',
      `renderer = "${renderer}"`,
      `mode = "${mode}"`,
      'strict = true',
      '[math.macros]',
      'RR = "\\\\mathbb{R}"',
    ].join('\n') + '\n',
    'utf-8',
  );
  await fs.writeFile(
    path.join(tmp, 'book.toml'),
    'schema_version = 1\n[[parts]]\nid = "part-main"\ntitle = "正文"\n[[parts.chapters]]\nid = "ch-one"\ntitle = "第一章"\n[[parts.chapters.sections]]\nid = "sec-main"\ntitle = "主节"\nsource = "notes/main.md"\n',
    'utf-8',
  );
  await fs.writeFile(
    path.join(tmp, 'notes/main.md'),
    [
      '# 主节',
      '',
      '设 $x \\in \\RR$，则',
      '',
      '$$',
      '\\int_a^b f(x)\\,dx = F(b) - F(a)',
      '$$ {#eq-ftc}',
    ].join('\n') + '\n',
    'utf-8',
  );
}

test('MathJax dynamic mode enables native ui/menu context menu under strict CSP', async ({ page }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-mj-menu-'));
  let srv;
  try {
    await setupMathProject(tmp, 'mathjax', 'dynamic');
    execFileSync(BIN, ['build', '--project', tmp], { stdio: 'pipe' });
    srv = await serveDir(path.join(tmp, 'dist', 'html'));

    const external = [];
    const failed = [];
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
    page.on('response', r => { if (r.status() >= 400) failed.push(`${r.status()} ${r.url()}`); });
    const cdnReqs = await installMathCdnRoute(page, external);

    await page.goto(`${srv.baseUrl}/pages/sec-main.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');

    // Right-click MathJax formula -> native MathJax context menu opens with Show Math As / Copy to Clipboard.
    await page.locator('mjx-container').first().click({ button: 'right' });
    const menu = page.locator('.CtxtMenu_Menu').first();
    await expect(menu).toBeVisible();
    await expect(menu).toContainText('Show Math As');
    await expect(menu).toContainText('Copy to Clipboard');

    expect(cdnReqs.some(u => u.includes('mathjax@4.1.3/ui/menu.js'))).toBe(true);
    expect(cdnReqs.some(u => u.includes('@mathjax/mathjax-tex-font@4.1.3/svg.js'))).toBe(true);
    expect(external).toEqual([]);
    expect(failed).toEqual([]);
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});

test('KaTeX dynamic mode enables official copy-tex selection copy', async ({ page }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-katex-copy-'));
  let srv;
  try {
    await setupMathProject(tmp, 'katex', 'dynamic');
    execFileSync(BIN, ['build', '--project', tmp], { stdio: 'pipe' });
    srv = await serveDir(path.join(tmp, 'dist', 'html'));

    const external = [];
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
    const cdnReqs = await installMathCdnRoute(page, external);

    await page.goto(`${srv.baseUrl}/pages/sec-main.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('.katex')).toHaveCount(2);
    expect(cdnReqs.some(u => u.includes('katex@0.19.1/dist/contrib/copy-tex.min.js'))).toBe(true);
    expect(external).toEqual([]);

    const copied = await page.evaluate(() => {
      const p = document.querySelector('article p');
      const range = document.createRange();
      range.selectNodeContents(p);
      const sel = window.getSelection();
      sel.removeAllRanges();
      sel.addRange(range);
      const dt = new DataTransfer();
      const evt = new ClipboardEvent('copy', { clipboardData: dt, bubbles: true, cancelable: true });
      p.dispatchEvent(evt);
      return dt.getData('text/plain');
    });
    expect(copied).toContain('$x \\in \\RR$');
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});

test('MathJax static mode precompiles pure inline SVG readable with JavaScript disabled and byte-deterministic', async ({ browser }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-mj-static-'));
  let srv;
  let context;
  try {
    await setupMathProject(tmp, 'mathjax', 'static');
    execFileSync(BIN, ['build', '--project', tmp], { stdio: 'pipe' });
    const firstHtml = await fs.readFile(path.join(tmp, 'dist', 'html', 'pages', 'sec-main.html'));

    // Zero MathJax JS runtime shipped in static mode.
    await expect(fs.access(path.join(tmp, 'dist', 'html', 'assets', 'mathjax'))).rejects.toThrow();

    // Fresh --no-cache rebuild produces byte-identical HTML.
    execFileSync(BIN, ['build', '--project', tmp, '--no-cache'], { stdio: 'pipe' });
    const secondHtml = await fs.readFile(path.join(tmp, 'dist', 'html', 'pages', 'sec-main.html'));
    expect(secondHtml.equals(firstHtml)).toBe(true);

    srv = await serveDir(path.join(tmp, 'dist', 'html'));
    context = await browser.newContext({ javaScriptEnabled: false });
    const page = await context.newPage();
    await page.goto(`${srv.baseUrl}/pages/sec-main.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-mode', 'static');
    await expect(page.locator('span.tx-math[data-prerendered="true"] > svg')).toHaveCount(2);
    const box = await page.locator('span.tx-math[data-prerendered="true"] > svg').first().boundingBox();
    expect(box.width).toBeGreaterThan(5);
    expect(box.height).toBeGreaterThan(5);
  } finally {
    if (context) await context.close();
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});

test('KaTeX static mode precompiles static HTML readable without JS and keeps copy-tex active', async ({ browser }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-katex-static-'));
  let srv;
  let noJsCtx;
  let jsCtx;
  try {
    await setupMathProject(tmp, 'katex', 'static');
    execFileSync(BIN, ['build', '--project', tmp], { stdio: 'pipe' });

    // No local assets/katex/ emitted; HTML references CDN CSS + copy-tex.min.js and omits katex.min.js.
    await expect(fs.access(path.join(tmp, 'dist', 'html', 'assets', 'katex'))).rejects.toThrow();
    const html = await fs.readFile(path.join(tmp, 'dist', 'html', 'pages', 'sec-main.html'), 'utf-8');
    expect(html).not.toContain('katex.min.js');
    expect(html).toContain('https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.css');
    expect(html).toContain('https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/contrib/copy-tex.min.js');

    srv = await serveDir(path.join(tmp, 'dist', 'html'));

    // Readable with JS completely disabled.
    noJsCtx = await browser.newContext({ javaScriptEnabled: false });
    const noJsPage = await noJsCtx.newPage();
    const noJsExternal = [];
    await installMathCdnRoute(noJsPage, noJsExternal);
    await noJsPage.goto(`${srv.baseUrl}/pages/sec-main.html`);
    await expect(noJsPage.locator('span.tx-math[data-prerendered="true"] .katex')).toHaveCount(2);
    expect(noJsExternal).toEqual([]);

    // copy-tex still works when JS is enabled even without katex.min.js.
    jsCtx = await browser.newContext({ javaScriptEnabled: true });
    const jsPage = await jsCtx.newPage();
    const jsExternal = [];
    const errors = [];
    jsPage.on('pageerror', e => errors.push(e.message));
    jsPage.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
    const jsCdn = await installMathCdnRoute(jsPage, jsExternal);
    await jsPage.goto(`${srv.baseUrl}/pages/sec-main.html`);
    await expect(jsPage.locator('body')).toHaveAttribute('data-math-ready', 'true');
    expect(jsCdn.some(u => u.includes('copy-tex.min.js'))).toBe(true);
    expect(jsCdn.some(u => u.includes('katex.min.js'))).toBe(false);
    expect(jsExternal).toEqual([]);
    const copied = await jsPage.evaluate(() => {
      const p = document.querySelector('article p');
      const range = document.createRange();
      range.selectNodeContents(p);
      const sel = window.getSelection();
      sel.removeAllRanges();
      sel.addRange(range);
      const dt = new DataTransfer();
      p.dispatchEvent(new ClipboardEvent('copy', { clipboardData: dt, bubbles: true, cancelable: true }));
      return dt.getData('text/plain');
    });
    expect(copied).toContain('$x \\in \\RR$');
    expect(errors).toEqual([]);
  } finally {
    if (noJsCtx) await noJsCtx.close();
    if (jsCtx) await jsCtx.close();
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});

test('Typora-inspired themes (newsprint & night) apply distinct palettes and dark default for night', async ({ page }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-typora-themes-'));
  let srv;
  try {
    await setupMathProject(tmp, 'mathjax', 'static');

    // 1. Newsprint theme -> warm cream #f3f2ee background.
    execFileSync(BIN, ['build', '--project', tmp, '--theme', 'newsprint'], { stdio: 'pipe' });
    srv = await serveDir(path.join(tmp, 'dist', 'html'));
    await page.goto(`${srv.baseUrl}/pages/sec-main.html`);
    const npBg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    expect(npBg).toBe('rgb(243, 242, 238)');
    await srv.close();
    srv = null;

    // 2. Night theme -> opens in dark mode by default with #363b40 background, toggles cleanly to light.
    execFileSync(BIN, ['build', '--project', tmp, '--theme', 'night'], { stdio: 'pipe' });
    srv = await serveDir(path.join(tmp, 'dist', 'html'));
    await page.goto(`${srv.baseUrl}/pages/sec-main.html`);
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    const nightBg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    expect(nightBg).toBe('rgb(54, 59, 64)');

    await page.click('.tx-theme-toggle');
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
    const nightLightBg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    expect(nightLightBg).toBe('rgb(244, 246, 248)');
  } finally {
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});
