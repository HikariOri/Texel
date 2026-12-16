# Implementation milestones
每阶段独立 PR，可在 CI 验收。不得提前实现所有后续 crate。

尚未排入里程碑的需求见[产品待办](BACKLOG.md)。选定下一阶段范围时，在对应的里程碑任务清单中引用待办编号。

2026-12-11：M0 原型（`docs/milestones/m0/REPORT.md`）、M1 单页（`docs/milestones/m1/REPORT.md`）、M2 多页编号引用（`docs/milestones/m2/REPORT.md`）、M3 三线表/图组/CSL/双数学引擎（`docs/milestones/m3/REPORT.md`）、M4 Notebook 适配/外部 Python Worker/缓存与信任（`docs/milestones/m4/REPORT.md`）、M5 知识图谱/反链/悬停预览/对象搜索/声明式环境注册（`docs/milestones/m5/REPORT.md`）与 M6 增量编译/`watch`/`serve`（`docs/milestones/m6/REPORT.md`）均已完成本机 Windows/Linux 与离线浏览器验收（PRD R01–R12 全部满足）；远端 CI 待运行。M7+ 后续扩展未开始。
| 阶段 | 实施内容 | Exit gate |
|---|---|---|
| M0 | 文档级验证后执行技术 spike、ADR、锁依赖、仓库/CIs | TECH_STACK 关键技术 spike 记录；关键失败决策解决 |
| M1 | core/parser/CLI、单页 HTML、数学环境、source span | T01–03；init/check/build 可跑；无 GUI |
| M2 | book config/tree、TOC、symbol table、numbering、refs | T04–07,T22,T23；示例全局引用 |
| M3 | 三线表、图布局、CSL、双 math backend | T08–12；离线可读 |
| M4 | ipynb adapter、worker、缓存与信任 | T13–17；真实 Python 环境通过 |
| M5 | graph/反向引用、对象搜索、注册扩展 | T18,T21，图谱可交互；R01–R12 全满足 |
| M6 | watch/serve、增量解析缓存与按页差异渲染、取消与冲突防护 | T19,T20；全量/增量确定性一致，Windows/Linux CI |
| M7+ | LSP、PDF、WASM、Tantivy、更多语言 | 独立需求与 ADR，不阻塞 v1 |
依赖：M1→M2→M3→M4→M5→M6；M0 spike 可以在实现前独立开展。M1 renderer 用 KaTeX；M3 支持 MathJax。M0 失败可更换工具，不改变语义合同，先修改规范。发布准备：安装、离线包、许可证、备份恢复、迁移说明、公开 schema、示例、CI 与测试报告。版本 v0.x 允许受控 schema 变更，v1 稳定后做迁移。

2026-12-11：ADR 0013 追加 light/dark 主题与力导向交互图谱（assets/theme.js、theme.css 变量、graph.js cose 布局），属 M5 输出增强。

## M7–M10 多作品出版

- [x] M7　v2 清单与 create/add，ADR 0019–0020。
- [x] M8　独立书、文章、集合和选择发布，ADR 0021。
- [x] M9　跨作品引用和未收录预览，ADR 0022。
- [x] M10　沿用 v1 默认主题与支持 NewCM，ADR 0023–0024。

本阶段图谱只适配作品 ID 和发布范围。交互与视觉重构见[产品待办](BACKLOG.md)第 04 项。

[使用示例](../manual/09-publication.md)

## M11　按章编排

- [x] 14a、14b、17　v2 可选章布局。支持单文件或分节写作、三级目录、标题一致性诊断及按章增量发布。见 [ADR 0025](../adr/0025-chapter-layout.md)、[任务清单](../milestones/m11/TASKS.md)与[本地验收](../milestones/m11/REPORT.md)。

## M12　书籍分层引入

- [x] 15、18　v2 书籍统一按章输出。Part 可引入章，章可引入节，每层独立选择顺序来源。见 [ADR 0026](../adr/0026-book-includes.md)、[任务清单](../milestones/m12/TASKS.md)与[本地验收](../milestones/m12/REPORT.md)。

## M13　配置与命令参考

- [x] 03a、12、13、20　核对各清单字段、公式编号和浏览器依赖。帮助与手册选项纳入自动验收，集合参数限制为博客。见 [ADR 0027](../adr/0027-verified-reference.md)、[任务清单](../milestones/m13/TASKS.md)与[验收记录](../milestones/m13/REPORT.md)。

## M14　示例重建与持续验证

- [x] 21、22　旧示例替换为 `minimal-book`、`minimal-blog`、`textbook`、`site` 四个 v2 示例。[示例目录](../../examples/README.md)中的命令由测试逐条运行，浏览器断言迁移到新示例。见 [ADR 0028](../adr/0028-example-catalogue.md)、[任务清单](../milestones/m14/TASKS.md)与[验收记录](../milestones/m14/REPORT.md)。

## M15　官网迁至 project

