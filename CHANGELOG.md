# Changelog

## Unreleased · M40

完成 Texel v2 跨平台 npm 分发与发布流水线收官：新增 5 个平台原生 Rust 引擎 npm 子包（`@texel/engine-{win32-x64,darwin-arm64,darwin-x64,linux-x64-gnu,linux-arm64-gnu}`）并在 `packages/texel` 通过 `optionalDependencies` 绑定，随主包内置 `workers/python` 与自动解析 `resolveWorkerDir()`；新增 `scripts/package-npm.mjs` 打包脚本（自动生成 `THIRD-PARTY-LICENSES.md`、`.tgz` 与 `.sha256`，替代旧 `scripts/package.py`）；全面升级 `.github/workflows/{ci,pages,release}.yml` 支持 5 平台编译、GitHub Pages v2 部署与 npm provenance 发布；通过 `tests/m40/test_npm_tarball_e2e.mjs` 干净环境本地 tarball 端到端验收。详情见 [M40 报告](docs/milestones/m40/REPORT.md)。

## Unreleased · M39

彻底退场 Texel v1 并完成全仓向 v2 切换：删除 `crates/render-html`、`crates/cli`、8 个 v1 专属编译器模块、`Cargo.toml` 中的 `toml` 依赖、`Block::Include` 与全部 TOML 解析逻辑（`\include` 统一报 `E0106`），使 Rust 工作区真正零 HTML/CSS/JS/TOML；将 `web/scripts/build.mjs` 输出直指 `packages/texel/assets/`；将全部 4 套示例（`minimal-book`、`minimal-blog`、`site`、`textbook`）与 `site/` 官网（53 页）全量迁移为 `texel.config.ts` + Markdown/YAML Frontmatter 结构；同步迁移 Rust / Node / Python / Playwright 测试套件、同步脚本与三语 README/核心手册。详情见 [M39 报告](docs/milestones/m39/REPORT.md)。

## Unreleased · M38

落地 Texel v2 开发预览与项目脚手架闭环：拆分两阶段渲染 `renderSiteFromIr` 并禁用 `jiti` 缓存支持热重载 `texel.config.ts`；新增回环静态预览服务器 `texel preview`（严格路径防穿越与完整 RFC 9110 HTTP Byte Range `206`/`416` 视频分段支持）；新增实时开发服务器 `texel dev`（防抖监听全目录变更，修改前端样式/主题/i18n 配置直接跳过 Rust `texel-engine` 毫秒级重渲染，修改内容触发增量构建，支持 SSE 自动刷新与编译错误浮层且失败保留上次可用 `dist/`）；新增 `texel init` 与独立零依赖工作区脚手架包 `packages/create-texel`（`pnpm create texel` / `npm create texel`），并通过全量 Node 集成测试与 Playwright 实时热更新浏览器 E2E 验收。详情见 [M38 报告](docs/milestones/m38/REPORT.md)。

## Unreleased · M37

落地 Texel v2 React 19 SSG 静态站点渲染管线（`texel build`）：在 `packages/texel` 消费 Rust 纯数据引擎产出的 IR v3（`site-ir.json` / `graph.json` / `search.json` / `assets-manifest.json`），使用 React 19 预渲染全部 12 类静态页面与严格 `'self'` CSP；接入 `shiki@3.23.0` 构建期双主题代码高亮，以及通过 `pnpm` 本地引入的 `katex@0.19.1` 与 `mathjax@4.1.3` + `@mathjax/mathjax-tex-font@4.1.3`（支持 `static` 预编译缓存与 `dynamic` 本地自包含运行包，全组合 100% 离线零 CDN）；全量表格样式（`theme.table.style` + 单表覆写）、配色 token 与三语前端 i18n 完全归属前端，接入 Radix 搜索、Floating UI 悬停预览、灯箱与知识图谱交互岛并通过原子 staging 发布与 Playwright 离线浏览器 E2E 验收。详情见 [M37 报告](docs/milestones/m37/REPORT.md)。

## Unreleased · M36

