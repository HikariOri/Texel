# Architecture（Texel v2）

> 权威决策：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [IR 契约](../spec/IR_SPEC.md) · [配置与组织](../spec/CONFIG_SPEC.md) · [构建管线](../spec/COMPILER_SPEC.md)

## 1. 架构边界与设计原则

Texel v2 采用 **“纯数据 Rust 编译引擎 + Node.js / React 19 SSG 渲染前端”** 的彻底解耦架构：

- **Rust 引擎（`texel-engine`）**：不持有任何 HTML 模板、CSS 样式、前端 JS 或 UI i18n 文案。只负责发现与解析文档（Markdown + YAML Frontmatter + `.ipynb`）、分配全局确定性编号、解析交叉引用与反链、运行 Hayagriva CSL 参考文献、可选受信任 Notebook 执行与 HTML/SVG 净化、构建知识图谱数据，并原子输出版本化的 JSON IR 与内容哈希媒体资产。
- **Node.js CLI 与 React 19 SSG（`texel` npm 包）**：加载 `texel.config.ts`，调用当前平台的 `texel-engine` 可执行文件，统一处理全部样式配置（主题、配色、表格默认样式、导航、页脚）、全部 i18n（界面文案、排版标签、结构化报错翻译）、`shiki` 语法高亮、通过 `pnpm` 本地引入的 `katex`/`mathjax` 数学渲染，并在构建期使用 React 19 + Vite 8 预渲染完整静态站点（SSG）及客户端交互岛。

```mermaid
flowchart TD
  SRC["Markdown (Frontmatter) · .ipynb · .bib · assets/"] --> ENG["Rust 纯数据引擎 (texel-engine)"]
  CFG["texel.config.ts"] --> CLI["Node.js CLI (texel)"]
  CLI -- "编译配置 JSON (stdin)" --> ENG
  ENG -- "site-ir.json · graph.json · search.json · diagnostics.json · 净化资产" --> CLI
  CLI --> FE["前端管线：i18n · Shiki · KaTeX/MathJax · React 19 SSG · Vite 8"]
  FE --> OUT["dist/ 静态 HTML + 交互岛"]
  FE --> DEV["texel dev (Vite HMR 增量预览)"]
```

## 2. 仓库与包拆分（pnpm Monorepo + Rust Workspace）

### 2.1 Rust Workspace（零 HTML crate）
- `crates/core`：强类型数据模型、YAML Frontmatter 结构、IR / Graph / Search / Diagnostic 契约、路径安全校验。
- `crates/parser`：Markdown、自定义环境块、Callout、数学公式、表格、图组、视频、引用与原始字节 span 解析器（不含 `\include`）。
- `crates/compiler`：内容发现（`blogs/`、`books/`、`about`）、符号表、编号、引用与反链解析、Hayagriva CSL 文献、Notebook 适配与净化、知识图谱计算、增量缓存。
- `crates/engine`：超薄原生可执行文件 `texel-engine`，仅面向 Node.js 提供 JSON stdin/stdout/目录协议。
- **已规划移除**：`crates/render-html`（在 v2 迁移完成后彻底删除）。

依赖方向严格单向：`engine → compiler → parser → core`。

### 2.2 Node.js / pnpm Workspace（`packages/`）
- `packages/create-texel`：项目脚手架包，供用户直接运行 `pnpm create texel` / `npm create texel` 初始化站点与 `package.json` 脚本。
- `packages/texel`：主 npm 包（对外暴露 `texel` 全部命令：`new book/part/chapter/blog`、`dev`、`build`、`preview`、`check`、`graph`、`format`、`trust`；内含配置加载器、平台二进制解析器与 SSG 构建编排）。
- `packages/theme-default`（由现有 `web/` 演进）：React 19 SSG 页面模板与交互岛（`<SearchPalette />`、`<HoverPreview />`、`<Lightbox />`、`<BackToTop />`、`<KnowledgeGraph />`）、Tailwind CSS v4 三层 Zinc + Cobalt 视觉系统、前端 i18n 字典。
- `packages/engine-*`：各平台 Rust 引擎二进制子包（`win32-x64`、`darwin-arm64`、`darwin-x64`、`linux-x64-gnu`、`linux-arm64-gnu`），通过主包 `optionalDependencies` 自动按平台安装。
- `workers/python`：独立 Python Notebook 执行 worker（仅 `--execute` 且显式 `trust` 后调用）。

## 3. 内容组织与存储

- **用户源文件（严格只读）**：
  - `texel.config.ts`（站点、主题、样式、编译配置唯一入口）
  - `blogs/<slug>/index.md`（Hexo 风格 Frontmatter，正文 `#` 须与 Frontmatter `title` 一致）
  - `books/<slug>/index.md`（`parts` 或 `chapters` 二选一；可选 `bibliography`、`appendices`）
  - `books/<slug>/<part>/index.md`（有 Part 时声明 `chapters`）
  - 原子单章 `*.md` / `*.ipynb`（不拆子目录、不拆 section；`#` 恒为章标题，`##` 恒为节标题；图片放 `assets/`）
  - `about/index.md`（或 `about.md`）
- **派生产物（可随时删除重建）**：
  - `.texel/cache/`：Rust 增量解析、Notebook 执行与静态数学预编译缓存
  - `.texel/ir/`：Rust 引擎输出的确定性 JSON IR 与内容哈希媒体资产
  - `dist/`（由 `site.output` 配置）：Node SSG 生成的最终静态站点

## 4. 增量构建与开发体验

- **修改纯样式 / 前端配置（如 `theme.table.style`、配色 token、导航、i18n）**：Rust `config_hash` 不变，直接复用 `.texel/ir/`，仅触发 Node/Vite 前端重新渲染（毫秒级）。
- **修改单章 Markdown**：Rust 增量解析命中未变章缓存，快速更新编号、引用、图谱与 IR JSON，Node 侧仅重渲染受影响的 SSG 页面或通过 Vite HMR 局部刷新浏览器。
- **失败保护**：所有输出先写入临时 staging 目录，完成链接与资产完整性验证后再原子切换；失败时完整保留上次成功产物。

## 5. 安全边界

- **不可信输入假设**：所有 Markdown 文本、Notebook HTML/SVG、外链与属性均视为不可信数据。
- **路径隔离**：项目根内相对 POSIX 路径，通过 `canonicalize` 严格禁止越界、符号链接与重解析点；Windows 大小写碰撞报错。
- **执行与渲染安全**：默认禁 raw HTML；Notebook 默认不执行，`--execute` 需显式 `trust`（且不将 Python 权限称为沙箱）；Notebook MIME HTML/SVG 在 Rust 引擎期强制净化；静态 HTML 默认遵循严格 CSP，本地化数学库后无需向第三方 CDN 放宽脚本策略。
- **日志脱敏**：不向日志、IR 或构建产物写入 token 或绝对私有磁盘路径。
