---
id: ch-config
---

# 项目配置与目录结构

简体中文 · @ref(guide-en::ch-config, text="English") · @ref(guide-ja::ch-config, text="日本語")

Texel v2 彻底废除了 `texel.toml`、`book.toml`、`blog.toml` 与 `\include` 指令，全面采用单文件 TypeScript 配置 `texel.config.ts` 搭配标准 Markdown YAML Frontmatter 组织书籍与博客。所有相对路径禁止 `..`、越界和符号链接（仅 `notebook.python` 允许绝对路径）。

## 本站的目录结构 {#sec-site-layout}

```
site/
├── texel.config.ts       # 站点唯一配置文件：站点信息、主题、表格、数学、文献、图谱与自定义环境
├── references.bib        # 全站共用的 BibTeX 文献
├── assets/               # 站点标志、页签图标与公共媒体
└── books/
    ├── guide/            # 《Texel 使用说明》（简体中文）
    │   ├── index.md      # 书级 Frontmatter（声明 parts 顺序）
    │   ├── getting-started/
    │   │   ├── index.md  # Part Frontmatter（声明 chapters 顺序）
    │   │   └── *.md      # 单章文件（# 章标题，## 节标题）
    │   └── ...
    ├── guide-en/         # 英文指南
    ├── guide-ja/         # 日文指南
    └── notes/            # 《数学笔记》，与 examples/textbook/books/notes 逐字节同步
        ├── index.md
        └── analysis/ algebra/ showcase/ appendices/
```

书籍与博客目录按约定自动发现，无需在根配置里重复登记路径：`books/<slug>/index.md` 为书籍入口，`blogs/<slug>/index.md` 为博客入口。`site/books/notes/` 通过 `python scripts/sync_site_demo.py` 与 `examples/textbook/books/notes/` 保持一致。

## 站点根配置（`texel.config.ts`） {#sec-texel-config}

使用 `defineConfig` 可获得完整的 TypeScript 类型检查与补全。以下展示常用字段：

```ts
import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: 'Texel',
    description: '把 Markdown 与 Jupyter Notebook 编译成可交叉引用的数学笔记站点',
    output: 'dist',
    logo: 'assets/logo.svg',
    favicon: 'assets/favicon.svg',
    footer: '© 2026 Texel contributors · MIT License',
  },
  i18n: {
    defaultLocale: 'zh-CN',
  },
  theme: {
    name: 'default',          // 唯一内置主题（浅/深色切换 + 无衬线/衬线字体切换）
    table: {
      style: 'three-line',    // 'three-line'（默认学术三线表）| 'normal'（普通边框表格）
    },
    code: {
      themeLight: 'github-light',
      themeDark: 'github-dark',
    },
  },
  math: {
    renderer: 'katex',        // 'katex'（默认）| 'mathjax'
    mode: 'static',           // 默认构建期预编译，零 CDN 离线可用
    strict: true,
    macros: {
      RR: '\\mathbb{R}',
      NN: '\\mathbb{N}',
      ZZ: '\\mathbb{Z}',
      eps: '\\varepsilon',
    },
  },
  bibliography: {
    sources: ['references.bib'],
    style: 'gb-t-7714-2015-numeric',
    scope: 'book',
  },
  graph: {
    maxLocalNodes: 300,
  },
});
```

所有样式与视觉配置（主题、表格样式、代码高亮配色、i18n 界面文案、页脚与自定义顶栏导航 `nav`）统一归前端层 `texel.config.ts` 管理；命令行选项 `--renderer`、`--output` 优先级最高，便于快速切换构建目标。

## 公式编号 {#sec-numbering}

行间公式默认按章编号，如 1.1、1.2。闭合行写 `$$ {numbered=false}` 可跳过一条而不占用序号。若需按节重置（例如第一章第二节首条公式标为 1.2.1）或自定义格式，可在 `texel.config.ts` 的 `numbering.counters` 中声明：