落地 Texel v2 Node.js CLI 主包（`packages/texel` + 根 `pnpm-workspace.yaml`）：新增强类型 `texel.config.ts` 加载与 `defineConfig()` 校验（严格分离前端样式配置与引擎编译配置）、全前端 i18n 模块（内置 `zh-CN` / `en` / `ja` 与自定义语言扩展，同时覆盖 UI 文案、数学标签与 Rust 结构化诊断的彩色源码片段翻译）、`texel-engine` 跨平台子进程调用桥接，以及完整对外 npm/pnpm 命令（`texel new book/part/chapter/blog`、`check`、`graph`、`format`、`trust`）。详情见 [M36 报告](docs/milestones/m36/REPORT.md)。

## Unreleased · M35

落地 Texel v2 首个里程碑（[ADR 0050](docs/adr/0050-v2-rust-engine-and-node-ssg.md)）：新建零 HTML 依赖的纯数据 Rust 编译引擎二进制 `crates/engine`（`texel-engine`，支持 `compile` / `check` / `format` / `trust` 与 `--config-stdin`）；在 `texel-core` 定义 IR v3 数据契约（`site-ir.json`、`graph.json`、`search.json`、`diagnostics.json`、`assets-manifest.json`）；在 `texel-parser` 实现零外部依赖、保留精确 UTF-8 字节偏移的 YAML Frontmatter 解析器；在 `texel-compiler` 实现 `blogs/<slug>/index.md`、有/无 Part 的 `books/<slug>/index.md`、原子单文件章（`*.md`/`*.ipynb`）与 `about` 目录发现、标题一致性校验（`E0105`）、`parts`/`chapters` 互斥校验、Hayagriva CSL 结构化 `StyledSpanV3` 输出与原子 staging 发布。详情见 [M35 报告](docs/milestones/m35/REPORT.md)。

## Unreleased · M34

新建独立前端工程 `web/`（`pnpm 10` 管理，引入最新 Vite 8 + React 19.3 + TypeScript 7 + Tailwind CSS 4.3 + `@tailwindcss/typography` + `@radix-ui/react-dialog` + `fuse.js` + `@floating-ui/dom` + `lucide-react` + `katex`），编译为确定性 IIFE/CSS 产物嵌入 Rust 单二进制，并推倒重构全站 UI/UX（极简现代单栏 + 书籍阅读风格）：采用三层 Zinc + Cobalt Token（浅色纯白 `#ffffff` + `#2563eb`；深色深中性炭 `#0c0c0e` + `#60a5fa`）；站点全页（含书籍与图谱）共享唯一 `76rem` 极简顶栏与持久化导航（移动端单行 56px + 折叠抽屉）；彻底移除博客双栏卡片，首页/书架/博客列表/博客文章/归档/标签/关于全部统一为 `45rem` 居中纯净单栏（文章内置可折叠目录）；仅书籍正文保留可折叠/调宽章节目录树与宽屏右侧吸顶目录；搜索命令面板、悬停预览卡、灯箱与回顶进度胶囊全面升级为 React 19 交互岛组件；图谱默认聚焦连通节点并优化 Canvas 标签可读性。详情见 [M34 报告](docs/milestones/m34/REPORT.md)。

## Unreleased · M33

新增表格样式配置：支持在根清单 `texel.toml`（及 v2 的 `book.toml` `[table]`、`blog.toml` `[articles.table]`）通过 `[table] style = "three-line" | "normal"` 统一选择学术三线表（默认）或带完整边框与表头底色的普通表格；同时支持通过 `::: table {style="normal"}` / `style="three-line"`（以及 Notebook 单元格 `#| tbl-style:`）单独覆写某个表格，自动适配浅色/深色主题与增量构建缓存。详情见 [M33 报告](docs/milestones/m33/REPORT.md)。

## Unreleased · M32b

