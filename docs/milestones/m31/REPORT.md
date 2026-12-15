# M31 Callout 语法与渲染验收记录

2026-12-15。待办 28 已完成双语法解析、强类型 IR 与编译器全管线集成、原生 `<aside>`/`<details>` 无障碍渲染及明暗主题样式。见 [ADR 0045](../../adr/0045-callout.md) 与 [任务清单](TASKS.md)。

## 变更摘要

- **核心强类型模型（[model.rs](../../../crates/core/src/model.rs)）**：新增 `CalloutKind`（11 种规范类型与别名、本地化中/日/英默认标题）、`CalloutFold`（`None`/`Open`/`Closed`）、`Block::Callout`、`BlockKind::Callout`，并将 `callout` 加入保留容器清单 `CONTAINERS`。
- **双语法解析与严格诊断（[markdown.rs](../../../crates/parser/src/markdown.rs)、[attributes.rs](../../../crates/parser/src/attributes.rs)）**：
  - 引用块语法 `> [!type][+|-] [可选行内标题]` 基于 `pulldown-cmark` 事件树与原始字节 span 结构化提升为 `Block::Callout`，支持标题行内公式、交叉引用与嵌套 Callout；奇数反斜杠转义 `> \[!note]` 保持为普通引用块。
  - 容器语法 `::: callout {type="..." title="..." fold="none"|"open"|"closed" #id ...}` 支持嵌套 Texel 自定义块与显式关系属性。
  - 未知类型、缺少 `type` 或非法 `fold` 均返回阻断性三语错误 `E0103` 并提示全部合法类型。
- **编译器全管线接入（`crates/compiler/src/`）**：在 `lower`、`number`、`resolve`、`bib`、`graph`、`math_static`、`notebook` 与 `format` 全链路支持 `BlockKind::Callout`（含静态数学预编译、交叉引用与反链预览、`texel format` 保护引用块 Callout 并排版容器 Callout 正文）。
- **零 JS 原生 HTML 与明暗主题（[lib.rs](../../../crates/render-html/src/lib.rs)、[assets.rs](../../../crates/render-html/src/assets.rs)）**：不可折叠输出 `<aside class="tx-callout tx-callout-<kind>">`，可折叠输出原生 `<details>`/`<summary>`，附内联静态 SVG 图标与 `--tx-callout-*` 浅/深色主题变量，零外部请求、不放宽 CSP。
- **红灯先验与文档同步**：先运行 [tests/m31/browser.spec.js](../../../tests/m31/browser.spec.js) 保留红灯日志（`target/m31-red-browser.log`）；同步更新 [LANGUAGE_SPEC.md](../../spec/LANGUAGE_SPEC.md)、[IR_SPEC.md](../../spec/IR_SPEC.md)、三语写作手册与官网指南。

## 本机 Windows 验证

| 命令 | 实际结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked` | 通过 |
| `cargo test --workspace --locked` | 82 项通过（含新增 Callout 解析与 `format` 单测） |
| `cargo build --bin texel --locked` | 通过 |
| `target\debug\texel.exe check --project site` / `build --project site --output dist/m31-check` | 131 节、600 块、零警告 |
| `python scripts/sync_site_guides.py --check` | 通过 |
| `python -m pytest tests -q --tb=short` | 125 项全部通过（含 `tests/m15` 官网全量构建与链接验收） |
| `node node_modules/@playwright/test/cli.js test tests/m31/browser.spec.js --reporter=line` | M31 专项 2 项全部通过（含静态 MathJax SVG 与 4 类 E0103 错误） |
| `node node_modules/@playwright/test/cli.js test --reporter=line` | 40 项通过、2 项因本机外部句柄占用 `site/dist/html` 报 `E0003`（见下节） |

## 本机 WSL Arch Linux 验证

| 命令 | 实际结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked` | 通过 |
| `cargo test --workspace --locked` | 82 项全部通过 |
| `cargo build --bin texel --locked` | 通过 |
| `texel check --project site` | 131 节、600 块、零警告 |

## 范围与平台限制

- 运行全量 Playwright 期间，本机外部窗口占用 `site/dist/html` 目录导致直接写该目录的 2 项 `publication.spec.js` 用例触发 `E0003` 目录切换保护；独立输出目录构建 `site` 及 `pytest tests/m15` 临时副本全量构建均通过，关闭对 `site/dist/html` 的占用后可直接复跑。
- WSL Arch Linux 未安装 Linux 版 `pip`/`pytest`、Node 与 Chromium，Linux Python 与 Chromium 验证仍待远端 GitHub Actions CI（[ci.yml](../../../.github/workflows/ci.yml)）在推送后运行。
