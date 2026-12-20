# 实施路线图（Roadmap）

> 权威架构决策：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [产品待办](BACKLOG.md)  
> 原则：每个 milestone 独立垂直切片交付，先加 failing fixture，代码与规范/测试同步验收。

---

## Texel v2 演进路线（当前主线：M35–M46）

Texel v2 将架构重构为 **纯数据 Rust 编译引擎（`texel-engine`）+ Node.js/React 19 SSG 渲染前端（`texel` npm 包）+ Markdown/YAML Frontmatter 书博组织 + `texel.config.ts` 全前端样式配置**。

| 阶段 | 里程碑名称 | 核心垂直切片与交付物 | 退出门禁（Exit Gate） |
| --- | --- | --- | --- |
| **M35** ✓ | **Rust 纯数据引擎与 IR v3 契约** | - 新建 `crates/engine`（`texel-engine` 二进制），接收 `--config-stdin` JSON 配置<br>- 实现 Markdown + YAML Frontmatter 内容发现（`blogs/<slug>/index.md`、`books/<slug>/index.md` 有/无 Part、单文件原子章 `*.md`/`*.ipynb`、`about/index.md`）<br>- 实现博客/书/Part/章的 `#` 与 Frontmatter `title` 一致性校验（`E0105`）、`parts`/`chapters` 互斥校验<br>- 输出确定性 IR v3：`site-ir.json`、`graph.json`、`search.json`、`diagnostics.json`（含 `key + params` 结构化 i18n 载荷）、`assets-manifest.json`（CSL 文献输出 `StyledSpan[]`、表格 `style` 等作为 `meta.attrs` 透传，零 HTML） | 已验收（见 [M35 报告](../milestones/m35/REPORT.md)） |
| **M36** ✓ | **Node.js CLI、`texel.config.ts` 与前端 i18n** | - 建立 `pnpm` Monorepo（`packages/texel`）<br>- 实现 `texel.config.ts` / `.js` 加载与强类型 `defineConfig()` 校验（分离前端样式配置与引擎编译配置）<br>- 实现对外 npm/pnpm 命令：`texel new book/part/chapter/blog`（自动生成合法目录、Frontmatter 与 `#` 标题）、`texel check` / `texel graph` / `texel format` / `texel trust`，通过子进程调用 `texel-engine`<br>- 落地前端统一 i18n（中/英/日 + 自定义扩展），同时驱动终端结构化诊断翻译与前端界面/数学标签 | 已验收（见 [M36 报告](../milestones/m36/REPORT.md)） |
| **M37** ✓ | **React 19 SSG 静态站点渲染与本地公式/高亮管线** | - 消费 `site-ir.json`、`graph.json`、`search.json`，使用 React 19 + Vite 8 + Tailwind CSS v4 预渲染全部页面（首页、书架、书页、Part、单章、博客列表、文章页、归档、标签、关于、图谱）<br>- 全量样式归前端：默认表格样式（`theme.table.style`）+ 单表 `meta.attrs.style` 覆写、配色 token、字体切换<br>- 接入 `shiki` 构建期双主题代码高亮，以及通过 `pnpm` 本地引入的 `katex` / `mathjax`（支持 `static` 预编译缓存与 `dynamic` 本地打包，零强制 CDN）<br>- 接入 React 交互岛（`<SearchPalette />`、`<HoverPreview />`、`<Lightbox />`、`<BackToTop />`、`<KnowledgeGraph />`） | 已验收（见 [M37 报告](../milestones/m37/REPORT.md)） |
| **M38** ✓ | **`texel dev`（Vite HMR）、`create-texel` 与增量联调** | - 实现 `texel dev` 与 `texel preview`（支持视频 Range 分段读取）<br>- 监听 Markdown / Frontmatter / `texel.config.ts` 变更：改纯前端样式配置直接跳过 Rust 引擎秒级重渲染，改单章内容触发 Rust 增量重编 + 局部热更新<br>- 实现 `create-texel`（`pnpm create texel` / `npm create texel`）与 `texel init`，生成标准 `package.json` 脚本、v2 目录与 `texel.config.ts` | 已验收（见 [M38 报告](../milestones/m38/REPORT.md)） |
| **M39** ✓ | **彻底退场 v1：删除 `crates/render-html`、`texel.toml` 与 `\include`** | - 删除 `crates/render-html`、旧 `crates/cli` HTML 渲染路径、v1 TOML 解析与 `\include` 语法<br>- 全量迁移 `examples/`（`minimal-book`、`minimal-blog`、`textbook`、`site`）与 `site/` 官网至 v2 目录结构与 `texel.config.ts`<br>- 全量迁移 Rust / Python / Playwright 测试与三语用户手册 | 已验收（见 [M39 报告](../milestones/m39/REPORT.md)） |
| **M40** ✓ | **npm 多平台二进制打包与发布流水线** | - 创建 5 平台二进制子包（`@texel/engine-win32-x64`、`darwin-arm64`、`darwin-x64`、`linux-x64-gnu`、`linux-arm64-gnu`）并在主包 `texel` 中通过 `optionalDependencies` 引用，同步发布 `create-texel`<br>- 配置 GitHub Actions 跨平台编译、许可/第三方声明审计与 npm 发布工作流<br>- 在干净的 Windows / Linux / macOS 环境中通过本地 tarball 实测 `pnpm create texel`、`pnpm texel new book/blog` 与 `pnpm build` | 已验收（见 [M40 报告](../milestones/m40/REPORT.md)） |
| **M41** ✓ | **全前端三语适配（中/英/日）与作品级语言配置** | - 前端统一适配中（`zh-CN`）、英（`en`）、日（`ja`）三语结构化标签（如「第 I 部分 / Part I / 第 I 部」、「第 1 章 / Chapter 1 / 第 1 章」、「附录 / Appendix / 付録」、全部数学环境、图/表、导航、阅读时间、交互岛与知识图谱界面），Rust 引擎保持语言无关<br>- 支持站点全局 `texel.config.ts` 配置默认语言，同时支持单本书（`books/<slug>/index.md`）或单篇博客（`blogs/<slug>/index.md`）通过 Frontmatter `lang` 单独覆写<br>- 严格禁止单本书内部混配多语言（Part 与单章 Frontmatter 禁止声明 `lang`/`locale`），详见 [ADR 0051](../adr/0051-v2-trilingual-i18n-and-work-locale.md) | 已验收（见 [M41 报告](../milestones/m41/REPORT.md)） |
| **M42** ✓ | **Markdown 与 Notebook 并行编译管线** | - 支持 `--jobs <N>` 受限并发：Rust 引擎拆分「串行发现 → 并行解析/净化/独立 Notebook 执行 → 按原声明顺序确定性归并」<br>- 多份 `.ipynb` 在 `--execute` 模式下支持受限并发跑独立 Python worker（单本 `.ipynb` 内 cells 仍严格串行；缓存原子写入防竞争）<br>- 接入 `notebook.maxConcurrency` 与 CLI `-j/--jobs`，详见 [ADR 0052](../adr/0052-v2-parallel-deterministic-compilation.md) | 已验收（见 [M42 报告](../milestones/m42/REPORT.md)） |
| **M43** ✓ | **多标签页内容块（Multi-Tab / `tabs`）** | - Rust 解析器新增 `:::: tabs` / `::: tab {title="..."}` 容器语法与纯数据 `BlockIrV3::Tabs`（支持嵌套公式、代码块、表格、引用与 `sync` 分组同步）<br>- React 19 SSG + 客户端交互岛实现 WAI-ARIA `tablist` 键盘导航、同组 `localStorage` 持久化、跨 Tab 锚点跳转自动切换与打印全展开，详见 [ADR 0053](../adr/0053-v2-multi-tab-blocks.md) | 已验收（见 [M43 报告](../milestones/m43/REPORT.md)） |
| **M44** | **博客元数据、个人资料与内容导航** | 扩展 Frontmatter 与 site.profile，增加 Sketchfab、Desmos 与 YouTube 按需嵌入，详见 [M44 计划](../milestones/m44/PLAN.md) | 已实现，见 [本地验收](../milestones/m44/REPORT.md)。外部平台在线验收待复测 |
| **M45** | **Ink 交互终端与项目反馈** | 清单文件树、诊断筛选、分阶段构建统计与跨平台 PTY | [本地验收](../milestones/m45/REPORT.md)，远端 CI 待核实 |
| **M46** | **博客阅读与公开发布** | 资料侧栏、全站统计、时间导航、相关文章、许可、分享与订阅 | [本地验收](../milestones/m46/REPORT.md) |

