import fs from 'node:fs';
import path from 'node:path';

export interface InitProjectOptions {
  title?: string;
  locale?: string;
  parts?: boolean;
  force?: boolean;
  dryRun?: boolean;
}

export interface InitProjectResult {
  targetDir: string;
  dryRun: boolean;
  files: { relPath: string; action: 'create' | 'overwrite' }[];
}

function sanitizePackageName(raw: string): string {
  const cleaned = raw
    .toLowerCase()
    .replace(/[^a-z0-9._-]+/g, '-')
    .replace(/^[._-]+|[._-]+$/g, '');
  return cleaned || 'my-texel-site';
}

function todayIso(): string {
  const now = new Date();
  const y = now.getFullYear();
  const m = String(now.getMonth() + 1).padStart(2, '0');
  const d = String(now.getDate()).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

/**
 * Scaffold a brand-new Texel v2 project (`package.json`, `texel.config.ts`,
 * sample book + blog + about page, zero `texel.toml`).
 */
export function initProject(targetDir: string, opts: InitProjectOptions = {}): InitProjectResult {
  const absDir = path.resolve(targetDir);
  const pkgName = sanitizePackageName(path.basename(absDir));
  const locale = opts.locale ?? 'zh-CN';
  const isEn = locale.toLowerCase().startsWith('en');
  const isJa = locale.toLowerCase().startsWith('ja');
  const title =
    opts.title ??
    (isEn ? 'My Texel Notes' : isJa ? 'Texel ノート' : '我的 Texel 笔记');
  const dryRun = Boolean(opts.dryRun);

  if (fs.existsSync(absDir)) {
    const existing = fs.readdirSync(absDir).filter((f) => f !== '.git');
    if (existing.length > 0 && !opts.force) {
      throw new Error(
        `Target directory is not empty: ${absDir}. Pass --force to overwrite existing files.`,
      );
    }
  }

  const dateStr = todayIso();
  const planned = new Map<string, string>();

  planned.set(
    'package.json',
    JSON.stringify(
      {
        name: pkgName,
        private: true,
        type: 'module',
        scripts: {
          dev: 'texel dev',
          build: 'texel build',
          preview: 'texel preview',
          check: 'texel check',
          'new:book': 'texel new book',
          'new:blog': 'texel new blog',
        },
        devDependencies: {
          texel: '^0.2.0-alpha.0',
        },
      },
      null,
      2,
    ) + '\n',
  );

  planned.set(
    '.gitignore',
    `node_modules/\ndist/\n.texel/\n`,
  );

  planned.set(
    'texel.config.ts',
    `import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: ${JSON.stringify(title)},
    subtitle: ${JSON.stringify(
      isEn
        ? 'Structured math notes, books, and blog'
        : isJa
          ? '構造化された数学ノート・書籍・ブログ'
          : '结构化数学笔记、书籍与博客',
    )},
    output: 'dist',
    footer: ${JSON.stringify(`Built with Texel · ${title}`)},
  },
  i18n: {
    defaultLocale: ${JSON.stringify(locale)},
  },
  theme: {
    colorScheme: 'system',
    fontFamily: 'sans',
    table: {
      style: 'three-line',
    },
    code: {
      theme: {
        light: 'github-light',
        dark: 'github-dark',
      },
    },
  },
  math: {
    renderer: 'mathjax',
    mode: 'static',
    macros: {
      RR: '\\\\mathbb{R}',
    },
  },
});
`,
  );

  const chapterTitle = isEn ? 'Introduction' : isJa ? 'はじめに' : '绪论';
  const sectionTitle = isEn ? 'Core Example' : isJa ? '基本例' : '核心示例';
  const chapterBody = `---
title: ${chapterTitle}
tags:
  - notes
---

# ${chapterTitle}

## ${sectionTitle}

::: definition {#def-limit title="${isEn ? 'Sequence Limit' : isJa ? '数列の極限' : '数列极限'}"}
${
  isEn
    ? 'Let $\\{x_n\\} \\subset \\RR$. We write $\\lim_{n \\to \\infty} x_n = L$ if every neighborhood of $L$ contains all but finitely many terms.'
    : isJa
      ? '実数列 $\\{x_n\\} \\subset \\RR$ が $L$ に収束することを $\\lim_{n \\to \\infty} x_n = L$ と書く。'
      : '设实数列 $\\{x_n\\} \\subset \\RR$。若对任意 $\\varepsilon > 0$，存在 $N$ 使 $n > N$ 时 $|x_n - L| < \\varepsilon$，则称数列收敛于 $L$。'
}
:::

$$
\\lim_{n \\to \\infty} \\left(1 + \\frac{1}{n}\\right)^n = e
$$ {#eq-euler}

::: table {#tab-constants caption="${isEn ? 'Common Constants' : isJa ? '主な定数' : '常用常数'}"}
| ${isEn ? 'Symbol' : isJa ? '記号' : '符号'} | ${isEn ? 'Approx.' : isJa ? '近似値' : '近似值'} |
| :--- | ---: |
| $e$ | $2.71828$ |
| $\\pi$ | $3.14159$ |
:::

\`\`\`rust
fn euler_approx(n: f64) -> f64 {
    (1.0 + 1.0 / n).powf(n)
}
\`\`\`
`;

  if (opts.parts) {
    planned.set(
      'books/notes/index.md',
      `---
title: ${isEn ? 'Foundations of Analysis' : isJa ? '解析学入門' : '数学分析笔记'}
parts:
  - foundations
---

${isEn ? 'A structured textbook organized with parts.' : isJa ? 'Part で構成された書籍サンプル。' : '使用 Part 组织的结构化书籍示例。'}
`,
    );
    planned.set(
      'books/notes/foundations/index.md',
      `---
title: ${isEn ? 'Part I: Foundations' : isJa ? '第 1 部：基礎' : '基础篇'}
chapters:
  - ch01-intro.md
---

${isEn ? 'Real numbers and limits.' : isJa ? '実数と極限の基礎。' : '实数与极限基础。'}
`,
    );
    planned.set('books/notes/foundations/ch01-intro.md', chapterBody);
  } else {
    planned.set(
      'books/notes/index.md',
      `---
title: ${isEn ? 'Foundations of Analysis' : isJa ? '解析学入門' : '数学分析笔记'}
chapters:
  - ch01-intro.md
---

${isEn ? 'A flat book organized directly by chapters.' : isJa ? '章を直接並べた書籍サンプル。' : '直接按章组织的扁平书籍示例。'}
`,
    );
    planned.set('books/notes/ch01-intro.md', chapterBody);
  }

  const blogTitle = isEn ? 'Hello Texel v2' : isJa ? 'Texel v2 へようこそ' : '你好，Texel v2';
  planned.set(
    'blogs/hello-texel/index.md',
    `---
title: ${blogTitle}
date: ${dateStr}
tags:
  - texel
  - notes
summary: ${isEn ? 'Getting started with Texel v2.' : isJa ? 'Texel v2 の最初の記事。' : '使用 Texel v2 开启结构化写作。'}
---

# ${blogTitle}

## ${isEn ? 'Cross-Work References' : isJa ? '作品横断参照' : '跨作品引用'}

${
  isEn
    ? 'You can reference theorems and definitions across books, such as @{book:notes:def-limit} and @{book:notes:eq-euler}.'
    : isJa
      ? '書籍内の定義や数式を @{book:notes:def-limit} や @{book:notes:eq-euler} のように横断参照できます。'
      : '文章中可以直接跨作品引用书籍中的定义与公式，例如 @{book:notes:def-limit} 与 @{book:notes:eq-euler}。'
}
`,
  );

  planned.set(
    'about/index.md',
    `# ${isEn ? 'About' : isJa ? 'このサイトについて' : '关于'}

${isEn ? 'Created with Texel v2.' : isJa ? 'Texel v2 で構築されたサイトです。' : '本站基于 Texel v2 构建。'}
`,
  );

  const files: InitProjectResult['files'] = [];
  for (const [relPath, content] of planned.entries()) {
    const dest = path.join(absDir, relPath);
    const exists = fs.existsSync(dest);
    files.push({ relPath, action: exists ? 'overwrite' : 'create' });
    if (!dryRun) {
      fs.mkdirSync(path.dirname(dest), { recursive: true });
      fs.writeFileSync(dest, content, 'utf8');
    }
  }

  // Ensure empty `assets/` directory inside book/part for user figures
  const assetsDir = opts.parts
    ? path.join(absDir, 'books', 'notes', 'foundations', 'assets')
    : path.join(absDir, 'books', 'notes', 'assets');
  if (!dryRun) {
    fs.mkdirSync(assetsDir, { recursive: true });
  }

  return { targetDir: absDir, dryRun, files };
}