- [x] 23　官网改为 `kind = "project"`，登记《Texel 使用说明》与《数学笔记》两本书。示例书是 `examples/textbook` 的副本，说明书用跨作品引用指向示例，站内链接、锚点与资源纳入自动验收。见 [ADR 0030](../adr/0030-site-project.md)、[任务清单](../milestones/m15/TASKS.md)与[验收记录](../milestones/m15/REPORT.md)。

## M16　作品元数据与个人站点

- [x] 24a、24b　书籍增加首版与更新日期，首页与作品页统一展示带标注的元数据，首页分组名本地化。根配置新增站长信息与页脚。见 [ADR 0031](../adr/0031-work-metadata-profile.md)、[任务清单](../milestones/m16/TASKS.md)与[验收记录](../milestones/m16/REPORT.md)。

## M17　三语文档

- [x] 03b　补齐三语文档入口、使用手册与示例目录，官网三本指南共用一份示例教材。见 [ADR 0032](../adr/0032-localized-guides.md)、[任务清单](../milestones/m17/TASKS.md)与[验收记录](../milestones/m17/REPORT.md)。

## M18　分发评估

- [x] 08　暂缓 crates.io 发布，验证从源码安装 CLI。平台发行包补齐 worker 依赖锁文件、第三方清单和许可材料。见 [ADR 0033](../adr/0033-distribution.md)、[任务清单](../milestones/m18/TASKS.md)与[验收记录](../milestones/m18/REPORT.md)。

## M19　公开 Rust 接口文档

- [x] 19　补齐公开接口说明，加入 15 个可执行示例和严格的 Rustdoc 检查。见 [ADR 0034](../adr/0034-public-rustdoc.md)、[任务清单](../milestones/m19/TASKS.md)与[验收记录](../milestones/m19/REPORT.md)。

## M20　可操作的诊断

- [x] 16a　定位未知配置键，按表提示近似键名。标题冲突显示 Markdown 和清单两处行列与可选改法。见 [ADR 0035](../adr/0035-actionable-diagnostics.md)、[任务清单](../milestones/m20/TASKS.md)与[验收记录](../milestones/m20/REPORT.md)。

## M21　三语诊断

- [x] 16b　按系统语言显示中文、英文或日文诊断，保留原始参数、位置和错误码。见 [ADR 0036](../adr/0036-diagnostic-language.md)、[任务清单](../milestones/m21/TASKS.md)与[验收记录](../milestones/m21/REPORT.md)。

## M22　代码块复制

- [x] 11　正文代码块可复制纯文本，成功和失败均提供提示。见 [ADR 0037](../adr/0037-code-copy.md)、[任务清单](../milestones/m22/TASKS.md)与[验收记录](../milestones/m22/REPORT.md)。

## M23　图片灯箱

- [x] 05　改善窄屏控件、拖动和键盘操作。见 [ADR 0038](../adr/0038-lightbox.md)、[任务清单](../milestones/m23/TASKS.md)与[验收记录](../milestones/m23/REPORT.md)。

## M24　中文与数学写作排版

- [x] 02a　区分写作建议与语法要求，提供可编译的[章节对照](../spec/TYPOGRAPHY.md)。见 [ADR 0039](../adr/0039-typography.md)、[任务清单](../milestones/m24/TASKS.md)与[验收记录](../milestones/m24/REPORT.md)。

## M25　Markdown 自动排版

- [x] 02b　实现单文件预览、检查和显式写回。见 [ADR 0040](../adr/0040-markdown-format.md)、[任务清单](../milestones/m25/TASKS.md)与[验收记录](../milestones/m25/REPORT.md)。

M26 原定自定义样式规范暂缓，后续调整为先落地首选主题（10/27）再提炼规范（06）。

## M27　通用内容嵌入与视频

- [x] 01　添加本地视频、封面、图编号引用与预览服务器分段读取。见 [ADR 0041](../adr/0041-local-video.md)、[任务清单](../milestones/m27/TASKS.md)与[验收记录](../milestones/m27/REPORT.md)。

## M28　原生图谱渲染首个切片

- [x] 04a（首切片）　建立图谱对照样例，用第一方 Canvas 替换 Cytoscape，保留筛选、预览、跳转与键盘列表。见 [ADR 0042](../adr/0042-native-graph.md)、[任务清单](../milestones/m28/TASKS.md)与[验收记录](../milestones/m28/REPORT.md)。

## M29　CSL 稳定性调查与全量验收

- [x] 处理内置 CSL 语言归档解码错误（E0002），显式映射内置样式归档并单独验证全部三种内置样式与 63 个语言归档；完成 `unsafe` 审计、`cdb` 栈水位测量及 2,000+ 次 Windows/WSL 压测，达成 Windows 全量验收（80 Rust + 125 Python + 37 浏览器）与 WSL Linux Rust/CSL 验收（远端 Linux Python/Chromium CI 待推送触发）。见 [ADR 0043](../adr/0043-csl-locales.md)、[任务清单](../milestones/m29/TASKS.md)与[验收记录](../milestones/m29/REPORT.md)。

