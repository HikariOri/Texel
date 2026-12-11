# M4 Notebook 源适配、受控 Python Worker、缓存与信任阶段报告

日期：2026-12-11。结论：M4 垂直切片（nbformat v4 `.ipynb` 源适配、`#|` 与 `cell.metadata.texel` 指令、显式信任账本、外部 JSON-line Python Worker 与真实 `ipykernel` 执行、跨平台进程树终止、内容寻址执行缓存、MIME 优先级与 HTML/SVG 净化、以及 `tests/fixtures/basic/` 整书端到端编译）已在 Windows 与 WSL Linux 本机完成全套验收，T13–T17、M1–M3 回归以及离线浏览器 E2E 全部通过；CI 工作流已添加（`.github/workflows/ci.yml`（原阶段工作流已合并）），远端 CI 尚未运行。未新增任何外部锁外依赖，未提前混入 M5–M6 功能。

## 变更概览

- **设计决策与规范同步**：新增 [ADR 0010](../../adr/0010-m4-notebook-worker-trust-cache.md) 与 [M4 任务清单](TASKS.md)；同步更新 [CONFIG_SPEC.md](../../spec/CONFIG_SPEC.md)、[COMPILER_SPEC.md](../../spec/COMPILER_SPEC.md) 与 [IR_SPEC.md](../../spec/IR_SPEC.md) 的阶段契约。
- **核心配置与 IR 契约**（`crates/core`）：
  - `config.rs` 放开 `[notebook]` 配置（`python`/`kernel_name`/`timeout_sec`/`total_timeout_sec`/`echo`/`output`/`eval`/`warning`/`cache`/`inputs`）并在 `parse_book` 允许 `.ipynb` 节文件；保留 `[graph]`、`[environments]` 为 `E0001`。
  - `model.rs` 新增 `OutputKind::{Stream, Stderr, Text, Raw}` 与 `BlockKind::Output { stream, text }`。
- **外部 Python Worker**（`workers/python/texel_worker/`）：
  - 以版本化单行 JSON stdin/stdout 协议运行（启动即重定向 `sys.stdout = sys.stderr`，防止内核或用户代码污染协议通道）。
  - 实现 `op = "fingerprint"`（采集 Python 版本、可执行文件哈希、kernelspec 哈希与已安装包列表哈希，不执行任何用户代码）与 `op = "execute"`（在内存副本中按 `eval=false` 跳过对应 cell，不写回用户 `.ipynb`；使用真实 `nbclient` + `ipykernel` 单内核共享状态执行，强制 32 MiB/输出与 128 MiB/Notebook 限额 `E0505`，超时或 cell 异常返回 `E0502`）。
- **Rust 进程树控制、信任账本与执行缓存**（`crates/compiler`）：
  - `notebook_proc.rs` 实现跨平台进程树生命周期管理：Windows 在写入 stdin 前将 worker 绑定至 `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` Win32 Job Object；Linux/Unix 使用 `setsid()` 并在超时后沿 `/proc` 递归终止后代进程并向进程组发送 `SIGKILL`（明确文档化生命周期控制不等于沙箱）。
  - `notebook_trust.rs` 实现 `.texel/trust.json` 信任记录（绑定 `sha256(canonical_project_root)` + 相对路径 + 规范化可执行代码哈希，拒绝符号链接）与 `.texel/cache/nb-<key>.json` 内容寻址缓存（损坏缓存自动回退重算）。
  - `notebook.rs` 实现 nbformat v4 解析、cell id 重复检查（`E0202`）、`#|` 指令（覆盖 `cell.metadata.texel` 与 `[notebook]` 默认）、Markdown attachments（`texel-asset:<id>`）、MIME 优先级（`text/markdown` → `image/svg+xml` → `image/png` → `image/jpeg` → `text/latex` → `text/html` → `text/plain`）、`quick-xml` HTML 安全表提取与 `<script>` 剥离、`sanitize_svg` SVG 净化，以及 `project.output` 与 `.texel` 重叠拦截（`E0002`）。
- **CLI 与离线 HTML 渲染**（`crates/cli`、`crates/render-html`）：
  - CLI 新增 `texel trust <notebook_rel_path> [--project PATH] [--json]`，并为 `check`/`build` 启用 `--execute` 与 `--no-cache`。
  - `render-html` 将 `BlockKind::Output` 转义渲染为 `<pre class="tx-output tx-output-{kind}"><code>...</code></pre>`（绝不注入未净化原始 HTML）。

