# M29 CSL 稳定性调查与验收记录

2026-12-15。针对 M28 验收记录中遗留的 CSL 归档解码错误与 Windows `0xC0000005` 进程异常，完成代码加固、静态与运行时排查，以及本机 Windows 全量验收与 WSL Linux Rust/CSL 验收。见 [ADR 0043](../../adr/0043-csl-locales.md) 与 [任务清单](TASKS.md)。

## 变更摘要

- **语言归档错误处理（前序提交 `e1c2a4d`）**：在 [bib.rs](../../../crates/compiler/src/bib.rs) 中直接用 `ciborium::from_reader` 按序解码 `hayagriva::archive::LOCALES`，任一项解码失败均返回 `E0002` 并阻止发布，附截断数据单元测试。
- **内置样式归档显式解析与独立测试**：在 [bib.rs](../../../crates/compiler/src/bib.rs) 中抽出 `bundled_csl_style`，将 `ieee` 由 `ArchivedStyle::by_name("ieee").unwrap_or(Gb77142015Numeric)` 改为显式 `ArchivedStyle::InstituteOfElectricalAndElectronicsEngineers`，消除运行时字符串扫描与静默回退；新增不依赖 `LOCALES` 的独立内置样式归档解码单元测试（覆盖 `None`、`gb-t-7714-2015-numeric`、`apa`、`ieee`）和全部 63 个内置 `LOCALES` 完整解码测试。
- **多进程样式归档回归测试**：扩展 [test_csl_repeat.py](../../../tests/m29/test_csl_repeat.py)，新增 `test_bundled_style_archive_paths`，在独立子进程中对三种内置样式执行 `check` 与 `build --no-cache`，断言参考文献页生成且 `apa`/`ieee` 与国标数字格式输出互不相同。

## `0xC0000005` 根因排查结果

1. **静态 `unsafe` 审计**：`ciborium 0.2.2`、`ciborium-ll 0.2.2` 与 `hayagriva 0.10.1` 的 `src/` 目录中均无任何 `unsafe` 代码；`vendor/citationberg` 声明 `#![deny(unsafe_code)]`。`texel check` 非 Notebook 路径中唯一执行的 `unsafe` 仅为 [locale.rs](../../../crates/core/src/locale.rs) 中无参数按值返回的 Win32 `GetUserDefaultUILanguage()`。
2. **主线程栈水位实测**：读取 `target/debug/texel.exe` PE 头确认 `stack_reserve = 1024 KB`；通过 `cdb.exe -g -c "!teb; q" target\debug\texel.exe check --project examples/textbook` 实测程序退出前 `StackBase - StackLimit = 0x51000`（**324 KB**），远低于 1 MiB 上限，排除栈溢出。
3. **系统事件日志检查**：查询 Windows `Application` 日志中 `ProviderName='Application Error'`（Event ID 1000），2026-12-14 及之后无 `texel.exe` 崩溃记录。
4. **大规模复现压测（累计 2,000+ 次独立进程）**：
   - Windows Debug `check --project examples/textbook`：120 次（PowerShell 串行）+ 300 次（Python 串行）+ 120 次（`TEXEL_CSL_RUNS=120 pytest tests/m29`）+ 900 次（6 线程并发）= **1,440 次，0 失败**。
   - Windows Debug 多样式 `check` + `build --no-cache`（4 种配置轮测）：**120 次，0 失败**。
   - Windows Release `check`（textbook 300 次、site 50 次）+ `build --no-cache`（textbook 50 次）= **400 次，0 失败**。
   - WSL Arch Linux Debug `check --project examples/textbook`：**120 次，0 失败**；三种内置样式 `check` + `build --no-cache`：**6 次，0 失败**。

**结论**：在当前正常本机 Windows 与 WSL Linux 环境下未能复现 2026-12-14 记录的 `0xC0000005` 或随机 CBOR 解码 panic，因此未捕获到新的访问异常调用栈。已排除 CSL 依赖链 `unsafe`、主线程栈溢出与确定性归档损坏。如后续在特定沙箱或 CI 环境中再次出现 `0xC0000005`，应直接在复现环境用 `cdb.exe -g -c "!analyze -v; r; kp; q"` 捕获调用栈。

## 本机 Windows 验证

环境：Windows 10.0.26300、`rustc 1.100.1`、`cargo 1.100.1`、Python 3.15.2（`pytest 9.2.0`，含真实 Jupyter kernel）、Playwright Edge。

| 命令 | 实际结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked` | 通过 |
| `cargo test --workspace --locked` | 80 项通过（含单元、集成、golden 与 16 个文档示例） |
| `cargo build --bin texel --locked` | 通过 |
| `target\debug\texel.exe check --project site` / `build --project site` | 128 节、590 块、零警告 |
| `python scripts/sync_site_guides.py --check` | 通过 |
| `python -m pytest tests/m4 -v --tb=short` | 6 项真实 Notebook 验收全部通过 |
| `python -m pytest tests/m29 -v --tb=short` | 2 项通过（含重复运行与三样式归档路径） |
| `python -m pytest tests -q --tb=short` | 125 项全部通过（0 失败） |
| `node node_modules/@playwright/test/cli.js test --reporter=line` | Edge 全量 37 项通过 |

## 本机 WSL Arch Linux 验证

环境：WSL2 Arch Linux、`rustc 1.100.0`、`cargo 1.100.0`、`rustfmt 1.11.0`、`clippy 0.1.100`、`python3 3.14.10`（使用独立 `CARGO_TARGET_DIR=/tmp/texel-linux-target`）。

| 命令 | 实际结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked` | 通过 |
| `cargo test --workspace --locked` | 80 项全部通过 |
| `cargo build --bin texel --locked` | 通过 |
| `texel check --project site` | 128 节、590 块、零警告 |
| Linux 120 次 `examples/textbook` `check` 压测 + 3 种内置样式 `check`/`build` | 全部通过（0 失败） |

## 范围与平台限制

- WSL Arch Linux 未安装 Linux 版 `pip`/`pytest`、Node 与 Chromium，因此 Linux 侧全量 Python 套件、发行包脚本与 Chromium 浏览器测试仍待远端 GitHub Actions CI（[ci.yml](../../../.github/workflows/ci.yml)）在推送后完成最终双平台验证。
- 2026-12-14 曾偶发的 `0xC0000005` 在正常本机 2,000+ 次压测中未复现，若未来在任何环境重现需重新开启调查并抓取调试器调用栈。
