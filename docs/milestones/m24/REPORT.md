# M24　排版规范验收

2026-12-13 · [待办 02a](../../design/BACKLOG.md) · [ADR 0039](../../adr/0039-typography.md)

[排版规范](../../spec/TYPOGRAPHY.md)说明中文混排、数学记号、定界符、引用与受保护内容。三语手册和官网写作章提供摘要。初版离线整理，随后在线核对[《中文文案排版指北》](https://github.com/sparanoid/chinese-copywriting-guidelines)，修正中文量词间距并补充产品名称例外。M24 未修改编译器、用户书稿或 Notebook。

[测试](../../../tests/m24/test_typography.py)先于规范建立，第一次因缺少规范文件失败，保留在本机 `target/m24-red.log`。两版源码分别通过真实 CLI 构建，均保留一个编号为 1.1 的公式和同一引用目标。链接与代码保持原样。反例 `$ x $` 在该上下文触发定界符错误 E0101。

| 本地命令 | 验收结果 |
|---|---|
| `python -m pytest tests/m24 -q -rs` | Windows 4 项通过，含静态 KaTeX 与 MathJax。WSL Arch Linux 2 项通过，因缺少本地 Node.js 环境跳过 2 项静态测试 |
| `python -m pytest tests -q --tb=short` | Windows 100 项通过，包含上述 4 项 |
| `pnpm test` | Edge 首轮因临时端口 6566 被浏览器拒绝，1 项未加载页面。重新分配端口后完整 31 项通过。保留首轮输出 `target/m24-browser.log` |
| `python scripts/sync_site_guides.py --check`、`texel check --project site`、`texel build --project site` | 三语同步，官网 124 节、563 块，零警告 |

本轮只改文档和验收测试，未重跑 Rust 工作区套件或远端 CI。下一阶段建议先处理待办 06。自动格式化仍是待办 02b。
