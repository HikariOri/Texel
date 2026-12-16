# M34 验收报告：独立 `web/` 前端工程与全站极简单栏统一重构

- 完成日期：2026-12-16
- 关联 ADR：[ADR 0049](../../adr/0049-editorial-design-system.md)
- 任务清单：[TASKS.md](TASKS.md)

## 交付内容
1. **独立前端工程 `web/`（pnpm 10 + 最新前端生态）+ Rust 单二进制嵌入（方案 A）**
   - 新建 `web/`（`pnpm@10.34.10` 管理，锁定 `web/pnpm-lock.yaml`），采用最新生态栈：`react` / `react-dom` `19.3`、`vite` `8.4`、`tailwindcss` `4.3` + `@tailwindcss/typography`、`typescript` `7.0`、`@radix-ui/react-dialog` `1.3`、`fuse.js` `7.5`、`@floating-ui/dom` `1.8`、`lucide-react` `1.93`、`clsx` `2.1` 与 `katex` `0.19.1`（离线回退渲染）。
   - `web/scripts/build.mjs` 将产物编译为 100% 兼容 `file://` 与严格 CSP 的 IIFE 与 CSS（`theme.css`、`theme.js`、`texel.js`、`graph.js`）输出至 `crates/render-html/assets/built/`。
   - `crates/render-html/src/assets.rs` 从 4,400+ 行原始字符串精简为 ~45 行 `include_bytes!`，终端用户运行 `texel` 仍零 Node.js 依赖。
2. **React 19 交互岛组件（`web/src/components/`）**
   - `<SearchPalette />`：基于 `@radix-ui/react-dialog` + `fuse.js` 实现无障碍弹窗、焦点陷阱、`Cmd+K` / `/` 唤起、加权模糊搜索、方向键选择与公式富文本预览。
   - `<HoverPreview />`：基于 `@floating-ui/dom`（`computePosition` + `autoUpdate` + `flip` + `shift`）实现防溢出悬浮预览卡与实时公式渲染。
   - `<Lightbox />`：基于原生 `<dialog>` + `lucide-react` 图标的图片灯箱，支持缩放、拖拽平移、滚轮缩放、图集切换与完整键盘焦点陷阱。
   - `<BackToTop />`：驱动顶部 `2px` 阅读进度条与右下角滚动百分比回顶胶囊（点击前主动 blur 避免滚动中断）。
3. **推倒重做的全站极简单栏布局（Anthony Fu / Astro Paper / Fumadocs 风格）**
   - **唯一 `76rem` 极简顶栏**：站点首页、书架、书籍、博客列表、博客文章、归档、标签、关于与图谱全部共享同一顶栏宽度、极简下划线激活导航、搜索 `/` 胶囊与图标工具按钮，移动端自动收拢为 56px 单行顶栏 + 抽屉。
   - **彻底取消博客双栏**：移除全部 `.tx-post-sidebar` / NexT 盒子卡片，首页、书架、博客列表、博客文章、归档、标签与关于页全部统一为 `45rem` 居中纯净单栏；博客文章提供可折叠内联 `<details class="tx-article-toc">` 目录。
   - **仅书籍正文保留左侧可折叠/可调宽章节目录树**，与 `76rem` 顶栏左右精准对齐，宽屏多节章页右侧提供无边框吸顶「本页目录」与滚动高亮。
   - **知识图谱默认连通焦点与画布光晕描边**：无 `?focus=` 时自动选中度数最高的连通非结构节点，避免默认进入 0 边孤岛。

## 验收命令与结果
- **前端工程检查与编译（`pnpm@10.34.10` + `tsc 7.0.2` + `vite 8.4.4`）**：
  - `pnpm --dir web typecheck`（`tsc --noEmit`）：0 errors
  - `pnpm --dir web build`（`node web/scripts/build.mjs`）：确定性产出 `theme.css`（58.35 kB）/ `theme.js`（2.75 kB）/ `texel.js`（591.33 kB）/ `graph.js`（7.66 kB）
- **Rust 检查与测试（Windows）**：
  - `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked`、`cargo build --bin texel --locked`：全部通过
  - `cargo test --workspace --locked`（含 T02 HTML golden、Windows 符号链接安全测试与全部 16 个 doctest）：全部通过
- **Playwright 全量浏览器验收（51 / 51 通过）**：
  - `node node_modules/@playwright/test/cli.js test` 覆盖 `tests/m1`、`m2`、`m3`、`m4`、`m5`、`m28`、`m30`、`m31`、`m32a`、`m32b`、`m33`、`m34` 与 `tests/browser/publication.spec.js`，全部 51 项通过
- **三语同步、视觉截图自检与 Demo 重建**：
  - `scripts/sync_site_guides.py --check` 与 `scripts/sync_site_demo.py --check`：通过
  - 全部 5 个内置 Demo（`minimal-book`、`minimal-blog`、`textbook`、`site`、`site/` 官网）零警告重建并通过 14 页全视图截图自检。

## 限制与后续
- 后续开发前端样式与交互组件只需在 `web/` 中修改并执行 `pnpm --dir web build`，再提交 `crates/render-html/assets/built/` 即可保持纯 Rust 构建无 Node 依赖。
- 下一步可推进待办 **06（基于新三层 Token 的自定义样式覆盖规范）→ 09（多套内置主题）**；远端 Linux CI 待推送触发。