## M30　原生图谱持续物理模拟、参数调节与大规模优化

- [x] 04a（完成）　升级第一方 Canvas 图谱为确定性 Barnes-Hut 四叉树（$O(N \log N)$）与视口裁剪，新增按度数节点缩放、拖动节点实时拉动邻居并阻尼休眠的持续物理模拟、可折叠布局力参数与箭头控制面板及一键重置，完成 1,057 节点大规模全局图性能与 Windows 全量 / WSL Linux Rust 验收。见 [ADR 0044](../adr/0044-graph-physics-controls.md)、[任务清单](../milestones/m30/TASKS.md)与[验收记录](../milestones/m30/REPORT.md)。

## M31　Callout 语法与渲染

- [x] 28　同时支持 Obsidian / GitHub 风格引用块语法（`> [!type][+|-]`）与 `::: callout` 容器语法，统一降级至强类型 `BlockKind::Callout`，内置 11 种语义类型与三语默认标题，未知类型与非法属性报 `E0103`；零 JS 原生 `<aside>` / `<details>` 渲染、内联 SVG 图标与明暗主题适配。见 [ADR 0045](../adr/0045-callout.md)、[任务清单](../milestones/m31/TASKS.md)与[验收记录](../milestones/m31/REPORT.md)。

## M32a　唯一默认旗舰主题与三壳层布局

- [x] 10、27（M32a 视觉切片）　移除旧 Typora 内置主题与 `academic` 别名，收拢为唯一默认主题 `default`（学术墨蓝浅色 + NexT 纯深炭灰暗黑 + 无衬线/衬线字体切换）；落地个人首页（扁平通透）、博客文章（双栏卡片 + 目录/概览切换 + 滚动百分比回顶）、书籍阅读（mdBook 可折叠/拖宽章节树 + 上下章导航）三壳层混合布局。见 [ADR 0046](../adr/0046-flagship-default-theme.md)、[任务清单](../milestones/m32a/TASKS.md)与[验收记录](../milestones/m32a/REPORT.md)。

## M32b　个人网站形态补齐

- [x] 27　新增 `[about]` 独立关于页（完整 Markdown/数学/Callout/跨作品引用与反链管线）、博客文章 `updated` 更新日期、编译期确定性中英混排字数与预计阅读时间、文章/书籍/单章 `tags` 支持与全站 `tags/`（及独立书 `tags.html`）聚合页、纯粹首页与独立 `books/` / `blog/` / `blog/archives/` 分离、书籍章页去重目录，以及智能与可选 `[[nav]]` 自定义顶栏导航；同步丰富 `examples/site`、`examples/textbook`、配置规范与三语手册。见 [ADR 0047](../adr/0047-personal-site-pages.md)、[任务清单](../milestones/m32b/TASKS.md)与[验收记录](../milestones/m32b/REPORT.md)。

## M33　表格样式配置（三线表与普通表格）

- [x] 新增项目/作品级 `[table]` 配置（`style = "three-line" | "normal"`，默认 `three-line` 保持兼容，v2 支持 `book.toml` 与 `blog.toml` 作品级覆写）与单表覆写（`::: table {style="normal"|"three-line"}` 及 Notebook `#| tbl-style:`）；补充浅/深色自适应的普通表格边框与表头底色样式、增量渲染缓存失效、三语诊断与规范/手册/示例更新。见 [ADR 0048](../adr/0048-table-style.md)、[任务清单](../milestones/m33/TASKS.md)与[验收记录](../milestones/m33/REPORT.md)。

## M34　独立 `web/` 前端工程（pnpm + Vite 8 + React 19 + Tailwind 4）与全站极简单栏统一重构

- [x] 保留 Rust 编译器核心并新建独立前端工程 `web/`（`pnpm 10` + Vite 8 + React 19.3 + TypeScript 7 + Tailwind CSS 4.3 + `@tailwindcss/typography` + `@radix-ui/react-dialog` + `fuse.js` + `@floating-ui/dom` + `lucide-react` + `katex`），确定性编译为 IIFE/CSS 嵌入 Rust 单二进制；推倒重构全站 UI（Anthony Fu / Astro Paper / Fumadocs 极简风格）：全站所有页面统一 `76rem` 极简顶栏与三层 Zinc + Cobalt Token，彻底取消博客双栏并将首页/书架/博客/文章/归档/标签/关于全部统一为 `45rem` 居中纯净单栏，仅书籍正文保留可折叠章节目录树与宽屏右侧本页目录。见 [ADR 0049](../adr/0049-editorial-design-system.md)、[任务清单](../milestones/m34/TASKS.md)与[验收记录](../milestones/m34/REPORT.md)。

下一步可推进待办 **06（基于新默认主题提炼自定义样式规范）→ 09（重做/扩展更多主题）**，或按需选择 **26（参考 mdBook 架构与实践）**、**04b（丰富图谱节点内容）**、**29（参考 Juggl 重构图谱评估）**、**25（CLI 命令重构）**与 **07（确定项目 Logo）**。
