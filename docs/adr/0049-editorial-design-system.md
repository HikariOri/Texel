# ADR 0049　独立 `web/` 前端工程（Vite + React + Tailwind）与全站极简单栏统一重构（M34）

2026-12-16 · 采纳（替代 ADR 0046 的博客双栏卡片布局）

## 背景

1. **前端代码耦合在 Rust 源码中**：此前全部 CSS（~2,800 行）与交互 JS（~1,500 行）以原始字符串形式硬编码在 `crates/render-html/src/assets.rs`，缺少组件化、类型检查、样式工程化与现代前端工具链，迭代成本高且易产生风格割裂。
2. **多壳层视觉与布局不统一**：博客列表、博客文章、归档与标签沿用 NexT 灰底白盒双栏卡片，首页/书架/关于使用单栏，书籍与图谱又使用不同宽度顶栏且丢失站点导航，跨页切换割裂感明显。

## 决策

1. **架构边界：保留 Rust 编译器核心 + 新建独立 `web/` 前端工程（pnpm + Vite 8 + React 19 + TypeScript + Tailwind CSS v4）**：
   - Rust 核心（`core`、`parser`、`compiler`、`cli`）继续全权负责解析、编号、引用、CSL 文献、图谱、增量缓存与语义化静态 HTML 输出，终端用户运行 `texel` 仍完全零 Node.js 依赖。
   - `web/` 使用 `pnpm` 管理并引入成熟、最新的前端生态包：`react` / `react-dom` 19、`vite` 8、`tailwindcss` 4 + `@tailwindcss/typography`、`@radix-ui/react-dialog`（无障碍命令面板弹窗与焦点陷阱）、`fuse.js`（加权模糊搜索）、`@floating-ui/dom`（视口防溢出悬浮预览定位）、`lucide-react`（线性图标）、`clsx` 与 `katex`（作为离线回退运行时，无 CDN 时仍可正常渲染 KaTeX 公式）。
   - `pnpm --dir web build` 将产物确定性地编译为独立 IIFE 与单文件 CSS，输出至 `crates/render-html/assets/built/`（`theme.css`、`theme.js`、`texel.js`、`graph.js`）并通过 `include_bytes!` 嵌入 Rust，全面兼容 `file://` 离线直开与严格 CSP。
2. **全站统一布局与视觉系统（参考 Anthony Fu / Astro Paper / Fumadocs）**：
   - **三层 Zinc + Cobalt Token**：浅色采用纯净白画布 `#ffffff`、冷炭字 `#18181b` / 正文 `#27272a`、发丝线 `#e4e4e7`、克制蓝 `#2563eb`；深色采用深邃中性炭 `#0c0c0e`、浮层 `#141418`、柔白字 `#f4f4f5`、柔蓝 `#60a5fa`。
   - **全站唯一 `76rem` 极简顶栏**：站点所有页面（首页、书架、书籍、博客列表、博客文章、归档、标签、关于、图谱）共享同一宽度与持久化导航（克制文字导航 + 激活态底线、搜索 `/` 胶囊 + 图标按钮），移动端收拢为 56px 单行顶栏加平滑抽屉。
   - **彻底取消博客双栏，全站非书籍页面统一 `45rem` 居中单栏**：首页、书架、博客列表、博客文章、归档、标签与关于页全部共用同一单栏排版尺度与发丝线节奏；博客文章仅在正文前提供可折叠内联 `<details class="tx-article-toc">` 目录，彻底移除 `.tx-post-sidebar` 与双栏卡片盒。
   - **仅书籍正文保留可折叠、可调宽左侧章节树**：书籍阅读壳层对齐 `76rem` 顶栏，正文列宽同样为 `45rem`，宽屏（`≥ 1280px`）多节章页右侧提供极简吸顶「本页目录」与滚动高亮。
   - **知识图谱默认连通焦点与画布可读性**：无 `?focus=` 时默认选择度数最高的连通非结构节点；Canvas 节点/边标签带背景光晕描边防穿插。
