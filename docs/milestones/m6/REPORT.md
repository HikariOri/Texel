# M6 增量编译、`watch` 与 `serve` 阶段报告

日期：2026-12-11。结论：M6 垂直切片（AST 解析缓存与按页 resolved hash 差异渲染、取消令牌与进度事件、单发布者互斥、源/输出冲突强化防护，以及标准库 `texel watch` 与 `texel serve`）已在 Windows 与 WSL Linux 本机完成全套离线验收，T19、T20、M1–M5 回归与离线浏览器 E2E 全部通过，PRD R01–R12 全部满足；CI 工作流已添加（`.github/workflows/ci.yml`（原阶段工作流已合并）），远端 CI 尚未运行。零新增外部依赖，不包含桌面 GUI 应用。

## 变更概览

- **设计决策与规范同步**：新增 [ADR 0012](../../adr/0012-m6-incremental-watch-serve.md) 与 [M6 任务清单](TASKS.md)；同步更新 [COMPILER_SPEC.md](../../spec/COMPILER_SPEC.md) 与 [ROADMAP.md](../../design/ROADMAP.md)。
- **增量编译、取消、进度与冲突防护**（`crates/core`、`crates/render-html`、`crates/compiler`）：
  - 新增 `crates/compiler/src/incremental.rs` 实现 `.texel/cache/parse-<key>.json` AST 解析缓存与 `.texel/cache/render-state-v1.json` + 内容寻址页面渲染缓存；`HtmlBackend::render_incremental` 按页计算包含全局配置/TOC/IR/编号/引用/文献/反链/前后页的 `page_resolved_hash`，仅重渲脏页、未变页直接复用，损坏缓存自动丢弃重算，保证全量与增量 `manifest.json` 字节级一致（T19）。
  - `BuildRequest` 新增 `job_id`/`generation`/`cancel: Option<Arc<AtomicBool>>`/`progress` 进度回调与 `BuildStatus::Cancelled`（CLI exit 130）；增加按规范化项目根的进程内单发布者互斥锁；扩展 T20 路径重叠校验覆盖 `bibliography.style`（本地 `.csl`）与 `notebook.inputs`。
- **标准库 `watch` 与 `serve`**（`crates/compiler/src/{watch,serve}.rs`、`crates/cli/src/main.rs`）：
  - 零新增 Rust crate 实现跨平台防抖增量 `watch`（默认不执行 Notebook）与仅绑定回环地址、严格规范化路径边界并拒绝符号链接的 HTTP/1.1 静态预览服务 `PreviewServer`。

## 验证命令与实际结果

验证记录如下（原始 `.log` 文件已按 `.gitignore` 排除出仓库；基础端到端夹具现位于 `tests/fixtures/basic/`）：

| 检查项 | 平台 | 命令 | 结果 | 证据日志 |
|---|---|---|---|---|
| 失败基线（TDD 红灯） | Windows | `python -m pytest tests/m6 -q --tb=short`（实现前） | exit 1（4 failed，预期失败） | `m6-red.log` |
| 格式检查 | Windows | `cargo +stable fmt --all -- --check` | exit 0 | `windows-fmt.log` |
| Clippy 静态检查 | Windows / Linux | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0（双平台零告警） | `windows-clippy.log` / `linux-clippy.log` |
| Rust 工作区测试 | Windows / Linux | `cargo test --workspace --locked --offline` | exit 0（57 passed：含取消与进度事件单测） | `windows-rust.log` / `linux-rust.log` |
| M1–M6 CLI + Notebook 验收 | Windows / Linux | `python -m pytest tests/m1 tests/m2 tests/m3 tests/m4 tests/m5 tests/m6 -v` | exit 0（27 passed：M1–M5 23 + M6 T19/T20/`watch`/`serve` 4） | `windows-cli.log` / `linux-cli.log` |
| 离线浏览器 E2E（M0–M5） | Windows (Edge) | `pnpm test` | exit 0（12 passed，零外部请求） | `windows-browser.log` |

## 依赖与许可证

- M6 零新增任何 Rust/Python/npm 外部依赖：`watch`/`serve`/增量缓存均基于 Rust 标准库与既有锁定依赖实现。

## 已知限制

- `watch` 采用跨平台文件指纹轮询（mtime/内容哈希 + 防抖），在大规模万级文件仓库下可在后续按需引入原生文件事件监听。
- 远端 GitHub Actions CI 与 Linux 浏览器 E2E 尚未运行。

## 下一阶段（M7+）

v1 核心里程碑（M0–M6，PRD R01–R12）已全部在本机完成验收。后续 M7+ 按独立需求与 ADR 规划推进（不阻塞 v1）：LSP（补全/悬停/引用/重命名）、PDF 导出、WASM 沙箱第三方插件、Tantivy 大规模全文检索与多语言内核支持。
