# M25　自动排版验收

2026-12-13 · [待办 02b](../../design/BACKLOG.md) · [ADR 0040](../../adr/0040-markdown-format.md)

实现前，真实 CLI 无法识别 `format`，预览与语法错误用例失败，首次输出保留在本机 `target/m25-red.log`。实现后，[专项用例](../../../tests/m25/test_format.py)在临时项目核对了预览、检查和显式写回。带 CRLF、行末硬换行且文件末尾无换行的样例逐字节符合预期。第二次写回内容不变。非法语法、越界路径和 Notebook 均未改写。

在教材副本 `algebra/linear/matrices.md` 追加待排版段落，写回后通过 `--check`。前后两次真实构建均成功，章页的公式锚点、引用目标和公式编号元素数量保持一致。

| 本地验证 | 结果 |
|---|---|
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows 通过 |
| 严格 Rustdoc、`cargo test --workspace --locked --offline` | Windows 和 WSL Arch Linux 各通过 77 项 |
| `python -m pytest tests/m25 -q` | Windows 与 Linux 各 6 项通过 |
| `python -m pytest tests -q --tb=short`、`pnpm test` | Windows 106 项、Edge 31 项通过 |
| `python scripts/sync_site_guides.py --check`、`texel check --project site`、`texel build --project site` | 官网 125 节、573 块，零警告 |

仅处理显式选择的单个 Markdown 文件。不会改写公式内部、替换标点或推断全部专名。未运行远端 CI 和 Linux 全部 Python 测试。下一阶段建议处理待办 06。
