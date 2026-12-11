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

test('M2 multi-page TOC, cross-file forward refs, outline, and KaTeX work offline', async ({ page }) => {
  const tmp = await fs.mkdtemp(path.join(os.tmpdir(), 'texel-m2-e2e-'));
  let srv;
  try {
    await fs.mkdir(path.join(tmp, 'notes'), { recursive: true });
    await fs.writeFile(
      path.join(tmp, 'texel.toml'),
      'schema_version = 1\n[project]\ntitle = "数学分析"\nlanguage = "zh-CN"\noutput = "dist/html"\n[math]\nrenderer = "katex"\nstrict = true\n[theme]\nname = "default"\n',
      'utf-8',
    );
    await fs.writeFile(
      path.join(tmp, 'book.toml'),
      [
        'schema_version = 1',
        '[[parts]]',
        'id = "part-calculus"',
        'title = "微积分"',
        '[[parts.chapters]]',
        'id = "ch-analysis"',
        'title = "分析基础"',
        '[[parts.chapters.sections]]',
        'id = "sec-limit"',
        'title = "连续"',
        'source = "notes/limit.md"',
        '[[parts.chapters.sections]]',
        'id = "sec-integral"',
        'title = "积分基本定理"',
        'source = "notes/integral.md"',
        '[[parts]]',
        'id = "part-algebra"',
        'title = "代数"',
        '[[parts.chapters]]',
        'id = "ch-linear"',
        'title = "线性空间"',
        '[[parts.chapters.sections]]',
        'id = "sec-vec"',
        'title = "向量"',
        'source = "notes/vec.md"',
      ].join('\n') + '\n',
      'utf-8',
    );
    await fs.writeFile(
      path.join(tmp, 'notes', 'limit.md'),
      '# 连续\n\n## 基本定义 {#sub-def}\n\n::: definition {#def-continuity title="连续"}\n若 $\\lim_{x\\to a} f(x)=f(a)$。\n:::\n\n前向参见 @thm-ftc、@eq-ftc 与 @thm-vec。\n',
      'utf-8',
    );
    await fs.writeFile(
      path.join(tmp, 'notes', 'integral.md'),
      '# 积分基本定理\n\n::: theorem {#thm-ftc title="牛顿—莱布尼茨公式" depends-on="def-continuity"}\n$$\n\\int_a^b f(x)\\,dx = F(b) - F(a)\n$$ {#eq-ftc}\n:::\n\n回引 @def-continuity。\n',
      'utf-8',
    );
    await fs.writeFile(
      path.join(tmp, 'notes', 'vec.md'),
      '# 向量\n\n::: theorem {#thm-vec}\n跨 Part 定理，参见 @ch-analysis。\n:::\n',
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

    // Global TOC -> Part TOC -> Chapter TOC -> Section page
    await page.goto(`${srv.baseUrl}/index.html`);
    await expect(page.locator('a[href="parts/part-calculus.html"]')).toHaveCount(1);
    await expect(page.locator('a[href="parts/part-algebra.html"]')).toHaveCount(1);
    await page.locator('a[href="parts/part-calculus.html"]').click();
    await expect(page.locator('a[href="../chapters/ch-analysis.html"]')).toHaveCount(1);
    await expect(page.locator('a[href="../chapters/ch-linear.html"]')).toHaveCount(0);
    await page.locator('a[href="../chapters/ch-analysis.html"]').click();
    await page.locator('a[href="../pages/sec-limit.html"]').click();

    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
    await expect(page.locator('.tx-outline a[href="#sub-def"]')).toContainText('1.1.1 基本定义');

    // Click forward ref to theorem in next section.
    const fwdRef = page.locator('a.tx-ref[data-target="thm-ftc"]');
    await expect(fwdRef).toHaveText('定理 1.2.1');
    await expect(fwdRef).toHaveAttribute('href', 'sec-integral.html#thm-ftc');
    await fwdRef.click();

    await expect(page).toHaveURL(`${srv.baseUrl}/pages/sec-integral.html#thm-ftc`);
    await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
    await expect(page.locator('#thm-ftc .tx-env-num')).toHaveText('1.2.1');
    await expect(page.locator('#eq-ftc .tx-equation-number')).toHaveText('(1.1)');
    await expect(page.locator('.katex')).toHaveCount(1);

    // Click pager next -> Part II section with global Chapter 2 numbering.
    await page.locator('a.tx-next').click();
    await expect(page).toHaveURL(`${srv.baseUrl}/pages/sec-vec.html`);
    await expect(page.locator('#thm-vec .tx-env-num')).toHaveText('2.1.1');
    await expect(page.locator('a.tx-ref[data-target="ch-analysis"]')).toHaveText('第 1 章');

    expect(external).toEqual([]);
    expect(failed).toEqual([]);
    expect(errors).toEqual([]);
  } finally {
    if (srv) await srv.close();
    await fs.rm(tmp, { recursive: true, force: true });
  }
});
