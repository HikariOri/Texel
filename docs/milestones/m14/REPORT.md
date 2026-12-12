# M14　示例重建验收

2026-12-13 · [决策](../../adr/0028-example-catalogue.md) · [任务](TASKS.md) · [示例目录](../../../examples/README.md)

## 发现与修复

[最初的验收](../../../tests/m14/test_examples.py)有 6 项失败，1 项通过：示例目录不存在，仓库内有 51 处引用指向将被删除或不存在的示例。原始输出经路径脱敏后保存在忽略文件 `red.log`。

逐条运行示例命令时发现两处问题。

- 从项目外用相对路径 `--project examples/textbook` 执行 Notebook 时，worker 在项目根内又拼接一次项目路径，报 `E0002` 找不到 Notebook。编译器现在先把项目根转为绝对路径再交给 worker。真实内核验收覆盖这一路径。
- 旧 Demo 的 Notebook 保存输出为 $\sin 1$，而代码计算的是左矩形和，执行后结果不同。示例改为中点公式并保留六位小数，保存输出与执行结果一致。

## 示例

旧的 `demo`、`library`、`textbook`、`article`、`posts` 已删除。`textbook` 由 v1 Demo 改写为 v2 书籍：分析部分用清单编排，含单文件整章、分节文件和 Notebook 节；代数部分用 `\include` 编排两章。`site` 由原 `library` 扩展，增加站点外观、书籍信息、第二节，以及一篇填写全部字段和一篇只填必填字段的文章。

浏览器用例按新的章页路径迁移。变化如下：v2 章标题 H1 位于 `article` 之前；反链来源改为所在节 `sec-md-math-link`；搜索上下文显示新节名；书中新增的本页引用使反链分组变为两个，断言改为定位到“来自其他页面”的分组。其余断言不变。

## 本机验证

| 命令 | 环境 | 结果 |
|---|---|---|
| `cargo fmt --all --check` | Windows | 通过 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows | 通过 |
| `cargo test --workspace --locked --offline` | Windows | 59 项通过 |
| `python -m pytest tests -q --tb=short` | Windows | 41 项通过，含真实 Jupyter 内核与 7 项 M14 用例 |
| `pnpm test` | Windows Edge | 27 项通过 |
| 示例目录中的全部命令 | Windows | 由 M14 测试在临时副本中执行，含静态 MathJax 与 `--execute` |

本轮未在 Linux 上复验，未运行远端 CI。`serve` 和不带 `--once` 的 `watch` 未纳入自动验收。没有下载依赖、修改 golden 或发布站点。

## 范围与后续

官网 `site/notes` 仍保留 v1 Demo 副本，随待办 23 处理。`site` 示例显示出三处缺口：首页不展示书籍副标题和文章标签，导航分组名 `Books`、`Articles` 在中文站点中仍为英文，已记入待办 24 的建议。仓库内未跟踪的 `examples/calculus` 只含构建产物和空目录，不属于示例集，本轮未处理。

## 补充：章页反链与默认公式引擎

- 按 [ADR 0029](../../adr/0029-chapter-backlinks.md)，章页不再在每节末尾输出反链，改为在正文之后汇总一次。`chapter_layout` 测试先复现了每节各有一个反链区的旧行为，再验证只剩一个区块且位于 `</article>` 之后。浏览器用例中按节定位反链的选择器改为在汇总区内定位。
- 四个示例的 `texel.toml` 均指定 `math.renderer = "katex"`，配置手册的最小示例同步修改。验证 MathJax 与 NewCM 的浏览器用例改为显式传 `--renderer mathjax`。示例目录中的另一套渲染命令改为 MathJax。
- 复验结果：`cargo test` 59 项、`pytest` 41 项、`pnpm test` 27 项均通过，fmt 与 clippy 通过。
