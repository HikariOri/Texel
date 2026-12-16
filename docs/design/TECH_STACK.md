# 技术选型（Texel v2）

> 权威决策：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md)

## 1. 总体技术栈

Texel v2 采用 **Rust 纯编译引擎 + pnpm / Node.js / TypeScript / React 19 SSG 前端工程** 的双栈组合，各取所长：
- **Rust**：承担 CPU 密集且要求强类型/零 panic 的解析、语义校验、编号、引用图谱、CSL 文献与安全净化；
- **Node.js + `pnpm` 生态**：承担配置加载、SSG 渲染、现代 UI/交互组件、公式与代码高亮生态、Vite HMR 开发体验与 npm 多平台分发。

| 层级 / 模块 | 技术选型 | 说明与理由 |
| --- | --- | --- |
| **包管理与 Monorepo** | `pnpm`（v10+ Workspace） | 锁定依赖、磁盘高效、原生支持多平台 `optionalDependencies` 发布 |
| **Rust 编译引擎** | Rust stable（`core` / `parser` / `compiler` / `engine`） | 零 HTML、零 GUI；强类型 `Result` + UTF-8 字节 span；只输出确定性 JSON IR 与净化资产 |
| **Markdown 解析** | `pulldown-cmark` 0.13 + 自研保护区/自定义块扫描器 | 精准保留原始字节偏移，避免正则误伤代码块/数学/转义（ADR 0002） |
| **YAML Frontmatter** | `serde_yaml` / `yaml-rust2`（Rust 侧强类型解析） | 保留 Frontmatter 行号与偏移，支持精准标题冲突定位（`E0105`） |
| **参考文献（CSL）** | `hayagriva` 0.10 + 本地 `citationberg` 安全补丁（ADR 0005） | 编译期离线格式化 GB/T 7714 / APA / IEEE，向 IR 输出结构化 `StyledSpan[]` |
| **Notebook 执行** | 外部 Python Worker（`nbformat` / `nbclient` / `jupyter_client`） | 显式 `trust` + `--execute` 才启动；超时强杀 + MIME HTML/SVG 强制净化 |
| **Node CLI & 配置加载** | Node.js（ESM / TypeScript）+ `jiti`（或 Vite 配置加载器） | 原生执行 `texel.config.ts` / `.js`，类型安全且支持用户扩展 |
| **SSG & 交互前端** | React 19 + Vite 8 + TypeScript + Tailwind CSS v4 + `@tailwindcss/typography` | 构建期预渲染静态 HTML（SSG）+ 客户端按需交互岛水合 + `texel dev` HMR |
| **前端交互组件库** | `@radix-ui/react-dialog`、`fuse.js`、`@floating-ui/dom`、`lucide-react`、`clsx` | 无障碍命令面板搜索、加权模糊匹配、防溢出悬浮预览、统一线性图标 |
| **数学公式渲染** | `katex` 与 `mathjax`（均通过 `pnpm` 本地依赖引入） | 支持 `static`（构建期预编译 + 内容哈希缓存，零外网零 JS）与 `dynamic`（本地打包运行时，告别强制 CDN） |
| **代码语法高亮** | `shiki`（构建期静态高亮） | 基于 TextMate 语法，支持全语言与亮/暗双主题 CSS 变量，零客户端高亮脚本 |
| **知识图谱可视化** | 前端 React `<KnowledgeGraph />` + 第一方 Canvas 2D（Barnes-Hut 四叉树） | 消费 Rust `graph.json`，后续可无缝扩展/替换前端布局与渲染器 |
| **前端 i18n** | 前端轻量强类型字典（内置 `zh-CN` / `en` / `ja`，支持用户配置覆盖与新增语言） | 统一管理站点 UI、数学排版标签与 Rust 结构化诊断翻译 |
| **跨平台分发** | npm 主包 `texel` + `optionalDependencies` 平台子包 `@texel/engine-<os>-<arch>` | GitHub Actions 矩阵编译 5 平台 Rust 二进制并随主包同步发布 |
| **自动化验收** | `cargo test` + `vitest` / Node 集成测试 + `pytest`（真实 Python 内核）+ Playwright E2E | Windows / Linux / macOS CI 矩阵验证确定性、无障碍与安全边界 |

## 2. 历史 M0 实测基线（保留参考）

v1 M0 阶段已完成并通过实测的 Rust 侧核心依赖选型在 v2 中继续沿用：
- `pulldown-cmark` 0.13.6、`hayagriva` 0.10.1 + 本地 `citationberg` 0.7.0 补丁（`quick-xml` 0.42.0）
- `nbclient` 0.11.0 / `nbformat` 5.11.1 / `ipykernel` 7.4.0 / `jupyter_client` 8.10.0
- 验证证据见 `docs/milestones/m0/REPORT.md` 与 `docs/milestones/m29/REPORT.md`。
