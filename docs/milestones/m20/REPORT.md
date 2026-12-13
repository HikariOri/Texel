# M20　配置键和标题诊断验收

2026-12-13 · [待办 16a](../../design/BACKLOG.md) · [ADR 0035](../../adr/0035-actionable-diagnostics.md) · [诊断手册](../../manual/08-diagnostics.md)

首批 8 个真实 CLI 用例在旧版本全部失败，记录保留在本地忽略文件 `target/m20-red.log`。新增场景后共 19 个专项用例。以下为两个独立临时项目的 `texel check` 输出。

```text
error[E0002]: 表 [math] 不支持配置键「rendrer」 (texel.toml:9:1)
  hint: 相近的配置键是 `renderer`，请核对键名。

error[E0105]: H1 标题「导数」与清单标题「极限」不一致 (draft/one.md:2:1)
  note: 关联位置 draft/book.toml:7:9
  hint: 请将 Markdown 的 H1 标题文字改为「极限」，或将清单中的 `title` 改为「导数」。
```

配置错误仍退出 2，标题冲突仍退出 1。JSON 可按 `reason` 区分 `unknown_field` 与 `title_mismatch`。旧字段和字节范围保留。读取旧诊断时，缺失原因和关联行列分别默认为空选项和空列表。直接用 Rust 结构体字面量创建 `Diagnostic` 的调用方需补齐新增字段，或使用 `Diagnostic::error`、`Diagnostic::warning`。

## 本地验证

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows 通过 |
| M19 严格 Rustdoc 检查、`cargo test --workspace --locked --offline` | Windows 和 WSL Arch Linux 各通过 75 项测试，含 15 个文档示例。WSL 使用现有离线源 |
| `python -m pytest tests -q --tb=short` | Windows 86 项通过，含 19 项 [M20 用例](../../../tests/m20/test_diagnostics.py) 与真实 Notebook 执行 |
| `pnpm test` | Windows Edge 28 项通过 |
| `python scripts/sync_site_guides.py --check`、`texel check --project site`、`texel build --project site` | 译文同步，官网 115 节、542 块，零警告 |

本轮覆盖编译器加载清单时的未知键和标题文字冲突。键名提示面向 ASCII 配置字段，不推断任意自定义名称。类型错误、缺少字段等保留原有诊断。未运行远端 CI 和 Linux 完整 Python 测试。诊断正文仍沿用现有语言，下一阶段建议处理 16b。
