# M43 交付报告：多标签页内容块（Multi-Tab / `tabs`）

- **状态**：Completed
- **关联 ADR**：[ADR 0053](../../adr/0053-v2-multi-tab-blocks.md) · [ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- **关联规范**：[LANGUAGE_SPEC](../../spec/LANGUAGE_SPEC.md) · [IR_SPEC](../../spec/IR_SPEC.md)

---

## 1. 交付摘要

1. **Rust 解析器、编译器与纯数据 IR v3（零 HTML/CSS/JS）**
   - `crates/core/src/model.rs` / `crates/core/src/ir_v3.rs`：新增 `CONTAINERS` 成员 `"tabs"` / `"tab"`、`TabItem` / `BlockKind::Tabs` 与 `TabItemV3` / `BlockIrV3::Tabs`。
   - `crates/parser/src/attributes.rs`：允许 `tabs` 接受 `#id`、`sync`、`default`（1-based 整数或字符串 `key`/`title`）及关系边属性；允许 `tab` 接受 `title` 与 `key`。
   - `crates/compiler/src/lower.rs`：实现 `lower_tabs`，严格校验非空 `tabs`、直接子块必须全为 `tab`、禁止孤立 `tab`、`tab` 必填非空 `title`、`sync` 非空、以及 `default` 越界或未知键（统一报 `E0103`）。
   - `crates/compiler/src/{number,resolve,bib,graph,engine_v2}.rs`：完整遍历 `BlockKind::Tabs` 内部块，确保非默认标签页内的公式、定理、图表编号、交叉引用、文献引用、悬浮预览、知识图谱与全文搜索索引均与普通块完全一致且字节级确定性。

2. **Node SSG 渲染、离线预编译与三语适配**
   - `packages/texel/src/types.ts`、`src/ssg/math.ts`、`src/ssg/highlight.ts`、`src/i18n.ts`、`src/ssg/blocks.tsx`：
     - 遍历 `BlockIrV3::Tabs` 预编译全部标签页（含非默认标签页）的 KaTeX/MathJax 公式与 Shiki 双主题代码高亮。
     - 输出完整 WAI-ARIA `role="tablist"` / `role="tab"` / `role="tabpanel"` 语义结构与三语无障碍标签（`内容标签页` / `Content tabs` / `タブ切替`）。

3. **客户端交互岛与打印展开样式**
   - `packages/texel/client/src/lib/dom.ts`、`src/entries/texel.tsx`、`src/styles/components.css`：
     - `initTabs()` 支持点击切换、`ArrowLeft`/`ArrowRight`/`Home`/`End` 键盘导航、同组 `sync` 跨标签组联动及 `localStorage["texel-tabs:<group>"]` 持久化（切换时保持当前标签组视口稳定）。
     - `revealAnchorTab()` 集成进 `highlightAnchorTarget()`：点击 `@ref` 或访问 `#id` 指向隐藏标签页内锚点时自动展开所属（含嵌套）标签页再滚动高亮。
     - 使用 `.tx-tab-panel:not(.is-active)` 避开 Tailwind v4 `@layer base` `[hidden] { display: none !important }` 级联层反转问题，使 `@media print` 稳定展开全部标签页并展示各自 `.tx-tab-print-title`。

4. **规范与三语手册**
   - 新增 [ADR 0053](../../adr/0053-v2-multi-tab-blocks.md)，同步更新 [LANGUAGE_SPEC](../../spec/LANGUAGE_SPEC.md)、[IR_SPEC](../../spec/IR_SPEC.md) 及中/英/日三语写作指南（含真实可交互 `tabs` 示例）。

---

## 2. 验证结果

- **Rust 静态检查与文档**：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` 全部零告警通过。
- **Rust 单元测试与集成测试**：`cargo test --workspace --locked` 全部通过（含 `m43_tabs_tests` 覆盖嵌套公式/代码/引用/文献/搜索索引、9 种 `E0103` 错误场景与 IR 字节级确定性）。
- **TypeScript / Vite 构建与 Node / Python 回归**：`tsc`（CLI + client + test）、Vite 8 客户端打包、`node --test`、Python 回归测试与 `sync_site_demo.py --check` 全部通过。
- **Playwright 真实浏览器 E2E**：`tests/m43/browser.spec.js` 及全量 `M37–M43` 浏览器测试通过（零外部请求、零控制台/页面错误）。

---

## 3. 限制与下一步

- **当前边界**：`sync` 状态通过浏览器 `localStorage` 持久化；在完全禁用 JavaScript 的屏幕阅读下展示默认标签页，打印模式下展开全部标签页。
- 页面内文章与书籍选择导出已转入[低优先级待办](../../design/BACKLOG.md)，下一里程碑为 [M44 博客元数据、个人资料与内容导航](../m44/PLAN.md)。
