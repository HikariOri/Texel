# M39 验收报告：彻底退场 v1 与全仓迁移至 Texel v2

- **日期**：2026-12-17
- **关联 ADR**：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- **关联任务清单**：[TASKS.md](TASKS.md)
- **退出门禁**：仓库内 Rust 代码零 HTML/CSS/JS/TOML/`\include`；全量 Rust、Node、Python 与 Playwright 测试及全部 4 个示例与 `site/` 官网构建全绿。

---

## 1. 核心变更摘要

1. **彻底移除 v1 Rust 渲染层、旧 CLI、TOML 与 `\include`**
   - 删除整个 `crates/render-html/` 与 `crates/cli/` crate；`Cargo.toml` 成员收敛为 `["crates/core", "crates/parser", "crates/compiler", "crates/engine"]` 并完全移除 `toml` 依赖。
   - 删除 `crates/compiler/src/` 中 8 个 v1 专属模块（`chapters.rs`、`diagnostics.rs`、`incremental.rs`、`math_static.rs`、`publication.rs`、`publish.rs`、`serve.rs`、`watch.rs`）与 `crates/compiler/tests/golden/` HTML 金样；`crates/compiler/src/lib.rs` 收敛为纯数据 v2 编译器门面。
   - 从 `crates/core` 移除 `Block::Include` 与 `parse_config` / `parse_book` TOML 解析函数；`crates/parser` 遇到 `\include` 直接发出 `E0106`（`include_removed_in_v2`）诊断；`format_markdown` 改为读取可选 JSON 环境配置；`trust_notebook` 不再依赖 `texel.toml`。
   - 更新 `web/scripts/build.mjs` 直接将 Vite 8 + React 19 + Tailwind CSS v4 客户端交互岛构建至 `packages/texel/assets/`。

2. **全量迁移 4 套 `examples/` 与 `site/` 官网至 Texel v2**
   - `examples/minimal-book`、`examples/minimal-blog`、`examples/site`、`examples/textbook` 全部迁移为 `texel.config.ts` + Markdown/YAML Frontmatter 目录结构（零 `texel.toml` / `book.toml` / `blog.toml` / `\include`），`examples/textbook` 保留完整多 Part、Notebook `.ipynb`、BibTeX CSL 文献、SVG 图组、自定义 `technique` 环境与 Markdown 语法全览。
   - `site/` 官网全量迁移至 `site/texel.config.ts` + `site/books/{guide,guide-en,guide-ja,notes}/`，构建产出 53 页静态站点 + 6 个资产，0 错误 0 警告；同步更新 `scripts/sync_site_demo.py` 并移除依赖 `book.toml` 的 `scripts/sync_site_guides.py`。

3. **测试套件与文档全面切换至 v2**
   - 退场依赖旧 Rust `texel.exe` 与 `texel.toml` 的 `tests/m1`–`tests/m34` 及 `tests/browser/publication.spec.js`。
   - 新增 `tests/m39/test_v2_examples_and_site.py`（兼容 `pytest` 与标准库 `unittest`，校验 Rust 零 HTML/CLI/TOML、全量 4 示例 + `site/` 构建、Notebook 未授权阻断 `E0501` / XSS `<script>` 净化 / `texel trust` 与 `texel format`）及 `tests/m39/browser.spec.js`（离线 Playwright 验收 `examples/site`、`examples/textbook` 与 `site/` 官网）。
   - 更新 `playwright.config.js`、`README.md` / `README.zh-CN.md` / `README.ja.md`、`examples/README*.md` 以及核心手册页（`01-quickstart`、`02-project`、`06-cli`）。

---

## 2. 验收测试命令与真实结果

| 验收项 | 执行命令 | 真实结果 |
| --- | --- | --- |
| Rust 格式与静态检查 | `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings` | **PASS**（0 差异，0 警告） |
| Rust 公开文档检查 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **PASS**（4 个纯 v2 crate 0 警告） |
| Rust 全量单元/集成/文档测试 | `cargo test --workspace --locked` | **PASS**（34 项单元/集成 + 12 项 doctest = 46/46 全部通过） |
| Release 引擎编译 | `cargo build --release -p texel-engine --locked` | **PASS**（产出 `target/release/texel-engine.exe`） |
| `web/` 交互岛构建 | `node web\scripts\build.mjs` | **PASS**（直出至 `packages/texel/assets/`） |
| `packages/texel` & `create-texel` 类型检查与集成测试 | `tsc --noEmit` + `node --test packages\texel\dist-test\*.test.js` | **PASS**（10/10 全部通过） |
| Python v2 迁移与安全验收套件 | `python -m unittest discover -s tests/m39 -v` | **PASS**（5/5 通过：零 HTML/TOML 审计、4 示例 + 53 页官网构建、Notebook `E0501`/净化/`trust`、`format`） |
| 全量 Playwright 离线浏览器 E2E（M37 + M38 + M39） | `node node_modules\@playwright\test\cli.js test --reporter=list` | **PASS**（6/6 全部通过，耗时 10.3s，0 外部请求、0 控制台/页面报错） |

---

## 3. 已知限制与后续里程碑

- **当前限制**：
  - `docs/manual/` 的部分次级章节（`03-writing`、`05-graph-search`、`07-output-themes`、`08-diagnostics`、`09-publication`）及旧 `scripts/package.py` 将在 M40 随 npm 发布流程同步收尾整理。
  - 尚未创建 5 个平台原生二进制 npm 子包（`@texel/engine-*`）与 GitHub Actions 跨平台 npm 发布流水线。
- **下一里程碑（M40）**：创建 5 平台二进制 npm 子包（`@texel/engine-win32-x64`、`darwin-arm64`、`darwin-x64`、`linux-x64-gnu`、`linux-arm64-gnu`）、在 `packages/texel` 配置 `optionalDependencies`、更新 CI/发布流水线，并在干净环境中以本地 npm tarball 端到端验收 `create-texel` + `texel`。
