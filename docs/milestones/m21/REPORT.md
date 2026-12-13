# M21　三语诊断验收

2026-12-13 · [待办 16b](../../design/BACKLOG.md) · [ADR 0036](../../adr/0036-diagnostic-language.md)

## 结果

初版 [CLI 测试](../../../tests/m21/test_locales.py) 在实现前有 6 项失败，3 种环境下的诊断都显示中文。成功构建的字节一致性测试通过。失败记录保留在本机 `target/m21-red.log`。

完成后用同一项目切换中文、英文和日文。纯文本包含 JSON 的消息和修复提示，错误码、原因、严重性、主位置、关联位置、诊断顺序和退出码保持一致。覆盖配置键、标题冲突、解析缓存、引用候选、警告、参数校验和路径错误。另在中文 Windows 上清除三个语言变量，确认回退到用户界面语言。

首次完整 Rust 回归在两个平台都发现重复 ID 测试依赖中文“建议”一词。现逐项核对建议使用的 ID 和首次定义的文件。首次输出保留在本机 `target/m21-windows-first.log` 和 `target/m21-linux-first.log`。

## 本地验证

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows 通过 |
| M19 严格 Rustdoc 检查、`cargo test --workspace --locked --offline` | Windows 和 WSL Arch Linux 各通过 76 项，含 15 项文档测试 |
| `cargo build --bin texel --locked --offline`、`python -m pytest tests -q --tb=short` | Windows 96 项通过，含真实内核的日文报错与原始异常检查 |
| `python -m pytest tests/m21 -q` | Windows 和 WSL Arch Linux 各通过 10 项。WSL 的系统 Python 只读加载本机已有的 pytest 模块，使用 Linux 版 CLI |
| `pnpm test` | Windows Edge 28 项通过 |
| `python scripts/sync_site_guides.py --check`、`texel check --project site`、`texel build --project site` | 三语指南同步，官网 117 节、550 块，零警告 |

命令帮助、成功状态和第三方错误详情保留原文。测试覆盖有代表性的诊断路径，未逐句人工审校所有译文。未运行远端 CI 或 Linux 完整 Python 套件。下一阶段建议处理待办 11，验证复制的代码与原文一致。
