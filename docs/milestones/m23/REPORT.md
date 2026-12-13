# M23　图片灯箱验收

2026-12-13 · [待办 05](../../design/BACKLOG.md) · [ADR 0038](../../adr/0038-lightbox.md)

在 320 像素宽的视口中，旧版按钮实测高 32.8125 像素，低于本轮设定的 40 像素。首次输出保存在本机 `target/m23-red.log`。拖动测试还发现测试服务器未设置 SVG 类型，浏览器显示了替代文字。修复响应类型后，[浏览器用例](../../../tests/browser/publication.spec.js)先检查单位圆图片解码宽度，再验证放大后的拖动距离。

单图使用官网概览，图组使用教材线性代数章。实测按钮在窄屏可见，拖动后保持放大，切图后恢复 100%，Tab 正反向循环，单图跳过禁用控件，关闭后焦点返回原图。触摸模拟覆盖点击和横竖屏切换，拖动使用鼠标验证。未做手机真机测试或远端 CI。

| 本地命令 | 结果 |
|---|---|
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows 通过 |
| `cargo test --workspace --locked --offline` | Windows 和 WSL Arch Linux 各通过 76 项 |
| `python -m pytest tests -q --tb=short` | Windows 96 项通过，包含真实 Notebook 内核 |
| `pnpm test` | Windows Edge 31 项通过 |
| `python scripts/sync_site_guides.py --check`、`texel check --project site`、`texel build --project site` | 官网 121 节、557 块，零警告 |

下一阶段建议处理待办 02a，制定排版规范。
