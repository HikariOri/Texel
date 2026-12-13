# M15　官网迁移验收

2026-12-13 · [决策](../../adr/0030-site-project.md) · [任务](TASKS.md) · [官网配置](../../../site/texel.toml)

## 发现与修复

[最初的验收](../../../tests/m15/test_site.py)有 3 项失败，1 项通过：根配置仍是 v1，没有 `guide`、`notes` 两本书，示例书副本不存在，首页没有书籍入口。只有 Pages 工作流的发布目录检查通过。原始输出保存在忽略文件 `red.log`。

迁移中发现以下问题。

- 说明文字仍按 v1 编写：快速开始用 `texel init` 创建 v1 项目，配置一章以 v1 双清单为主，输出目录列出 `pages/` 与 `parts/`，反链说明写作“每个小节页面底部”。现均按 v2 改写，快速开始改用 `texel create --book` 与 `texel add`，并保留一节“从 v1 升级”。
- 站点根的图谱 CLI 只接受限定 ID，原示例 `--focus thm-ftc` 报 `E0201`。说明改为 `notes::thm-ftc`，另给出独立书使用本地 ID 的写法。
- `examples/textbook` 的语法全览仍引用已删除的 `examples/demo`，M14 的路径扫描不含 `examples/` 本身，因此未发现。示例改为 `examples/textbook`，配置片段改为 v2，扫描范围加入 `examples/` 与整个 `site/`，并跳过 `dist`、`.texel` 等构建产物。

## 官网

`site/` 现在是 `kind = "project"`，首页列出《Texel 使用说明》与《数学笔记》。说明书的八章分为三部，各章保留原有 H1 与 H2。示例书是 `examples/textbook` 的副本，说明书中的 Demo 链接全部改为 `@ref(notes::id)`。旧的 v1 Demo、语法全览副本与未使用的插图已删除，站点标志与页签图标取自仓库标志。输出目录仍为 `site/dist/html`，Pages 与 CI 工作流无需修改。

## 本机验证

| 命令 | 环境 | 结果 |
|---|---|---|
| `cargo fmt --all --check` | Windows | 通过 |
| `texel check --project site`、`texel build --project site` | Windows | 通过，0 警告 |
| `texel build --project site --renderer mathjax --math-mode static` | Windows | 通过，0 警告 |
| `python -m pytest tests -q --tb=short` | Windows | 46 项通过，含 5 项 M15 用例 |
| `pnpm test` | Windows Edge | 27 项通过 |

本轮未修改 Rust 代码，未重跑 clippy 与 `cargo test`。未在 Linux 上复验，未运行远端 CI，未部署 Pages，没有下载依赖或修改 golden。

## 范围与后续

示例书以副本形式维护。修改 `examples/textbook` 后运行 `python scripts/sync_site_demo.py` 同步，未同步时测试失败并提示该命令。首页仍不展示书籍副标题，导航分组名 `Books` 在中文站点中仍为英文，留给待办 24a、24b。三语文档（03b）尚未开始，官网目前只有中文。
