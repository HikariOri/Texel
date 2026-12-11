# ADR 0014：CLI 参数解析迁移至 clap

状态：已接受（2026-12-12）

## 背景
ADR 0007 在 M1 阶段暂用标准库 `std::env::args()` 手写参数解析以减少初期依赖。随着 CLI 扩展至 7 个子命令（`init` / `trust` / `check` / `build` / `graph` / `watch` / `serve`），手写循环代码冗长，且缺乏子命令级 `--help`、`--flag=value` 语法与拼写建议。

## 决策
- 在工作区锁定 `clap = "=4.6.10"`（启用 `derive` feature），供 `crates/cli` 使用，替代 `crates/cli/src/main.rs` 中的手写参数循环。
- 使用 `Cli::try_parse_from` 保留既有 CLI 契约：
  - `--help` / `-h` / `help` / `--version` / `-V` 返回退出码 `0`；
  - 无子命令或参数错误返回退出码 `2`；当传入 `--json` 时输出 `schema_version: 1` 与 `E0002` 纯文本诊断（无 ANSI 转义码）；
  - 保留 `--depth 1..=3`、`--max-nodes >= 1`、`--max-cycles >= 1`、`--kind` / `--relation` 逗号分隔及可重复传参、`serve --host` 仅限本地回环地址（`127.0.0.1` / `localhost` / `::1`）等校验规则。
- 许可审核：本次新增 16 个 Rust 传递依赖（`clap 4.6.10`、`clap_builder 4.6.10`、`clap_derive 4.6.9`、`clap_lex 1.1.2`、`anstream 1.0.1`、`anstyle 1.0.15`、`anstyle-parse 1.0.1`、`anstyle-query 1.1.6`、`anstyle-wincon 3.0.12`、`colorchoice 1.0.6`、`is_terminal_polyfill 1.70.2`、`once_cell_polyfill 1.70.2`、`strsim 0.11.1`、`utf8parse 0.2.2`、`windows-link 0.101.0`、`windows-sys 0.101.0`），全部为 `MIT` 或 `MIT OR Apache-2.0`。

## 影响
- 更新根目录 `Cargo.toml`、`crates/cli/Cargo.toml`、`Cargo.lock` 与 `crates/cli/src/main.rs`。
- 新增 `crates/cli` 单元测试覆盖 `Cli::command().debug_assert()`、全部子命令解析、`--flag=value`、非法参数拦截与退出码契约。
