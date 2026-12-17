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

const relWorkDir = `target/m37/browser-${process.pid}`;
const workDir = path.join(root, relWorkDir);
const urlBase = `http://127.0.0.1:18765/${relWorkDir}`;

async function scaffoldV2Project(dir, { renderer, locale = 'zh-CN' }) {
  await fs.mkdir(path.join(dir, 'books', 'analysis', 'part1', 'assets'), { recursive: true });
  await fs.mkdir(path.join(dir, 'books', 'algebra'), { recursive: true });
  await fs.mkdir(path.join(dir, 'blogs', 'texel-v2'), { recursive: true });
  await fs.mkdir(path.join(dir, 'bib'), { recursive: true });

  await fs.writeFile(
    path.join(dir, 'texel.config.ts'),
    `export default {
  site: {
    title: 'Texel v2 Offline E2E',
    subtitle: 'Rust IR v3 + React 19 SSG',
    author: 'E2E Author',
    output: 'dist',
    footer: 'Texel v2 E2E Footer',
  },
  theme: {
    colorScheme: 'light',
    fontFamily: 'sans',
    table: { style: 'three-line' },
    code: { theme: { light: 'github-light', dark: 'github-dark' } },
    tokens: { accent: '#0f766e' },
  },
  i18n: { defaultLocale: '${locale}' },
  math: {
    renderer: '${renderer}',
    macros: { RR: '\\\\mathbb{R}' },
  },
  bibliography: { sources: ['bib/refs.bib'] },
};\n`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'bib', 'refs.bib'),
    `@book{rudin1976,
  author = {Walter Rudin},
  title = {Principles of Mathematical Analysis},
  publisher = {McGraw-Hill},
  year = {1976},
}
`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'books', 'analysis', 'part1', 'assets', 'sine.svg'),
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 120" width="240" height="120">
  <rect width="240" height="120" fill="#f8fafc" />
  <path d="M 10 60 Q 70 10 120 60 T 230 60" stroke="#0f766e" stroke-width="4" fill="none" />
</svg>\n`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'books', 'analysis', 'index.md'),
    `---
title: 数学分析讲义
subtitle: 极限与连续
parts:
  - part1
---

本书介绍实数完备性与数列极限。
`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'books', 'analysis', 'part1', 'index.md'),
    `---
title: 基础篇
chapters:
  - ch01-limits.md
---

实数与极限的基础理论。
`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'books', 'analysis', 'part1', 'ch01-limits.md'),
    `---
title: 数列极限
tags:
  - analysis
---

# 数列极限

## 柯西准则

