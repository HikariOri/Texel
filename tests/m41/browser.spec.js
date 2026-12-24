import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import fsSync from 'node:fs';
import path from 'node:path';
import { loadConfig, renderSiteFromIr } from '../../packages/texel/dist/index.js';

const root = process.cwd();
const cliPath = path.join(root, 'packages', 'texel', 'dist', 'cli.js');
const exeName = process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine';
const releaseBin = path.join(root, 'target', 'release', exeName);
const debugBin = path.join(root, 'target', 'debug', exeName);
const engineBin = process.env.TEXEL_ENGINE_BIN || (fsSync.existsSync(releaseBin) ? releaseBin : debugBin);

const relWork = `target/m41/browser-${process.pid}`;
const workDir = path.join(root, relWork);
const urlBase = `http://127.0.0.1:18765/${relWork}`;

function buildProject(srcDir, outName) {
  const outDir = path.join(workDir, outName);
  execFileSync(process.execPath, [cliPath, 'build', '--project', srcDir, '--output', outDir], {
    stdio: 'inherit',
    env: { ...process.env, TEXEL_ENGINE_BIN: engineBin },
  });
  return outDir;
}

test.describe('M41: Trilingual frontend i18n (zh-CN / en / ja) and work-level lang browser E2E', () => {
  test.beforeAll(async () => {
    test.setTimeout(90000);
    await fs.rm(workDir, { recursive: true, force: true });
    await fs.mkdir(workDir, { recursive: true });

    // 1. Official site (guide = zh-CN, guide-en = en, guide-ja = ja, notes = inherits zh-CN)
    const site = path.join(root, 'site');
    buildProject(site, 'official-site');
    // GitHub keeps its UI in English. Render the same real books with Source
    // to exercise work-level UI localization independently of the site default.
    const { config } = await loadConfig(site);
    await renderSiteFromIr(site, { ...config, theme: { ...config.theme, preset: 'source' } },
      path.join(site, '.texel', 'ir'), { outDir: path.join(workDir, 'localized-site') });

    // 2. Minimal global-Japanese site to test Japanese Knowledge Graph end-to-end
    const jaProj = path.join(workDir, 'src-ja');
    await fs.mkdir(path.join(jaProj, 'books', 'alg'), { recursive: true });
    await fs.writeFile(
      path.join(jaProj, 'texel.config.ts'),
      "export default { site: { title: '数学ノート' }, theme: 'source', i18n: { defaultLocale: 'ja' }, math: { renderer: 'katex' }, graph: { enabled: true } };\n",
      'utf8',
    );
    await fs.writeFile(
      path.join(jaProj, 'books', 'alg', 'index.md'),
      '---\nid: alg\ntitle: 線形代数\nchapters:\n  - ch1.md\n---\n',
      'utf8',
    );
    await fs.writeFile(
      path.join(jaProj, 'books', 'alg', 'ch1.md'),
      '---\nid: ch-mat\n---\n\n# 行列\n\n## 基本 {#sec-basic}\n\n::: definition {#def-mat}\n行列の定義。\n:::\n\n::: theorem {#thm-det depends-on="def-mat"}\n@def-mat を参照。\n:::\n',
      'utf8',
    );
    buildProject(jaProj, 'ja-site');
  });

  test.afterAll(async () => {
    await fs.rm(workDir, { recursive: true, force: true });
    await fs.rm(path.join(root, 'site', '.texel'), { recursive: true, force: true });
  });

  test('GitHub keeps English controls and localized chapter labels on the official site', async ({ page }) => {
    for (const [book, lang] of [['guide','zh-CN'], ['guide-ja','ja']]) {
      await page.goto(`${urlBase}/official-site/books/${book}/chapters/ch-quickstart.html`);
      await expect(page.locator('html')).toHaveAttribute('lang',lang);
      await expect(page.locator('article h1')).toContainText('第 2 章');
      await expect(page.locator('.tx-code-copy').first()).toHaveText('Copy');
      await page.locator('.tx-search-trigger').click();
      await expect(page.locator('.tx-search-input')).toHaveAttribute('placeholder', /Fuzzy search/);
    }
  });

  test('Source renders zh-CN, en, and ja books with matching prefixes and SearchPalette / copy-code islands', async ({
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

    await page.setViewportSize({ width: 1440, height: 900 });
    const siteBase = `${urlBase}/localized-site`;

    // 1. Chinese guide (`lang: zh-CN`)
    await page.goto(`${siteBase}/books/guide/chapters/ch-quickstart.html`, { waitUntil: 'load' });
    expect(await page.locator('html').getAttribute('lang')).toBe('zh-CN');
    await expect(page.locator('#tx-book-sidebar')).toContainText('第 I 部分');
    await expect(page.locator('article h1')).toContainText('第 2 章');
    await expect(page.locator('.tx-code-copy').first()).toHaveText('复制');
    await page.locator('.tx-search-trigger').click();
    await expect(page.locator('.tx-search-input')).toHaveAttribute('placeholder', /模糊搜索/);
    await expect(page.locator('.tx-search-status')).toContainText('匹配');
    await page.keyboard.press('Escape');

    // 2. English guide (`lang: en`)
    await page.goto(`${siteBase}/books/guide-en/chapters/ch-quickstart.html`, { waitUntil: 'load' });
    expect(await page.locator('html').getAttribute('lang')).toBe('en');
    await expect(page.locator('#tx-book-sidebar')).toContainText('Part I');
    await expect(page.locator('article h1')).toContainText('Chapter 2');
    await expect(page.locator('.tx-code-copy').first()).toHaveText('Copy');
    await page.locator('.tx-search-trigger').click();
    await expect(page.locator('.tx-search-input')).toHaveAttribute('placeholder', /Fuzzy search/);
    await expect(page.locator('.tx-search-status')).toContainText('matches');
    await page.keyboard.press('Escape');

    // 3. Japanese guide (`lang: ja`)
    await page.goto(`${siteBase}/books/guide-ja/chapters/ch-quickstart.html`, { waitUntil: 'load' });
    expect(await page.locator('html').getAttribute('lang')).toBe('ja');
    await expect(page.locator('#tx-book-sidebar')).toContainText('第 I 部');
    await expect(page.locator('article h1')).toContainText('第 2 章');
    await expect(page.locator('.tx-code-copy').first()).toHaveText('コピー');
    await page.locator('.tx-search-trigger').click();
    await expect(page.locator('.tx-search-input')).toHaveAttribute('placeholder', /ID・タイトル/);
    await expect(page.locator('.tx-search-status')).toContainText('件一致');
    await page.keyboard.press('Escape');

    // 4. Official site global Knowledge Graph (zh-CN)
    await page.goto(`${siteBase}/graph.html`, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.graphReady === 'true');
    await expect(page.locator('#tx-graph-fit')).toHaveText('适应画布');
    await expect(page.locator('#tx-graph-status')).toContainText('个节点');
    await expect(page.locator('#tx-graph-preview h2')).toHaveText('节点预览');
    await expect(page.locator('#tx-graph-open')).toHaveText('打开原段落');

    expect(external).toEqual([]);
    expect(errors).toEqual([]);
  });

  test('Japanese global site renders Knowledge Graph toolbar, status, and preview in Japanese', async ({
    page,
  }) => {
    const errors = [];
    page.on('pageerror', (e) => errors.push(e.message));
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text());
    });

    await page.goto(`${urlBase}/ja-site/graph.html`, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.graphReady === 'true');
    expect(await page.locator('html').getAttribute('lang')).toBe('ja');
    await expect(page.locator('#tx-graph-fit')).toHaveText('全体表示');
    await expect(page.locator('#tx-graph-status')).toContainText('件のノード');
    await expect(page.locator('#tx-graph-preview h2')).toHaveText('ノードプレビュー');
    await expect(page.locator('#tx-graph-open')).toHaveText('元の段落を開く');
    await expect(page.locator('#tx-graph-set-focus')).toHaveText('局所図の中心にする');

    expect(errors).toEqual([]);
  });
});
