# 实施路线图（Roadmap）

> 权威架构决策：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [产品待办](BACKLOG.md)  
> 原则：每个 milestone 独立垂直切片交付，先加 failing fixture，代码与规范/测试同步验收。

---

## Texel v2 演进路线（当前主线：M35–M40）

Texel v2 将架构重构为 **纯数据 Rust 编译引擎（`texel-engine`）+ Node.js/React 19 SSG 渲染前端（`texel` npm 包）+ Markdown/YAML Frontmatter 书博组织 + `texel.config.ts` 全前端样式配置**。

| 阶段 | 里程碑名称 | 核心垂直切片与交付物 | 退出门禁（Exit Gate） |
| --- | --- | --- | --- |
| **M35** | **Rust 纯数据引擎与 IR v3 契约** | - 新建 `crates/engine`（`texel-engine` 二进制），接收 `--config-stdin` JSON 配置<br>- 实现 Markdown + YAML Frontmatter 内容发现（`blogs/<slug>/index.md`、`books/<slug>/index.md` 有/无 Part、单文件原子章 `*.md`/`*.ipynb`、`about/index.md`）<br>- 实现博客/书/Part/章的 `#` 与 Frontmatter `title` 一致性校验（`E0105`）、`parts`/`chapters` 互斥校验<br>- 输出确定性 IR v3：`site-ir.json`、`graph.json`、`search.json`、`diagnostics.json`（含 `key + params` 结构化 i18n 载荷）、`assets-manifest.json`（CSL 文献输出 `StyledSpan[]`、表格 `style` 等作为 `meta.attrs` 透传，零 HTML） | `texel-engine` 在 Windows/Linux 通过单元/集成/IR-golden 测试；不含任何 HTML/CSS 输出；全量/增量 JSON 字节确定 |
| **M36** | **Node.js CLI、`texel.config.ts` 与前端 i18n** | - 建立 `pnpm` Monorepo（`packages/texel`、`packages/create-texel`、`packages/theme-default`）<br>- 实现 `texel.config.ts` / `.js` 加载与强类型 `defineConfig()` 校验（分离前端样式配置与引擎编译配置）<br>- 实现对外 npm/pnpm 命令：`texel new book/part/chapter/blog`（自动生成合法目录、Frontmatter 与 `#` 标题）、`texel check` / `texel graph` / `texel format` / `texel trust`，通过子进程调用 `texel-engine`<br>- 落地前端统一 i18n（中/英/日 + 自定义扩展），同时驱动终端结构化诊断翻译与前端界面/数学标签 | `pnpm texel new book/blog` 与 `pnpm texel check` 在无 `texel.toml` 情况下正常运行，三语报错定位精准 |
| **M37** | **React 19 SSG 静态站点渲染与本地公式/高亮管线** | - 消费 `site-ir.json`、`graph.json`、`search.json`，使用 React 19 + Vite 8 + Tailwind CSS v4 预渲染全部页面（首页、书架、书页、Part、单章、博客列表、文章页、归档、标签、关于、图谱）<br>- 全量样式归前端：默认表格样式（`theme.table.style`）+ 单表 `meta.attrs.style` 覆写、配色 token、字体切换<br>- 接入 `shiki` 构建期双主题代码高亮，以及通过 `pnpm` 本地引入的 `katex` / `mathjax`（支持 `static` 预编译缓存与 `dynamic` 本地打包，零强制 CDN）<br>- 接入 React 交互岛（`<SearchPalette />`、`<HoverPreview />`、`<Lightbox />`、`<BackToTop />`、`<KnowledgeGraph />`） | `texel build` 产出完整静态站点；全量 Playwright E2E（含公式、引用、三线表/普通表、灯箱、图谱、离线零外网、明暗主题）通过 |
| **M38** | **`texel dev`（Vite HMR）、`create-texel` 与增量联调** | - 实现 `texel dev` 与 `texel preview`（支持视频 Range 分段读取）<br>- 监听 Markdown / Frontmatter / `texel.config.ts` 变更：改纯前端样式配置直接跳过 Rust 引擎秒级重渲染，改单章内容触发 Rust 增量重编 + 局部热更新<br>- 实现 `create-texel`（`pnpm create texel` / `npm create texel`）与 `texel init`，生成标准 `package.json` 脚本、v2 目录与 `texel.config.ts` | 修改样式/正文实时热更新稳定；构建失败保留上次 `dist/`；`pnpm create texel && pnpm build` 零错误 |
| **M39** | **彻底退场 v1：删除 `crates/render-html`、`texel.toml` 与 `\include`** | - 删除 `crates/render-html`、旧 `crates/cli` HTML 渲染路径、v1 TOML 解析与 `\include` 语法<br>- 全量迁移 `examples/`（`minimal-book`、`minimal-blog`、`textbook`、`site`）与 `site/` 官网至 v2 目录结构与 `texel.config.ts`<br>- 全量迁移 Rust / Python / Playwright 测试与三语用户手册 | 仓库内 Rust 代码零 HTML/CSS/JS；全量 `cargo test`、`pytest`、`pnpm test` 与所有示例/官网构建全绿 |
| **M40** | **npm 多平台二进制打包与发布流水线** | - 创建 5 平台二进制子包（`@texel/engine-win32-x64`、`darwin-arm64`、`darwin-x64`、`linux-x64-gnu`、`linux-arm64-gnu`）并在主包 `texel` 中通过 `optionalDependencies` 引用，同步发布 `create-texel`<br>- 配置 GitHub Actions 跨平台编译、许可/第三方声明审计与 npm 发布工作流<br>- 在干净的 Windows / Linux / macOS 环境中通过本地 tarball 实测 `pnpm create texel`、`pnpm texel new book/blog` 与 `pnpm build` | 跨平台二进制解析、退出码、Notebook worker 集成与许可证清单全部自动化验收通过 |