```ts
numbering: {
  part: 'roman',              // 'roman'（默认）| 'arabic'
  chapter: 'global',
  counters: {
    equation: {
      scope: 'section',       // 'book' | 'part' | 'chapter' | 'section'
      format: '{chapter}.{section}.{n}',
      members: ['equation'],
    },
  },
},
```

若希望显示 `E1-1`、`E1-2`，将 `scope` 设为 `'chapter'`、`format` 设为 `'E{chapter}-{n}'` 即可。

## 书籍目录编排（Markdown Frontmatter） {#sec-book-layout}

书籍一章一页，根目录为 `books/<slug>/index.md`。**有 Part** 时在书根声明 `parts`，由各 Part 的 `index.md` 声明 `chapters`；**无 Part** 时直接在书根声明 `chapters`（`parts` 与 `chapters` 互斥，不可同时填写）：

```markdown
---
id: guide
title: Texel 使用说明
subtitle: 安装、配置、写作与发布
parts:
  - getting-started/index.md
  - authoring/index.md
  - reader-cli/index.md
---
```

每个 Part 下的 `index.md` 声明本部分的标题与顺序章节列表（单章为最小单元，可以是 `.md` 或 `.ipynb`，章内图片放在同级 `assets/`）：

```markdown
---
id: part-authoring
title: 项目配置与写作规范
chapters:
  - config.md
  - writing.md
  - notebooks.md
---
```

- **单章标题约定**：每个章文件中，`#`（H1）恒为章标题，`##`（H2）恒为节标题，`###`–`######` 为子节。章 Frontmatter 中的 `title` 可省略；若填写则必须与正文首个 `#` 标题严格一致，否则报 `E0105`。
- **附录**：可在书籍 `index.md` 中通过 `appendices: [...]` 声明附录文件，按 `A`、`B` 顺序编号。

## 博客文章组织 {#sec-blog-layout}

每篇博客位于 `blogs/<slug>/index.md`，采用 Hexo 风格的 YAML Frontmatter 声明元数据：

```markdown
---
id: intro-post
title: 博客文章标题
date: 2026-04-01
tags: [analysis, notes]
summary: 一句话摘要
---

# 博客文章标题

正文内容与 ## 小节……
```

博客 Frontmatter 的 `title` 为必填项，且必须与正文首个 `#` 标题完全一致（否则触发 `E0105`）。多篇博客按日期降序排列。

### ID 命名规范 {#sec-id-rules}

- **格式要求**：所有 ID 必须满足小写 ASCII 正则 `^[a-z][a-z0-9_-]*$`；保留前缀 `auto-` 仅供编译器内部使用（违规触发 `E0206`）。
- **语义前缀**：推荐使用 `part-`、`ch-`、`sec-`、`def-`、`thm-`、`lem-`、`cor-`、`eq-`、`fig-`、`tbl-`、`alg-`、`ex-`、`exr-` 等语义前缀；前缀与对象类型冲突时编译器会给出警告 `W0203`。
- **作品内唯一**：同一本书或同一篇文章共享单一对象 ID 命名空间，章节移动不影响引用。重复 ID 报 `E0202`；跨作品引用写 `@ref(作品ID::对象ID)`。

## 声明式自定义环境 {#sec-custom-env}

无需修改引擎源码，只需在 `texel.config.ts` 的 `environments` 中声明新环境及其带类型自定义属性即可在全站使用：

```ts
environments: {
  technique: {
    title: '方法',
    numbered: true,
    counter: 'theorem',
    style: 'technique',
    attributes: {
      difficulty: { type: 'string', required: false },
    },
  },
},
```

声明后即可在笔记中直接使用，例如《数学笔记》中的 @ref(notes::tech-geom)：

```markdown
::: technique {#tech-geom title="几何级数求和" difficulty="基础" depends-on="def-limit"}
当 $\left\lvert r \right\rvert < 1$ 时，级数收敛于 $\frac{1}{1 - r}$。
:::
```

自定义环境名不能与 18 种内置环境、内置容器（`table` / `figure-group` / `bibliography` / `callout` / `embed`）或保留关键字冲突。
