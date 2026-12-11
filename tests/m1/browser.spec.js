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

test('M1 offline published HTML renders default MathJax, macros, and navigation with zero external requests', async ({ page }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-m1-e2e-'));
  let srv;
  try {
    execFileSync(BIN, ['init', tmp], { stdio: 'pipe' });
    execFileSync(BIN, ['build', '--project', tmp], { stdio: 'pipe' });
    srv = await serveDir(path.join(tmp, 'dist', 'html'));

    const external = [];
    const failed = [];
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
    page.on('response', r => { if (r.status() >= 400) failed.push(`${r.status()} ${r.url()}`); });
    await page.route('**/*', route => {
      const host = new URL(route.request().url()).hostname;
      if (host !== '127.0.0.1') {
        external.push(route.request().url());
        return route.abort();
      }
      return route.continue();
    });

    await page.goto(`${srv.baseUrl}/index.html`);
    const link = page.locator('a[href="pages/sec-intro.html"]');
    await expect(link).toHaveCount(1);
    await link.click();

    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
    await expect(page.locator('mjx-container')).toHaveCount(6);
    await expect(page.locator('.katex-error, .tx-math-error, [data-mml-node="merror"]')).toHaveCount(0);
    await expect(page.locator('#thm-sample')).toHaveAttribute('data-numbered', 'true');
    await expect(page.locator('.tx-env-proof')).toHaveAttribute('data-numbered', 'false');
    await expect(page.locator('#eq-sample')).toHaveAttribute('data-numbered', 'true');

    await page.locator('a[href="../index.html"]').click();
    await expect(page).toHaveURL(`${srv.baseUrl}/index.html`);
    expect(external).toEqual([]);
    expect(failed).toEqual([]);
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});

test('M1 offline HTML displays explicit TeX render error with source location and neutralizes XSS', async ({ page }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-m1-err-'));
  let srv;
  try {
    execFileSync(BIN, ['init', tmp], { stdio: 'pipe' });
    await fs.writeFile(
      path.join(tmp, 'notes', 'intro.md'),
      '# 入门\n\n<script>window.__mbXss = true;</script>\n\n[click](javascript:alert(1))\n\n$\\nonexistentcommand{x}$\n',
      'utf-8',
    );
    execFileSync(BIN, ['build', '--project', tmp], { stdio: 'pipe' });
    srv = await serveDir(path.join(tmp, 'dist', 'html'));

    const external = [];
    await page.route('**/*', route => {
      if (new URL(route.request().url()).hostname !== '127.0.0.1') {
        external.push(route.request().url());
        return route.abort();
      }
      return route.continue();
    });

    await page.goto(`${srv.baseUrl}/pages/sec-intro.html`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '1');
    expect(await page.evaluate(() => window.__mbXss)).toBeUndefined();
    await expect(page.locator('a[href^="javascript:"]')).toHaveCount(0);
    await expect(page.locator('article')).toContainText('<script>window.__mbXss = true;</script>');
    await expect(page.locator('.tx-math-error')).toHaveCount(1);
    await expect(page.locator('.tx-math-error-src')).toContainText('\\nonexistentcommand{x}');
    await expect(page.locator('.tx-math-error-loc')).toContainText('notes/intro.md');
    expect(external).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});