::: definition {#def-cauchy title="柯西列"}
设 $\\{x_n\\} \\subset \\RR$。若对任意 $\\varepsilon > 0$，存在 $N$ 使 $m,n > N$ 时 $|x_m - x_n| < \\varepsilon$，则称其为柯西列 [@rudin1976]。
:::

::: theorem {#thm-complete title="完备性定理"}
实数集 $\\RR$ 中每个柯西列都收敛，见 @def-cauchy。
:::

$$
\\lim_{n \\to \\infty} \\left(1 + \\frac{1}{n}\\right)^n = e
$$ {#eq-euler}

## 表格与代码

::: table {#tab-three caption="三线表默认样式"}
| 符号 | 含义 |
| :--- | ---: |
| $e$ | 自然对数底 |
| $\\pi$ | 圆周率 |
:::

::: table {#tab-normal style="normal" caption="普通网格表覆盖"}
| 方法 | 阶数 |
| :---: | :---: |
| Euler | 1 |
| RK4 | 4 |
:::

![正弦曲线示意图](assets/sine.svg){#fig-sine}

\`\`\`rust
fn euler(n: f64) -> f64 {
    (1.0 + 1.0 / n).powf(n)
}
\`\`\`
`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'books', 'algebra', 'index.md'),
    `---
title: 线性代数
chapters:
  - ch01-vectors.md
---

无 Part 的扁平书籍。
`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'books', 'algebra', 'ch01-vectors.md'),
    `# 向量空间

## 跨书引用

引用分析中的完备性定理：@ref(analysis::thm-complete)。
`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'blogs', 'texel-v2', 'index.md'),
    `---
title: Texel v2 离线静态构建
date: 2026-12-16
tags:
  - analysis
  - ssg
summary: 全离线 React 19 SSG 验收文章。
---

# Texel v2 离线静态构建

## 核心特性

本文引用 @ref(analysis::thm-complete) 与经典教材 [@rudin1976]，行内公式 $E = mc^2$。

## 结语

统一单栏排版与零外网依赖。
`,
    'utf8',
  );

  await fs.writeFile(
    path.join(dir, 'about.md'),
    `# 关于本站

Texel v2 离线浏览器验收测试页面。
`,
    'utf8',
  );
}

function buildV2Project(dir) {
  try {
    const out = execFileSync(process.execPath, [cliPath, 'build', '--project', dir], {
      encoding: 'utf8',
      env: { ...process.env, TEXEL_ENGINE_BIN: engineBin },
    });
    if (out) process.stdout.write(out);
  } catch (err) {
    const e = err;
    throw new Error(
      `texel build failed (status=${e.status}):\nSTDOUT:\n${e.stdout || ''}\nSTDERR:\n${e.stderr || ''}`,
    );
  }
}

function findFirstChapterUrl(projectDir, relPrefix) {
  const chDir = path.join(projectDir, 'dist', 'books', 'analysis', 'chapters');
  const files = fsSync.readdirSync(chDir).filter((f) => f.endsWith('.html'));
  if (files.length === 0) throw new Error(`No chapter HTML emitted in ${chDir}`);
  return `${urlBase}/${relPrefix}/dist/books/analysis/chapters/${files[0]}`;
}

test.describe('M37: Texel v2 React 19 SSG offline browser E2E', () => {
  const dynMjDir = path.join(workDir, 'dyn-mj');
  const dynKatexDir = path.join(workDir, 'dyn-katex');

  test.beforeAll(async () => {
    await fs.rm(workDir, { recursive: true, force: true });
    await scaffoldV2Project(dynMjDir, { renderer: 'mathjax' });
    await scaffoldV2Project(dynKatexDir, { renderer: 'katex' });
    buildV2Project(dynMjDir);
    buildV2Project(dynKatexDir);
  });

  test.afterAll(async () => {
    await fs.rm(workDir, { recursive: true, force: true });
  });

  test('local MathJax site renders cleanly offline with Shiki, table overrides, islands, dark mode, and Knowledge Graph', async ({
    page,
  }) => {
    const externalRequests = [];
    const errors = [];
    await page.route('**/*', (route) => {
      const url = route.request().url();
      const host = new URL(url).hostname;
      if (host !== '127.0.0.1') {
        externalRequests.push(url);
        return route.abort();
      }
      return route.continue();
    });
    page.on('pageerror', (err) => errors.push(`pageerror: ${err.message}`));
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`console.error: ${msg.text()}`);
    });

    await page.emulateMedia({ colorScheme: 'light' });
    await page.setViewportSize({ width: 1440, height: 900 });

    const mathBase = `${urlBase}/dyn-mj/dist`;
    const chapterUrl = findFirstChapterUrl(dynMjDir, 'dyn-mj');

    // 1. Unified topbar width across all major pages
    const allPages = [
      `${mathBase}/index.html`,
      `${mathBase}/books/index.html`,
      `${mathBase}/books/analysis/index.html`,
      chapterUrl,
      `${mathBase}/books/analysis/references.html`,
      `${mathBase}/blog/index.html`,
      `${mathBase}/blog/texel-v2/index.html`,
      `${mathBase}/blog/archives/index.html`,
      `${mathBase}/tags/index.html`,
      `${mathBase}/about/index.html`,
      `${mathBase}/graph.html`,
    ];

    const topbarWidths = [];
    for (const url of allPages) {
      await page.goto(url, { waitUntil: 'load' });
      const box = await page.locator('.tx-topbar-inner').boundingBox();
      expect(box, `topbar missing on ${url}`).not.toBeNull();
      topbarWidths.push(Math.round(box.width));
    }
    for (const w of topbarWidths) {
      expect(Math.abs(w - topbarWidths[0])).toBeLessThanOrEqual(2);
    }

    // 2. Blog article is pure single-column with inline collapsible TOC & zero sidebars
    await page.goto(`${mathBase}/blog/texel-v2/index.html`, { waitUntil: 'load' });
    await expect(page.locator('#tx-book-sidebar')).toHaveCount(0);
    await expect(page.locator('.tx-article-toc')).toBeVisible();
    await expect(page.locator('.tx-bibliography')).toBeVisible();

    // 3. Book chapter: local MathJax SVG, Shiki dual-theme + auto copy button, table styles, sidebar, islands
    await page.goto(chapterUrl, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.mathReady === 'true');
    expect(await page.evaluate(() => document.body.dataset.mathErrors)).toBe('0');

    // MathJax dynamic SVGs rendered with real dimensions
    const svgBox = await page.locator('#eq-euler svg').first().boundingBox();
    expect(svgBox).not.toBeNull();
    expect(svgBox.width).toBeGreaterThan(20);
    expect(svgBox.height).toBeGreaterThan(10);

    // Shiki syntax highlight + live copy button wired by initCodeCopy()
    await expect(page.locator('pre.shiki code span').first()).toBeVisible();
    await expect(page.locator('.tx-code-block .tx-code-copy').first()).toBeVisible();

    // Table styles: three-line vs per-table normal override
    const threeLineBorder = await page
      .locator('#tab-three table.tx-table-three-line td')
      .first()
      .evaluate((el) => getComputedStyle(el).borderLeftStyle);
    const normalBorder = await page
      .locator('#tab-normal table.tx-table-normal td')
      .first()
      .evaluate((el) => getComputedStyle(el).borderLeftStyle);
    expect(threeLineBorder).toBe('none');
    expect(normalBorder).toBe('solid');

    // HoverPreview on cross-ref `.tx-ref`
    await page.locator('.tx-ref[data-target]').first().hover();
    await expect(page.locator('.tx-hover-card')).toBeVisible({ timeout: 3000 });
    await page.keyboard.press('Escape');

    // SearchPalette via `/` shortcut
    await page.keyboard.press('/');
    const searchInput = page.locator('.tx-search-input');
    await expect(searchInput).toBeVisible({ timeout: 3000 });
    await searchInput.fill('柯西');
    await expect(page.locator('.tx-search-results li').first()).toBeVisible();
    await page.keyboard.press('Escape');

    // Lightbox on SVG figure
    await page.locator('#fig-sine img').click();
    await expect(page.locator('dialog.tx-lightbox-backdrop[open]')).toBeVisible({ timeout: 3000 });
    await page.keyboard.press('Escape');

    // Dark mode toggle switches theme and Shiki token color
    const lightCodeColor = await page
      .locator('pre.shiki code span')
      .first()
      .evaluate((el) => getComputedStyle(el).color);
    await page.locator('.tx-theme-toggle').click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    const darkCodeColor = await page
      .locator('pre.shiki code span')
      .first()
      .evaluate((el) => getComputedStyle(el).color);
    expect(darkCodeColor).not.toBe(lightCodeColor);

    // Collapsible book sidebar toggle
    await page.locator('.tx-sidebar-toggle').click();
    await expect(page.locator('html')).toHaveAttribute('data-sidebar', 'collapsed');

    // 4. Knowledge Graph initializes cleanly with nodes and preview
    await page.goto(`${mathBase}/graph.html`, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.graphReady === 'true');
    const nodeCount = await page
      .locator('#tx-graph-status')
      .evaluate((el) => Number(el.dataset.nodeCount || '0'));
    expect(nodeCount).toBeGreaterThan(0);
    await expect(page.locator('#tx-graph-list .tx-graph-node-btn').first()).toBeVisible();
    await expect(page.locator('#tx-graph-open')).toBeVisible();

    expect(externalRequests, `unexpected external requests: ${externalRequests.join(', ')}`).toEqual([]);
    expect(errors, `unexpected browser errors: ${errors.join('\n')}`).toEqual([]);
  });

  test('dynamic local MathJax renders completely offline via local assets/mathjax/tex-svg.js', async ({ page }) => {
    const externalRequests = [];
    const errors = [];
    await page.route('**/*', (route) => {
      const url = route.request().url();
      const host = new URL(url).hostname;
      if (host !== '127.0.0.1') {
        externalRequests.push(url);
        return route.abort();
      }
      return route.continue();
    });
    page.on('pageerror', (err) => errors.push(`pageerror: ${err.message}`));
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`console.error: ${msg.text()}`);
    });

    const chapterUrl = findFirstChapterUrl(dynMjDir, 'dyn-mj');
    await page.goto(chapterUrl, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.mathReady === 'true', { timeout: 15000 });
    await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    const eq = page.locator('#eq-euler .tx-math').first();
    const source = await eq.getAttribute('data-tex');
    expect(source).toBeTruthy();
    await expect(page.locator('.tx-copy-tex')).toHaveCount(0);
    await eq.locator('mjx-container').click({button:'right'});
    await expect(page.locator('.CtxtMenu_Menu').first()).toBeVisible();
    await page.getByText('Copy to Clipboard', {exact:false}).first().hover();
    await page.getByText('TeX Commands', {exact:false}).first().click({timeout:4000});
    await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toContain(source.trim());
    const mjErrs = await page.locator('.tx-math-error-msg').allTextContents();
    expect(await page.evaluate(() => document.body.dataset.mathErrors), mjErrs.join('; ')).toBe('0');

    const svgBox = await page.locator('#eq-euler svg').first().boundingBox();
    expect(svgBox).not.toBeNull();
    expect(svgBox.width).toBeGreaterThan(20);
    // Verify \RR macro was expanded cleanly in dynamic MathJax
    expect(await page.locator('#def-cauchy svg').count()).toBeGreaterThan(0);

    expect(externalRequests).toEqual([]);
    expect(errors).toEqual([]);
  });

  test('dynamic local KaTeX renders completely offline via local assets/katex/*', async ({ page }) => {
    const externalRequests = [];
    const errors = [];
    await page.route('**/*', (route) => {
      const url = route.request().url();
      const host = new URL(url).hostname;
      if (host !== '127.0.0.1') {
        externalRequests.push(url);
        return route.abort();
      }
      return route.continue();
    });
    page.on('pageerror', (err) => errors.push(`pageerror: ${err.message}`));
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`console.error: ${msg.text()}`);
    });

    const chapterUrl = findFirstChapterUrl(dynKatexDir, 'dyn-katex');
    await page.goto(chapterUrl, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.mathReady === 'true', { timeout: 15000 });
    await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    const eq = page.locator('#eq-euler .tx-math').first();
    const source = await eq.getAttribute('data-tex');
    expect(source).toBeTruthy();
    await expect(page.locator('.tx-copy-tex')).toHaveCount(0);
    await eq.evaluate(el => window.getSelection().selectAllChildren(el));
    await page.keyboard.press('Control+c');
    await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toContain(source.trim());
    const mjErrs = await page.locator('.tx-math-error-msg').allTextContents();
    expect(await page.evaluate(() => document.body.dataset.mathErrors), mjErrs.join('; ')).toBe('0');

    const katexBox = await page.locator('#eq-euler .katex').first().boundingBox();
    expect(katexBox).not.toBeNull();
    expect(katexBox.width).toBeGreaterThan(20);
    expect(await page.locator('#def-cauchy .katex').count()).toBeGreaterThan(0);

    expect(externalRequests).toEqual([]);
    expect(errors).toEqual([]);
  });
});
