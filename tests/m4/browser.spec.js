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
    close: () => {
      server.closeAllConnections?.();
      return new Promise(resolve => server.close(resolve));
    },
  };
}

test('M4: offline examples/ book renders Markdown + Notebook outputs, forward refs, citations, and sanitized SVG', async ({ page }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-m4-browser-'));
  let srv;
  try {
    await fs.cp(path.join(ROOT, 'tests', 'fixtures', 'basic'), tmp, { recursive: true });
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

    await page.goto(`${srv.baseUrl}/pages/sec-limit.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
    await expect(page.locator('#def-continuity')).toBeVisible();

    // Forward ref from Markdown chapter to Notebook section theorem.
    await page.locator('a.tx-ref[data-target="thm-ftc"]').click();
    await expect(page).toHaveURL(/\/pages\/sec-integral\.html#thm-ftc$/);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
    await expect(page.locator('#thm-ftc')).toBeVisible();
    await expect(page.locator('#eq-ftc')).toBeVisible();

    // Notebook echo=false hides source code while showing computed output.
    const bodyText = await page.locator('article').innerText();
    expect(bodyText).not.toContain('print(2 + 1)');
    await expect(page.locator('pre.tx-output')).toContainText('3');

    // Click citation to references page.
    await page.locator('a.tx-cite').first().click();
    await expect(page).toHaveURL(/\/references\.html#bib-[0-9a-f]{12}$/);
    await expect(page.locator('.tx-bib-list li')).toHaveCount(1);

    expect(external).toEqual([]);
    expect(failed).toEqual([]);
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});

test('M4: notebook stored SVG/HTML outputs stay XSS-free and load sanitized assets offline', async ({ page }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-m4-xss-'));
  let srv;
  try {
    await fs.mkdir(path.join(tmp, 'notes'), { recursive: true });
    await fs.writeFile(
      path.join(tmp, 'texel.toml'),
      'schema_version = 1\n[project]\ntitle = "NB Safety"\nlanguage = "zh-CN"\noutput = "dist/html"\n',
      'utf-8',
    );
    await fs.writeFile(
      path.join(tmp, 'book.toml'),
      'schema_version = 1\n[[parts]]\nid = "part-a"\ntitle = "A"\n[[parts.chapters]]\nid = "ch-a"\ntitle = "C"\n[[parts.chapters.sections]]\nid = "sec-nb"\ntitle = "安全测试"\nsource = "notes/safe.ipynb"\n',
      'utf-8',
    );
    const nb = {
      nbformat: 4,
      nbformat_minor: 5,
      metadata: {},
      cells: [
        { cell_type: 'markdown', id: 'm1', metadata: {}, source: ['# 安全测试\n'] },
        {
          cell_type: 'code',
          id: 'c1',
          execution_count: 1,
          metadata: {},
          source: ['#| echo: false\n', '#| label: fig-svg\n', '#| fig-cap: 净化图\n'],
          outputs: [
            {
              output_type: 'display_data',
              metadata: {},
              data: {
                'image/svg+xml': '<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40" onload="window.__xss=1"><script>window.__xss=2</script><rect width="80" height="40" fill="#1d4ed8"/></svg>',
              },
            },
          ],
        },
        {
          cell_type: 'code',
          id: 'c2',
          execution_count: 2,
          metadata: {},
          source: ['#| echo: false\n', '#| label: tbl-safe\n', '#| tbl-cap: 净化表\n'],
          outputs: [
            {
              output_type: 'display_data',
              metadata: {},
              data: {
                'text/html': '<script>window.__xss=3</script><table><thead><tr><th>K</th><th>V</th></tr></thead><tbody><tr><td>a</td><td>1</td></tr></tbody></table>',
              },
            },
          ],
        },
      ],
    };
    await fs.writeFile(path.join(tmp, 'notes/safe.ipynb'), JSON.stringify(nb), 'utf-8');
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

    await page.goto(`${srv.baseUrl}/pages/sec-nb.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    const xss = await page.evaluate(() => window.__xss ?? null);
    expect(xss).toBeNull();
    await expect(page.locator('#fig-svg img')).toBeVisible();
    const imgWidth = await page.locator('#fig-svg img').evaluate(img => img.naturalWidth);
    expect(imgWidth).toBeGreaterThan(0);
    await expect(page.locator('table.tx-table')).toContainText('K');

    expect(external).toEqual([]);
    expect(failed).toEqual([]);
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});
