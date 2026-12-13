# M17　三语文档验收

2026-12-13 · [待办 03b](../../design/BACKLOG.md) · [ADR 0032](../../adr/0032-localized-guides.md)

## 交付范围

- [简体中文](../../manual/README.md)、[English](../../manual/en/README.md)、[日本語](../../manual/ja/README.md) 各有目录与九章，支持同页切换。根 README、文档导航和四个示例的说明均提供三语入口。
- 官网保留原有中文指南和示例书路径，新增 `guide-en` 与 `guide-ja`。每本指南八章。译本合并配置与出版、命令与诊断两个主题组，正文取自对应手册。三本指南按同一章 ID 互链。英文与日文概览单独编写，指向同一份教材。
- 本轮翻译说明文字，保留中文教材正文、程序诊断语言和官网现有阅读器界面。后续维护见[测试指南](../../design/TESTING.md)。

## 本地验证

最初两项测试因译本缺失和找不到 `guide-en` 失败，原始输出保存在本地忽略文件 `red.log`。后续测试验证了两种译文的建书示例、三套编号、三语选项及诊断码、示例命令一致性与互链。24 个官网指南章页共有 48 个同章语言链接。

| 命令或检查 | 环境与结果 |
|---|---|
| `python scripts/sync_site_guides.py --check` | 14 份同步章稿一致 |
| `texel check --project site`、`texel build --project site` | Windows 与 WSL Arch Linux 均为 111 节、525 块、零警告。Linux 指定单独输出目录，两份产物的 57 个 HTML 文件逐字节一致 |
| `python -m pytest tests -q --tb=short` | Windows 66 项通过，包含真实 Jupyter 内核 |
| `pnpm test` | Windows Edge 28 项通过，含配置章三语切换。浏览器测试使用本地锁定的公式资源 |
| `cargo build --release --bin texel --locked --offline`、`python scripts/package.py --skip-build --target windows-m17-local-check` | Windows 本地 ZIP 校验通过。包内三份根 README、三份示例目录和 30 份手册文件与仓库逐字节一致 |
| 本地 Markdown 路径与标题锚点 | 根 README、文档导航、各语言手册和示例目录共检查 326 处本地链接，均可定位 |

Linux 使用已有离线依赖目录和 `--config target/m11-linux.toml` 编译 CLI。WSL 缺少 pytest，未在 Linux 运行 Python 套件。未下载依赖、部署 Pages、发布安装包或触发远程 CI。下一阶段建议评估待办 08。
