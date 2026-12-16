# M34　独立 `web/` 前端工程（Vite + React + Tailwind）与全站极简单栏统一重构

[ADR 0049](../../adr/0049-editorial-design-system.md)

- [x] 新建独立前端工程 `web/`（`pnpm 10` + Vite 8 + React 19.3 + TypeScript 7 + Tailwind CSS 4.3 + `@tailwindcss/typography`），配置确定性多入口 IIFE + CSS 构建脚本输出至 `crates/render-html/assets/built/`。
- [x] 建立三层 Zinc + Cobalt Design Token 与全站统一极简排版（`76rem` 统一顶栏、`45rem` 统一单栏正文与列表、仅书籍保留可折叠章节目录树及宽屏右侧本页目录）。
- [x] 充分发挥 Node.js 生态：接入 `@radix-ui/react-dialog` + `fuse.js`（`<SearchPalette />` 模糊命令面板搜索）、`@floating-ui/dom`（`<HoverPreview />` 智能防溢出悬浮定位）、`lucide-react`（`<Lightbox />` 与 `<BackToTop />`）、`clsx` 与 `katex`（离线回退渲染），并用 TypeScript 重写 `theme-init.ts`、`dom.ts`、`math.ts` 与 `graph.ts`（含连通默认中心焦点）。
- [x] 将 `crates/render-html/src/assets.rs` 精简为 `include_bytes!` 嵌入构建产物；重构 `lib.rs` 与 `publication.rs` 移除博客双栏侧栏，改为统一单栏 + 可折叠内联目录，并为站点全页（含书籍与图谱）统一顶栏与全局导航。
- [x] 更新 T02 HTML golden、M3/M32a/M34 浏览器验收测试、ADR 0049、三语手册与官网指南，完成全量 Rust / Playwright / 14 页视觉截图验收并重建全部 5 个内置 Demo，填写 [REPORT](REPORT.md)。
