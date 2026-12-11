# Texel Demo

覆盖全部功能的示例笔记项目。命令均在仓库根目录执行（先 `cargo build --release --bin texel`，可执行文件 `target/release/texel`）：

```
texel check --project examples/demo                 # 仅校验
texel build --project examples/demo                 # 生成 examples/demo/dist/html
texel build --project examples/demo --renderer mathjax
texel graph --project examples/demo --focus thm-ftc --depth 2
texel graph --project examples/demo --backlinks thm-ftc --json
texel watch --project examples/demo                 # 监听变更并增量编译
texel serve --project examples/demo --watch         # 本地预览 http://127.0.0.1:PORT
texel trust notes/ftc.ipynb --project examples/demo # 信任后才可用 --execute 执行 notebook
texel init my-notes                        # 新建一个空笔记项目
```
打开 `examples/demo/dist/html/index.html`；导航栏可切换 light/dark、搜索、进入交互式图谱。

| 功能 | 位置 |
|---|---|
| Part/Chapter/Section 结构、罗马数字/全局章节号 | `book.toml` |
| Markdown 与 `.ipynb` 源 | `notes/*.md`、`notes/ftc.ipynb` |
| 全部内置环境（definition…exercise、proof、remark） | `limit.md`、`groups.md` |
| 自定义环境 `technique`（声明式注册） | `texel.toml`、`limit.md` |
| 行内/行间公式、`aligned`、矩阵、宏 `\RR` | `derivative.md`、`matrices.md` |
| 方程编号、`numbered=false` | `derivative.md` |
| 交叉引用 `@id`、`@ref`、`@refs`、前向/跨页引用 | `limit.md` |
| 关系 depends-on / derives-from / generalizes / illustrates / related-to / proves | 各环境属性 |
| 三线表 | `derivative.md` |
| 单图、`figure-group`、SVG 净化 | `matrices.md` |
| BibTeX 引用、定位符、参考文献页 | `references.bib` |
| GFM：任务列表、脚注、代码块 | `derivative.md` |
| Notebook：代码回显/隐藏、已有输出 | `ftc.ipynb` |
| 交互式图谱、反向链接、悬停预览、对象搜索 | 构建产物 |
| KaTeX / MathJax 双渲染器 | `--renderer` |