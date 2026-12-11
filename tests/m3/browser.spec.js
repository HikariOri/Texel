import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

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
      await page.route('**/*', route => {
        if (new URL(route.request().url()).hostname !== '127.0.0.1') {
          external.push(route.request().url());
          return route.abort();
        }
        return route.continue();
      });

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

      expect(external).toEqual([]);
      expect(failed).toEqual([]);
      expect(errors).toEqual([]);
    } finally {
      if (srv) await srv.close();
      await fs.rm(tmp, { recursive: true, force: true });
    }
  });
}