**依赖顺序**：`M35 → M36 → M37 → M38 → M39 → M40`（每阶段完成后均可在独立分支/PR 上完整验收，不破坏既有稳定基线直到 M39 正式切换）。

---

## v1 历史里程碑归档（M0–M34，已完成）

以下为 Texel v1（Rust 单二进制 + `render-html` + TOML 清单时代）的完整历史交付记录，供追溯核心编译器算法与早期决策（M35 起由 v2 架构演进接管）：

- **M0–M6（核心编译器 MVP）**：M0 技术选型与安全补丁（`docs/milestones/m0/REPORT.md`）、M1 单页解析与数学环境、M2 多页编号与交叉引用、M3 三线表/图组/CSL/双数学引擎、M4 Notebook 外部 Python Worker 与安全净化、M5 知识图谱/反链/搜索/声明式环境、M6 增量缓存与 `watch`/`serve`。
- **M7–M12（多作品出版与章布局）**：多作品站点、独立书与博客、跨作品引用与未收录预览、NewCM 字体、按章合并输出（[ADR 0019–0026](../adr/)）。
- **M13–M21（文档、示例、官网、分发与诊断）**：配置与命令参考自动核对、四套示例重建、官网迁至多作品站点、作品元数据、三语手册同步、发行包评估、公开 Rustdoc、近似键/标题冲突诊断与三语诊断（[ADR 0027–0036](../adr/)）。
- **M22–M31（阅读交互、排版、媒体、原生图谱与 Callout）**：代码复制、无障碍图片灯箱、中文排版规范与 `texel format`、本地视频嵌入与 Range 服务、第一方 Canvas 知识图谱（Barnes-Hut 四叉树与实时物理模拟）、CSL 语言归档稳定性修复、Callout 双语法（[ADR 0037–0045](../adr/)）。
- **M32a–M34（主题收拢、个人站点、表格样式与 `web/` 雏形）**：收拢唯一默认主题、补齐关于/归档/标签页、三线表与普通表格双样式、建立独立 `web/` 前端工程（pnpm + Vite 8 + React 19 + Tailwind 4 + Radix + Fuse + Floating UI）并统一全站极简单栏排版（[ADR 0046–0049](../adr/)）。
