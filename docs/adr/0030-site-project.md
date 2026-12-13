# ADR 0030　官网改为两本书的站点

2026-12-13 · 采纳 · 补充 [ADR 0028](0028-example-catalogue.md)

官网 `site/` 原是 v1 单书，使用说明与 Demo 混在三个 Part 中，每节一页，Demo 是 v1 写法的旧副本，与 M14 重建后的 `examples/textbook` 内容已不一致。现在 `site/texel.toml` 改为 `schema_version = 2`、`kind = "project"`，登记两本书：

- `guide`：《Texel 使用说明》，原八个说明文件各成一章，原三章改为三个 Part，章 ID 由 `sec-*` 改为 `ch-*`。章文件保留原有 H1 与 H2，内容按 v2 改写配置、快速开始、Notebook、图谱 CLI 与输出目录的说明。
- `notes`：《数学笔记》，即 `examples/textbook` 去掉根配置后的副本，放在 `site/textbook/`。

清单路径不允许 `..`，书籍目录必须位于站点根内，因此不能直接引用 `examples/textbook`。采用副本。修改示例后运行 `python scripts/sync_site_demo.py` 复制新增和修改的文件并删除多余文件，`--check` 只报告差异。M15 测试逐文件比对（忽略换行差异），未同步时失败并提示该命令。站点根配置须包含示例书所需的宏、自定义环境与文献条目。说明书指向示例书的链接全部改为 `@ref(notes::id)`，旧的 v1 Demo 文件和 `markdown-showcase.md` 删除。站点外观使用仓库的 Texel 标志。输出目录仍是 `site/dist/html`，Pages 工作流无需改动。
