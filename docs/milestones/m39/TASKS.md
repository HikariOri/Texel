# M39 任务清单：彻底退场 v1 与全仓迁移至 Texel v2

- 关联 ADR：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- 关联规范：[COMPILER_SPEC](../../spec/COMPILER_SPEC.md) · [CONFIG_SPEC](../../spec/CONFIG_SPEC.md)
- 对应待办：`V2-06`

## 任务项
- [x] 删除 `crates/render-html`、`crates/cli` 与 `crates/compiler` 中全部 v1 遗留模块（`chapters.rs`、`diagnostics.rs`、`incremental.rs`、`math_static.rs`、`publication.rs`、`publish.rs`、`serve.rs`、`watch.rs`），从 `Cargo.toml` 移除 `toml` 依赖。
- [x] 从 `texel-core` 移除 `Block::Include` 与 `parse_config`/`parse_book` TOML 解析；`texel-parser` 直接对 `\include` 输出 `E0106` 迁移错误；`format_markdown` 改为 JSON 环境配置；`web/scripts/build.mjs` 直接输出至 `packages/texel/assets/`。
- [x] 全量迁移 4 套 `examples/`（`minimal-book`、`minimal-blog`、`site`、`textbook`）与 `site/` 官网（4 本书、三语指南 + 数学笔记）至 Texel v2 目录结构与 `texel.config.ts`，彻底删除全部 `texel.toml`、`book.toml`、`blog.toml` 与 `\include`。
- [x] 退场旧 v1 测试套件，新增 `tests/m39/test_v2_examples_and_site.py`（零 HTML/TOML 断言、全量示例与官网构建、Notebook 信任与 XSS 净化、`texel format`）与 `tests/m39/browser.spec.js`（全离线 Playwright 验收迁移后的 `examples/site`、`examples/textbook` 与 `site/` 官网）；更新 `scripts/sync_site_demo.py`、`playwright.config.js`。
- [x] 更新 `README*.md`、`examples/README*.md`、核心手册页及 `docs/milestones/m39/REPORT.md`、`docs/design/ROADMAP.md`、`CHANGELOG.md`。
- [x] 完成 Rust / Node / Python / Playwright 全量验收。