## 验证命令与实际结果

所有测试均在离线锁依赖状态下使用真实 `ipykernel` 与本地编译二进制运行，脱敏日志保存在 本地验收记录（原始 `.log` 文件已按 `.gitignore` 排除出仓库）：

| 检查项 | 平台 | 命令 | 结果 | 证据日志 |
|---|---|---|---|---|
| 失败基线（TDD 红灯） | Windows | `python -m pytest tests/m4 -q --tb=short`（实现前） | exit 1（5 failed，预期失败） | `m4-red.log` |
| 格式检查 | Windows | `cargo +stable fmt --all -- --check` | exit 0 | `windows-fmt.log` |
| Clippy 静态检查 | Windows / Linux | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0（双平台零告警） | `windows-clippy.log` / `linux-clippy.log` |
| Rust 单元/集成/黄金测试 | Windows / Linux | `cargo test --workspace --locked --offline` | exit 0（54 passed：core 4、parser 10、compiler 12 含 HTML/SVG 净化与黄金测试、render-html 2、M0 spikes 26） | `windows-rust.log` / `linux-rust.log` |
| 真实二进制 + `ipykernel` 验收 | Windows / Linux | `python -m pytest tests/m1 tests/m2 tests/m3 tests/m4 -v` | exit 0（19 passed：M1 3 + M2 6 + M3 5 + M4 T13–T17 与 `tests/fixtures/basic/` 静态/执行端到端 5 项，双平台均验证超时后无残留子进程） | `windows-cli.log` / `linux-cli.log` |
| 真实离线浏览器验收 | Windows (Edge) | `pnpm test` | exit 0（10 passed：M0 3 + M1 2 + M2 1 + M3 2 + M4 `tests/fixtures/basic/` 跨文件前向引用/隐藏代码/输出渲染/文献跳转与 Notebook SVG/HTML XSS 防护 2 项，零外部请求） | `windows-browser.log` |

## 依赖与许可证

- M4 未新增任何外部依赖包：`crates/compiler/Cargo.toml` 仅在 `[target.'cfg(unix)'.dependencies]` 启用 `Cargo.lock` 中已锁定的 `libc = "=0.2.191"`（`MIT OR Apache-2.0`）；Python 侧继续复用 `workers/python/requirements.lock` 中已哈希锁定的 `nbclient`/`nbformat`/`ipykernel`/`psutil`；前端零新增依赖。

## 已知限制

- 外部 Python Worker 的进程树终止（Windows Job Object / Unix `/proc` + 进程组 `SIGKILL`）与路径校验属于**进程生命周期与目录边界控制，不是安全沙箱**；执行未信任 Notebook 仍存在完整本机进程权限风险，必须依赖用户显式 `texel trust`。
- Notebook 静态模式（未传 `--execute`）不会启动 Python，只读取 `.ipynb` 已存输出；若源 `.ipynb` 本身未保存输出，则仅渲染 Markdown 与 `echo=true` 的代码块。
- 交互式图谱、反链、悬停预览、对象搜索与 `[graph]`/`[environments]` 留待 M5；增量编译与 `watch`/`serve` 留待 M6。
- 远端 GitHub Actions CI 与 Linux 浏览器 E2E 尚未运行。

## 下一阶段（M5）

M5 交付知识依赖图谱、反链、悬停预览、本地对象搜索与声明式环境注册（T18、T21，满足 PRD R01–R12）：
1. 放开 `[graph]` 与 `[environments]` 配置节，支持声明式自定义环境注册与图谱显式边（`uses`/`implies`/`generalizes`/`of`/`depends` 等）。
2. 在编译器中生成 `graph.json`、反向引用索引与按对象 ID 检索的本地离线搜索索引（无外部后端）。
3. 在 `render-html` 中集成离线交互式局部依赖图谱视图（复用 M0 已验证的 Cytoscape 离线包）、页面内反链列表、引用悬停预览卡片与对象快捷键搜索。
4. 补齐 T18、T21 集成测试与离线浏览器图谱点击/搜索/悬停交互验收，以及 Windows/Linux CI。