**依赖顺序**：`M35 → M36 → M37 → M38 → M39 → M40 → M41 → M42 → M43 → M44 → M45 → M46`。

---

## 后续计划（待排期）

两项工作都允许破坏性变更（breaking changes）。实施时在发布说明中列出受影响的用户、旧用法和迁移步骤。

- [E11 逐套审查与打磨主题](../milestones/theme-review/PLAN.md)允许各主题独立设计页面布局、导航、组件与动效。
- [E12 清理旧文档与代码，审查全部 Markdown 扩展](../milestones/cleanup-syntax/PLAN.md)可精简公开接口、删除旧兼容层或重新设计扩展语法。

## 已收录，暂缓实施

按[后续计划](../milestones/deferred-features/PLAN.md)与[待办清单](../milestones/deferred-features/TODO.md)跟踪第三方主题注册、视觉回归、导出和知识图谱增强。

---

## v1 历史里程碑归档（M0–M34，已完成）

以下为 Texel v1（Rust 单二进制 + `render-html` + TOML 清单时代）的完整历史交付记录，供追溯核心编译器算法与早期决策（M35 起由 v2 架构演进接管）：

- **M0–M6（核心编译器 MVP）**：M0 技术选型与安全补丁（`docs/milestones/m0/REPORT.md`）、M1 单页解析与数学环境、M2 多页编号与交叉引用、M3 三线表/图组/CSL/双数学引擎、M4 Notebook 外部 Python Worker 与安全净化、M5 知识图谱/反链/搜索/声明式环境、M6 增量缓存与 `watch`/`serve`。
- **M7–M12（多作品出版与章布局）**：多作品站点、独立书与博客、跨作品引用与未收录预览、NewCM 字体、按章合并输出（[ADR 0019–0026](../adr/)）。
- **M13–M21（文档、示例、官网、分发与诊断）**：配置与命令参考自动核对、四套示例重建、官网迁至多作品站点、作品元数据、三语手册同步、发行包评估、公开 Rustdoc、近似键/标题冲突诊断与三语诊断（[ADR 0027–0036](../adr/)）。
- **M22–M31（阅读交互、排版、媒体、原生图谱与 Callout）**：代码复制、无障碍图片灯箱、中文排版规范与 `texel format`、本地视频嵌入与 Range 服务、第一方 Canvas 知识图谱（Barnes-Hut 四叉树与实时物理模拟）、CSL 语言归档稳定性修复、Callout 双语法（[ADR 0037–0045](../adr/)）。
- **M32a–M34（主题收拢、个人站点、表格样式与 `web/` 雏形）**：收拢唯一默认主题、补齐关于/归档/标签页、三线表与普通表格双样式、建立独立 `web/` 前端工程（pnpm + Vite 8 + React 19 + Tailwind 4 + Radix + Fuse + Floating UI）并统一全站极简单栏排版（[ADR 0046–0049](../adr/)）。
