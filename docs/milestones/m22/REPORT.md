# M22　代码块复制验收

2026-12-13 · [待办 11](../../design/BACKLOG.md) · [ADR 0037](../../adr/0037-code-copy.md)

实现前，真实 CLI 编译[示例](../../../tests/m22/fixture)后，Edge 找到高亮内容但没有找到预期的两个按钮。首次失败输出保存在本地 `target/m22-red.log`。

实现后，[浏览器用例](../../../tests/browser/publication.spec.js)在 360 像素宽的视口用 Enter 和点击触发复制。高亮 Python 与纯文本保留了空行、缩进、制表符、特殊字符和末尾换行。按钮反馈成功、权限拒绝和接口缺失，提示可恢复，打印时保留代码并隐藏控件。Notebook 输出未添加按钮。

| 本地命令 | 结果 |
|---|---|
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows 通过 |
| `cargo test --workspace --locked --offline` | Windows 和 WSL Arch Linux 各 76 项通过 |
| `python -m pytest tests -q --tb=short` | Windows 96 项通过，包含真实 Notebook 内核 |
| `pnpm test` | Windows Edge 29 项通过 |
| `python scripts/sync_site_guides.py --check`、`texel check --project site`、`texel build --project site` | 官网 119 节、553 块，零警告 |

为保护用户剪贴板，测试在浏览器内捕获传给写入接口的字符串，未验证其他应用粘贴时的系统换行转换。未运行远端 CI。下一阶段建议处理图片灯箱。
