# ADR 0028　按场景重建示例目录

2026-12-13 · 采纳 · [待办 21、22](../design/BACKLOG.md)

原有 `demo`、`library`、`textbook`、`article`、`posts` 混用 v1 与 v2，且后三者只有一两行正文，读者难以判断从哪里开始。全部删除，改为四个 v2 示例：`minimal-book` 与 `minimal-blog` 只保留能构建的最少文件；`textbook` 汇集书籍正文的全部写法，含 Part、清单与 Markdown 两种编排、Notebook 节、附录、文献、自定义环境、图表和语法全览；`site` 用 `kind = "project"` 组织一本书、两篇文章与站点外观，演示跨作品引用和选择性导出。正文以中文和数学为主，沿用原 Demo 的分析与代数内容。

`examples/README.md` 是唯一目录，按示例列出用途、前提和命令。验收测试只解析其中 `sh` 代码块里以 `texel ` 开头的行，在临时副本中逐条执行，不调用 shell。`serve` 与不带 `--once` 的 `watch` 不在自动验收内。执行 Notebook 的命令改用测试本地内核，静态公式命令在缺少 Node.js 时跳过并注明。仓库内 README、手册、站点说明、脚本和测试引用的 `examples/名称` 都必须是带 `texel.toml` 的现存示例。

依赖旧 Demo 的浏览器断言按同等语义迁移到新示例。v1 示例不再保留，v1 兼容由 `tests/fixtures/basic` 与 `texel init` 模板继续覆盖。发行包改为附带全部示例。

验收中发现从项目外用相对 `--project` 执行 Notebook 会重复拼接项目路径。交给 worker 的项目根改为绝对路径，其余 Notebook 协议不变。