强化个人网站形态：新增 `[about]` 独立关于页（完整接入 Texel Markdown、数学、Callout、跨作品引用与反链管线）、博客文章 `updated` 更新日期、编译期确定性中英混排字数与预计阅读时间、文章/书籍/书籍单章全量 `tags` 支持（聚合至全站 `tags/index.html` 或独立书 `tags.html`）、纯粹首页与独立 `books/` / `blog/` / `blog/archives/` 分离、书籍章页去重目录，以及智能默认与可选 `[[nav]]` 自定义顶栏导航。详情见 [M32b 报告](docs/milestones/m32b/REPORT.md)。

## Unreleased · M32a

移除旧 Typora 内置主题（`github` / `newsprint` / `night` / `pixyll` / `whitey`）与 `academic` 别名，收拢为唯一默认旗舰主题 `default`：浅色采用学术墨蓝强调色，暗黑采用 NexT 纯深炭灰画布，顶栏支持无衬线 / 衬线字体切换与明暗切换；按页面形态统一打造个人首页（扁平通透 + 非对称 Hero）、博客文章（NexT 双栏卡片 + 目录/概览切换 + 滚动百分比回顶）与书籍阅读（mdBook 可折叠/拖宽章节树 + 上下章导航）三套壳层。详情见 [M32a 报告](docs/milestones/m32a/REPORT.md)。

## Unreleased · M31

新增 Callout 提示块双语法支持：兼容 Obsidian / GitHub 风格 `> [!type][+|-]` 引用块语法与可嵌套 Texel 自定义块的 `::: callout` 容器语法，内置 11 种语义类型与中/日/英默认标题，未知类型或非法折叠属性报 `E0103`。输出零 JS 原生 `<aside>` / `<details>` 语义 HTML、静态 SVG 图标与浅/深色主题变量，完整接入公式、静态数学预编译、交叉引用、文献、图谱与 `texel format`。详情见 [M31 报告](docs/milestones/m31/REPORT.md)。

## Unreleased · M30

原生 Canvas 图谱升级为确定性 Barnes-Hut 四叉树斥力与视口裁剪，新增按度数缩放节点、拖动节点实时拉动邻居并自动阻尼休眠的持续物理模拟，以及侧边栏可折叠布局参数面板（中心引力、节点斥力、连接拉力、连接距离、箭头开关与一键重置），并完成 1,057 节点大规模全局图性能验收。详情见 [M30 报告](docs/milestones/m30/REPORT.md)。

## Unreleased · M29

内置 CSL 语言归档解码失败统一返回 `E0002` 并阻止发布；内置样式归档（`gb-t-7714-2015-numeric`、`apa`、`ieee`）改为显式枚举映射并消除 `ieee` 的静默回退，补充独立样式与语言归档单测及多进程回归测试。完成 `0xC0000005` 稳定性排查与本机 Windows 全量验收及 WSL Linux Rust/CSL 验收，详情见 [M29 报告](docs/milestones/m29/REPORT.md)。

## Unreleased · M28

图谱改用第一方 Canvas 渲染器，支持固定初始布局、节点拖动、空白平移、指针锚点缩放和双指缩放，保留筛选、邻居高亮、富文本预览、跳转和键盘列表。移除 Cytoscape 依赖与许可打包；持续物理模拟和布局参数调节留待后续。验收情况及既有 CSL 故障见 [M28 报告](docs/milestones/m28/REPORT.md)。

## 0.1.0 — 首个版本

- 项目命名为 **Texel**，提供 `texel` CLI：`init` `check` `build` `graph` `watch` `serve` `trust`。
- Markdown 与 Jupyter Notebook 源；环境、公式、编号、交叉引用、BibTeX/CSL、三线表、图与图组。
- 交互式知识图谱（力导向布局）、反向链接、悬停预览、对象搜索。
- light / dark 主题。
- 增量构建、`watch`、`serve`；KaTeX / MathJax 双渲染器；全部资源离线内置。
- 发行包（`scripts/package.py`）与 GitHub Actions CI / Release。

## Unreleased · M7–M10

新增 v2 项目、独立书与文章、create/add、选择性导出、跨作品引用与未收录预览、MathJax NewCM。默认阅读排版沿用 v1，academic 兼容映射到 default。v1 继续兼容。[迁移说明](docs/manual/09-publication.md)
