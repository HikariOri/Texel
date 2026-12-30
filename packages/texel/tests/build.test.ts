import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { buildSite } from '../dist/ssg/build.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CLI_PATH = path.resolve(__dirname, '../dist/cli.js');
const REPO_ROOT = path.resolve(__dirname, '../../..');
const ENGINE_BIN = path.join(
  REPO_ROOT,
  'target',
  'debug',
  process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine',
);

function collectHtmlFiles(dir: string): string[] {
  const out: string[] = [];
  const walk = (cur: string) => {
    for (const entry of fs.readdirSync(cur, { withFileTypes: true })) {
      const full = path.join(cur, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.name.endsWith('.html')) out.push(full);
    }
  };
  walk(dir);
  return out.sort();
}

function writeSampleV2Project(
  root: string,
  configOverride: {
    locale?: string;
    mathRenderer?: 'mathjax' | 'katex';
    graphEnabled?: boolean;
  } = {},
): void {
  const locale = configOverride.locale ?? 'zh-CN';
  const renderer = configOverride.mathRenderer ?? 'mathjax';
  const graphEnabled = configOverride.graphEnabled;

  fs.mkdirSync(path.join(root, 'books', 'analysis', 'part1', 'assets'), { recursive: true });
  fs.mkdirSync(path.join(root, 'books', 'linear-algebra'), { recursive: true });
  fs.mkdirSync(path.join(root, 'blogs', 'why-v2'), { recursive: true });
  fs.mkdirSync(path.join(root, 'bib'), { recursive: true });

  fs.writeFileSync(
    path.join(root, 'texel.config.ts'),
    `import github from 'texel/themes/github';
export default {
  site: {
    title: 'Texel v2 SSG Test',
    subtitle: 'Pure Rust Engine + React 19 SSG',
    output: 'dist',
    footer: 'Built with Texel v2',
  },
  theme: github.configure({ colorScheme: 'system', lineNumbers: false }),
  i18n: { defaultLocale: '${locale}' },
  math: {
    renderer: '${renderer}',
    macros: {
      '\\\\RR': '\\\\mathbb{R}',
      norm: '\\\\left\\\\lVert #1 \\\\right\\\\rVert',
    },
  },
  bibliography: { sources: ['bib/refs.bib'] },
  ${graphEnabled !== undefined ? `graph: { enabled: ${graphEnabled} },` : ''}
};\n`,
    'utf8',
  );

  // Bibliography
  fs.writeFileSync(
    path.join(root, 'bib', 'refs.bib'),
    `@book{rudin1976,
  author = {Walter Rudin},
  title = {Principles of Mathematical Analysis},
  publisher = {McGraw-Hill},
  year = {1976},
}
`,
    'utf8',
  );

  // Sample SVG asset inside part1/assets/
  fs.writeFileSync(
    path.join(root, 'books', 'analysis', 'part1', 'assets', 'curve.svg'),
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 60" width="120" height="60">
  <path d="M 10 50 Q 60 5 110 50" stroke="#0f766e" stroke-width="3" fill="none" />
</svg>\n`,
    'utf8',
  );

  // Book 1 (with parts)
  fs.writeFileSync(
    path.join(root, 'books', 'analysis', 'index.md'),
    `---
title: 数学分析讲义
subtitle: 极限与连续
parts:
  - part1
---

本书介绍实数与极限的基本理论。
`,
    'utf8',
  );

  fs.writeFileSync(
    path.join(root, 'books', 'analysis', 'part1', 'index.md'),
    `---
title: 基础篇
chapters:
  - ch01-limits.md
---

第一部分讨论实数完备性与数列极限。
`,
    'utf8',
  );

  fs.writeFileSync(
    path.join(root, 'books', 'analysis', 'part1', 'ch01-limits.md'),
    `---
title: 数列极限
tags:
  - analysis
  - limits
---

# 数列极限

## 柯西准则

::: definition {#def-cauchy title="柯西列"}
设 $\\{x_n\\} \\subset \\RR$。若对任意 $\\varepsilon > 0$，存在 $N$ 使 $m,n > N$ 时 $|x_m - x_n| < \\varepsilon$，则称其为柯西列 [@rudin1976]。
:::

::: theorem {#thm-complete title="完备性定理"}
实数集 $\\RR$ 中每个柯西列都收敛，且满足 $\\norm{x_n - x} \\to 0$，见 @def-cauchy。
:::

$$
\\lim_{n \\to \\infty} \\left(1 + \\frac{1}{n}\\right)^n = e
$$ {#eq-euler}

::: table {#tab-default caption="默认样式表格"}
| 符号 | 含义 |
| :--- | ---: |
| $e$ | 自然对数底 |
| $\\pi$ | 圆周率 |
:::

::: table {#tab-override caption="第二张表格"}
| 方法 | 阶数 |
| :---: | :---: |
| Euler | 1 |
| RK4 | 4 |
:::

![光滑曲线](assets/curve.svg){#fig-curve}

\`\`\`rust
fn euler_limit(n: f64) -> f64 {
    (1.0 + 1.0 / n).powf(n)
}
\`\`\`

> [!note]+ 备注
> 此处展示了本地 Shiki 高亮与公式渲染，参见 @eq-euler。
`,
    'utf8',
  );

  // Book 2 (flat chapters, no parts)
  fs.writeFileSync(
    path.join(root, 'books', 'linear-algebra', 'index.md'),
    `---
title: 线性代数
chapters:
  - ch01-vectors.md
---

无 Part 的扁平书籍示例。
`,
    'utf8',
  );

  fs.writeFileSync(
    path.join(root, 'books', 'linear-algebra', 'ch01-vectors.md'),
    `# 向量空间

## 基与维数

跨书引用分析中的完备性定理：@ref(analysis::thm-complete)。
`,
    'utf8',
  );

  // Blog article (single column)
  fs.writeFileSync(
    path.join(root, 'blogs', 'why-v2', 'index.md'),
    `---
title: 为什么选择 Texel v2
date: 2026-12-16
tags:
  - architecture
  - analysis
summary: Rust 纯数据引擎与 React 19 SSG 的边界分离。
---

# 为什么选择 Texel v2

## 架构要点

文章引用了 @ref(analysis::thm-complete) 以及公式 $E = mc^2$ [@rudin1976]。

## 总结

全站统一单栏阅读体验。
`,
    'utf8',
  );

  // About page
  fs.writeFileSync(
    path.join(root, 'about.md'),
    `# 关于本站

这是 Texel v2 集成测试站点。
`,
    'utf8',
  );
}

test.describe('M37: React 19 SSG (`texel build`) + Shiki + local KaTeX/MathJax', () => {
  test('builds full multi-work site with local MathJax, Shiki dual-theme, graph.enabled toggle, and ZERO external CDN URLs', async () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-m37-static-mj-'));
    const prevEnv = process.env.TEXEL_ENGINE_BIN;
    process.env.TEXEL_ENGINE_BIN = ENGINE_BIN;
    try {

      // Verify default build disables Knowledge Graph (no graph.html, graph.json, graph-data.js, graph.js, or topbar link)
      writeSampleV2Project(tmp, { locale: 'zh-CN', mathRenderer: 'mathjax' });
      const resNoGraph = await buildSite(tmp);
      assert.equal(resNoGraph.ok, true, JSON.stringify(resNoGraph.diagnostics));
      const noGraphDist = path.join(tmp, 'dist');
      assert.equal(fs.existsSync(path.join(noGraphDist, 'graph.html')), false);
      assert.equal(fs.existsSync(path.join(noGraphDist, 'graph.json')), false);
      assert.equal(fs.existsSync(path.join(noGraphDist, 'graph-data.js')), false);
      assert.equal(fs.existsSync(path.join(noGraphDist, 'assets', 'graph.js')), false);
      assert.equal(fs.existsSync(path.join(noGraphDist, 'assets', 'graph-canvas.js')), false);
      assert.equal(fs.readFileSync(path.join(noGraphDist, 'index.html'), 'utf8').includes('tx-graph-link'), false);

      // Now enable graph explicitly and verify full site + graph outputs
      writeSampleV2Project(tmp, { locale: 'zh-CN', mathRenderer: 'mathjax', graphEnabled: true });

      const res = await buildSite(tmp);
      assert.equal(res.ok, true, JSON.stringify(res.diagnostics));
      assert.equal(res.exitCode, 0);
      assert.equal(res.mathRenderer, 'mathjax');
      assert.ok(res.pageCount >= 12, `expected >= 12 HTML pages, got ${res.pageCount}`);

      const distDir = path.join(tmp, 'dist');
      const htmlFiles = collectHtmlFiles(distDir);
      assert.equal(htmlFiles.length, res.pageCount);

      // Verify ZERO external CDN references across ALL emitted HTML files & strict 'self' CSP
      for (const file of htmlFiles) {
        const html = fs.readFileSync(file, 'utf8');
        assert.ok(!html.includes('cdn.jsdelivr.net'), `CDN URL leaked in ${file}`);
        assert.ok(!html.includes('unpkg.com'), `unpkg URL leaked in ${file}`);
        assert.match(html, /default-src (?:&#x27;|')self(?:&#x27;|')/, `missing strict CSP in ${file}`);
      }

      // Verify chapter page contents
      const chDir = path.join(distDir, 'books', 'analysis', 'chapters');
      const chFiles = fs.readdirSync(chDir).filter((f) => f.endsWith('.html'));
      assert.equal(chFiles.length, 1, `expected 1 chapter HTML, got ${chFiles.join(', ')}`);
      const chHtml = fs.readFileSync(path.join(chDir, chFiles[0]), 'utf8');
      // 1. Compile-time macro expansion in IR/HTML (zero runtime data-math-macros)
      assert.ok(chHtml.includes('data-tex="'));
      assert.ok(chHtml.includes('\\mathbb{R}'), 'expected \\RR expanded at compile time');
      assert.ok(
        chHtml.includes('\\left\\lVert x_n - x \\right\\rVert'),
        'expected parameterized \\norm{#1} expanded at compile time',
      );
      assert.ok(!chHtml.includes('data-math-macros='), 'must not emit runtime data-math-macros');
      assert.ok(chHtml.includes('assets/mathjax/tex-svg.js'));
      // 2. Shiki dual-theme highlight spans
      assert.ok(chHtml.includes('class="shiki'), 'missing Shiki highlighted block');
      assert.ok(chHtml.includes('--shiki-dark:'), 'missing Shiki dark theme CSS variable');
      // 3. Theme-owned table markup (no per-table style classes or data-table-style)
      assert.ok(chHtml.includes('class="tx-table"'), 'missing plain tx-table markup');
      assert.ok(!chHtml.includes('data-table-style='), 'must not emit data-table-style');
      // 4. Frontend i18n labels (zh-CN)
      assert.ok(chHtml.includes('定义 1.1'), 'missing zh-CN Definition label');
      assert.ok(chHtml.includes('定理 1.1'), 'missing zh-CN Theorem label');
      assert.ok(chHtml.includes('表 1.1'), 'missing zh-CN Table caption label');
      // 5. Book sidebar ID + right outline
      assert.ok(chHtml.includes('id="tx-book-sidebar"'), 'missing book sidebar ID');
      assert.ok(chHtml.includes('class="tx-book-aside"'), 'missing book right aside');

      // Verify blog article is pure single-column with inline collapsible TOC
      const blogHtml = fs.readFileSync(path.join(distDir, 'blog', 'why-v2', 'index.html'), 'utf8');
      assert.ok(blogHtml.includes('tx-article-toc'), 'missing inline collapsible blog TOC');
      assert.ok(!blogHtml.includes('id="tx-book-sidebar"'), 'blog must not have book sidebar');
      assert.ok(blogHtml.includes('class="tx-bibliography"'), 'missing bibliography section on blog article');
      assert.match(blogHtml, /rudin/i, 'missing CSL bibliography author on blog article');
      assert.ok(blogHtml.includes('Principles of Mathematical Analysis'), 'missing CSL bibliography title on blog article');

      // Verify search-data.js & graph-data.js & graph.html bindings
      const searchJs = fs.readFileSync(path.join(distDir, 'search-data.js'), 'utf8');
      assert.ok(searchJs.includes('window.TEXEL_SEARCH ='), 'missing TEXEL_SEARCH');
      assert.ok(searchJs.includes('window.TEXEL_PREVIEWS ='), 'missing TEXEL_PREVIEWS');
      assert.ok(searchJs.includes('bib:rudin1976'), 'missing bib preview entry');
      const graphJs = fs.readFileSync(path.join(distDir, 'graph-data.js'), 'utf8');
      assert.ok(graphJs.includes('window.TEXEL_GRAPH ='), 'missing TEXEL_GRAPH');
      const graphHtml = fs.readFileSync(path.join(distDir, 'graph.html'), 'utf8');
      assert.ok(graphHtml.includes('id="tx-graph-relation"'));
      assert.ok(graphHtml.includes('id="tx-graph-part"'));
      assert.ok(graphHtml.includes('id="tx-graph-search"'));
    } finally {
      if (prevEnv === undefined) delete process.env.TEXEL_ENGINE_BIN;
      else process.env.TEXEL_ENGINE_BIN = prevEnv;
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });

  test('supports dynamic local KaTeX/MathJax with zero CDN and English i18n', async () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-m37-math-modes-'));
    const prevEnv = process.env.TEXEL_ENGINE_BIN;
    process.env.TEXEL_ENGINE_BIN = ENGINE_BIN;
    try {
      // 1. Local KaTeX + English locale
      writeSampleV2Project(tmp, {
        locale: 'en',
        mathRenderer: 'katex',
      });
      const readFirstChapter = (dir: string): string => {
        const cDir = path.join(dir, 'books', 'analysis', 'chapters');
        const files = fs.readdirSync(cDir).filter((f) => f.endsWith('.html'));
        assert.equal(files.length, 1);
        return fs.readFileSync(path.join(cDir, files[0]), 'utf8');
      };

      const resKatex = await buildSite(tmp, { outDir: 'dist-katex-en' });
      assert.equal(resKatex.ok, true);
      const ksDir = path.join(tmp, 'dist-katex-en');
      const ksCh = readFirstChapter(ksDir);
      assert.ok(ksCh.includes('data-tex="'), 'missing TeX source');
      assert.ok(ksCh.includes('assets/katex/katex.min.css'), 'missing local katex.min.css link');
      assert.ok(fs.existsSync(path.join(ksDir, 'assets', 'katex', 'katex.min.css')));
      assert.ok(
        fs.readdirSync(path.join(ksDir, 'assets', 'katex', 'fonts')).some((f) => f.endsWith('.woff2')),
        'missing local KaTeX woff2 fonts',
      );
      assert.ok(ksCh.includes('Definition 1.1'), 'missing en Definition label');
      assert.ok(!ksCh.includes('cdn.jsdelivr.net'));

      // 2. Dynamic local KaTeX
      writeSampleV2Project(tmp, {
        locale: 'en',
        mathRenderer: 'katex',
      });
      const resKatexDyn = await buildSite(tmp, { outDir: 'dist-katex-dyn' });
      assert.equal(resKatexDyn.ok, true);
      const kdDir = path.join(tmp, 'dist-katex-dyn');
      const kdCh = readFirstChapter(kdDir);
      assert.ok(kdCh.includes('assets/katex/katex.min.js'), 'missing local katex.min.js');
      assert.ok(fs.existsSync(path.join(kdDir, 'assets', 'katex', 'katex.min.js')));
      assert.ok(kdCh.includes('data-tex="'), 'missing dynamic data-tex attribute');
      assert.ok(!kdCh.includes('cdn.jsdelivr.net'));

      // 3. Dynamic local MathJax
      writeSampleV2Project(tmp, {
        locale: 'ja',
        mathRenderer: 'mathjax',
      });
      const resMjDyn = await buildSite(tmp, { outDir: 'dist-mj-dyn' });
      assert.equal(resMjDyn.ok, true);
      const mdDir = path.join(tmp, 'dist-mj-dyn');
      const mdCh = readFirstChapter(mdDir);
      assert.ok(mdCh.includes('data-mathjax-src="../../../assets/mathjax/tex-svg.js"'), 'missing local mathjax src');
      assert.ok(fs.existsSync(path.join(mdDir, 'assets', 'mathjax', 'tex-svg.js')));
      assert.ok(mdCh.includes('定義 1.1'), 'missing ja Definition label');
      assert.ok(!mdCh.includes('cdn.jsdelivr.net'));
    } finally {
      if (prevEnv === undefined) delete process.env.TEXEL_ENGINE_BIN;
      else process.env.TEXEL_ENGINE_BIN = prevEnv;
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });

  test('CLI `texel build --json` works and preserves existing output atomically when compilation fails', () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-m37-atomic-'));
    try {
      writeSampleV2Project(tmp);
      const outJson = execFileSync(
        process.execPath,
        [CLI_PATH, 'build', '--project', tmp, '--json'],
        {
          encoding: 'utf8',
          env: { ...process.env, TEXEL_ENGINE_BIN: ENGINE_BIN },
        },
      );
      const parsed = JSON.parse(outJson);
      assert.equal(parsed.ok, true);
      assert.ok(parsed.pages >= 11);

      const sentinel = path.join(tmp, 'dist', 'index.html');
      const goodHtml = fs.readFileSync(sentinel, 'utf8');

      // Introduce an E0105 blog title mismatch error
      fs.writeFileSync(
        path.join(tmp, 'blogs', 'why-v2', 'index.md'),
        `---
title: Frontmatter Title
date: 2026-12-16
---

# Different H1 Title
`,
        'utf8',
      );

      let failed = false;
      try {
        execFileSync(process.execPath, [CLI_PATH, 'build', '--project', tmp, '--json'], {
          encoding: 'utf8',
          env: { ...process.env, TEXEL_ENGINE_BIN: ENGINE_BIN },
        });
      } catch (err: unknown) {
        failed = true;
        const e = err as { status?: number; stdout?: string };
        assert.notEqual(e.status, 0);
        const failJson = JSON.parse(e.stdout || '{}');
        assert.equal(failJson.ok, false);
        assert.ok(
          failJson.diagnostics.some((d: { code: string }) => d.code === 'E0105'),
          'expected E0105 diagnostic',
        );
      }
      assert.equal(failed, true, 'expected failing build to exit non-zero');
      // Previous good site must be untouched!
      assert.equal(fs.readFileSync(sentinel, 'utf8'), goodHtml);
    } finally {
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });

  test('`texel build --loose` renders unresolved renamed refs and missing citations cleanly with warnings', () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-loose-build-'));
    try {
      writeSampleV2Project(tmp);
      const chPath = path.join(tmp, 'books', 'analysis', 'part1', 'ch01-limits.md');
      const seeded = fs.readFileSync(chPath, 'utf8') + '\n见 @ref(eq-euler)。\n';
      fs.writeFileSync(chPath, seeded, 'utf8');

      // 1. Clean initial build seeds `.texel/cache/symbol-history.json`
      const first = execFileSync(
        process.execPath,
        [CLI_PATH, 'build', '--project', tmp, '--json'],
        {
          encoding: 'utf8',
          env: { ...process.env, TEXEL_ENGINE_BIN: ENGINE_BIN },
        },
      );
      assert.equal(JSON.parse(first).ok, true);

      // 2. Rename an equation ID in ch01-limits.md and add a missing citation without updating @ref
      assert.ok(seeded.includes('{#eq-euler}'), 'fixture should define #eq-euler');
      const mutated =
        seeded.replace('{#eq-euler}', '{#eq-euler-limit-renamed}') +
        '\n缺失文献 [@missing2026]。\n';
      fs.writeFileSync(chPath, mutated, 'utf8');

      // 3. Loose build succeeds (exit 0), emits E0201 rename warning + E0401 warning, and renders safe spans
      const looseOut = execFileSync(
        process.execPath,
        [CLI_PATH, 'build', '--project', tmp, '--loose', '--json'],
        {
          encoding: 'utf8',
          env: { ...process.env, TEXEL_ENGINE_BIN: ENGINE_BIN },
        },
      );
      const parsed = JSON.parse(looseOut);
      assert.equal(parsed.ok, true);
      assert.ok(
        parsed.diagnostics.some(
          (d: { code: string; severity: string; key: string; params?: Record<string, string> }) =>
            d.code === 'E0201' &&
            d.severity === 'warning' &&
            d.key === 'unresolved_reference_renamed' &&
            d.params?.renamed_to === 'eq-euler-limit-renamed',
        ),
        `expected E0201 rename warning in ${JSON.stringify(parsed.diagnostics)}`,
      );
      assert.ok(
        parsed.diagnostics.some(
          (d: { code: string; severity: string }) => d.code === 'E0401' && d.severity === 'warning',
        ),
        'expected E0401 warning for missing citation',
      );

      const chaptersDir = path.join(tmp, 'dist', 'books', 'analysis', 'chapters');
      const chapterFiles = fs.readdirSync(chaptersDir).filter((f) => f.endsWith('.html'));
      assert.equal(chapterFiles.length, 1);
      const chHtml = fs.readFileSync(path.join(chaptersDir, chapterFiles[0]), 'utf8');
      assert.ok(chHtml.includes('tx-ref-unresolved'), 'expected unresolved ref fallback span');
      assert.ok(chHtml.includes('[? eq-euler]'), 'expected unresolved ref fallback text');
      assert.ok(chHtml.includes('tx-cite-unresolved'), 'expected unresolved citation fallback span');
      assert.ok(chHtml.includes('[? missing2026]'), 'expected unresolved citation fallback text');
    } finally {
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });
});
