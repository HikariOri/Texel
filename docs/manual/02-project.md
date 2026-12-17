# 02 项目结构与 `texel.config.ts` 配置

**简体中文** · [English](en/02-project.md) · [日本語](ja/02-project.md)

Texel v2 彻底废除 `texel.toml` / `book.toml` / `blog.toml` 与 `\include`，采用「**项目根 `texel.config.ts` + Markdown/YAML Frontmatter 目录约定**」。完整权威定义见 [CONFIG_SPEC](../spec/CONFIG_SPEC.md)。

## 目录约定

- **博客**：`blogs/<slug>/index.md`，Frontmatter 必须声明 `title` 且与正文唯一 `#` 一级标题逐字一致（否则报 `E0105`）。
- **书籍（无 Part）**：`books/<slug>/index.md` 在 Frontmatter 声明 `chapters: [ch01.md, ...]`。
- **书籍（有 Part）**：`books/<slug>/index.md` 声明 `parts: [part1, ...]`（与 `chapters` 互斥），每个 `books/<slug>/<part>/index.md` 声明 `chapters: [...]`。
- **单文件原子章**：每章即单个 `*.md` 或 `*.ipynb` 文件（图片置于同级 `assets/`），正文 `#` 恒为章标题、`##` 恒为节标题；章 Frontmatter `title` 可选，若填写须与 `#` 一致。
- **关于页**：项目根 `about/index.md` 或 `about.md`（二选一）。

## `texel.config.ts` 示例

```ts
import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: '数学笔记',
    subtitle: '结构化笔记与博客',
    output: 'dist',
    footer: '© 2026',
  },
  i18n: {
    defaultLocale: 'zh-CN', // 内置 zh-CN / en / ja，支持自定义 locales 覆盖
  },
  theme: {
    colorScheme: 'system',  // 'system' | 'light' | 'dark'
    fontFamily: 'sans',     // 'sans' | 'serif'
    table: {
      style: 'three-line',  // 'three-line' | 'normal'（支持单表 ::: table {style="..."} 覆写）
    },
    code: {
      theme: { light: 'github-light', dark: 'github-dark' },
    },
    tokens: {
      accent: '#2563eb',
    },
  },
  math: {
    renderer: 'mathjax',    // 'mathjax' | 'katex'
    mode: 'static',         // 'static' | 'dynamic'（均 100% 离线零 CDN）
    macros: { RR: '\\mathbb{R}' },
  },
  bibliography: {
    sources: ['references.bib'],
  },
});
```

在 `texel dev` 运行期间，仅修改 `theme.*`、`site.*`、`i18n.*`、`math.renderer/mode/font` 等前端配置时将**直接跳过 Rust 引擎**完成毫秒级重渲染。
