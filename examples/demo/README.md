# Texel Demo

本目录是 v1 的 Markdown 与 Notebook 示例。命令从仓库根目录运行，需将 `texel` 加入 PATH。动态公式和静态 KaTeX 都会请求 CDN。要离线阅读公式，请先准备 Node.js 和锁定的数学依赖，再使用下方静态 MathJax 命令。见[渲染依赖表](../../docs/manual/07-output-themes.md#数学渲染)。

```bash
texel check --project examples/demo                 # 仅校验
texel build --project examples/demo                 # 生成 examples/demo/dist/html
texel build --project examples/demo --renderer mathjax
texel build --project examples/demo --renderer mathjax --math-mode static
texel build --project examples/demo --theme newsprint
texel graph --project examples/demo --focus thm-ftc --depth 2
texel graph --project examples/demo --backlinks thm-ftc --json
texel watch --project examples/demo                 # 监听变更并增量编译
texel serve --project examples/demo --watch         # 本地预览 http://127.0.0.1:PORT
texel trust notes/ftc.ipynb --project examples/demo # 仅在审阅代码后授权
texel init my-notes                                 # 新建一个空笔记项目
```

打开 `examples/demo/dist/html/index.html`；导航栏可切换 light / dark 主题、进行搜索或进入交互式图谱，悬停任意交叉引用可预览完整渲染后的公式、图片、表格与代码块。

| 功能 | 位置 |
|---|---|
| Part / Chapter / Section 结构、罗马数字与全局章节号 | `book.toml` |
| Markdown 与 `.ipynb` 源 | `notes/*.md`、`notes/ftc.ipynb` |
| 全部 18 种内置环境（`definition`、`theorem`、`lemma`、`corollary`、`proposition`、`axiom`、`conjecture`、`example`、`counterexample`、`exercise`、`remark`、`property`、`algorithm`、`assumption`、`notation`、`identity`、`proof`、`solution`） | `limit.md`、`derivative.md`、`groups.md`、`matrices.md` |
| 嵌套自定义围栏块（`::::` 嵌套 `:::`） | `limit.md` |
| 自定义环境 `technique` 与带类型自定义属性 `difficulty` | `texel.toml`、`limit.md` |
| 行内与行间公式、`cases`、`aligned`、`bmatrix`、`pmatrix`、`vmatrix`、范数、内积、偏导、积分、宏 `\RR` / `\NN` / `\eps` | `limit.md`、`derivative.md`、`matrices.md`、`ftc.ipynb`、`markdown-showcase.md` |
| 方程编号与 `numbered=false` | `limit.md`、`derivative.md`、`matrices.md`、`ftc.ipynb`、`markdown-showcase.md` |
| 交叉引用 `@id`、`@ref(text=...)`、`@ref(format="number")`、`@refs`、前向与跨页引用、富媒体悬浮预览 | `limit.md`、`derivative.md`、`matrices.md`、`ftc.ipynb`、`markdown-showcase.md` |
| 全部关系属性：`depends-on`、`derives-from`、`generalizes`、`specializes`、`illustrates`、`contradicts`、`related-to`、`of` | 各环境属性 |
| 具名三线表（`::: table`）与普通 GFM 自动编号表格 | `derivative.md`、`markdown-showcase.md` |
| 单图（左/中/右对齐）、`columns` 整数列与带 `areas` 网格的 `figure-group`、行内图片、SVG 净化 | `matrices.md`、`markdown-showcase.md` |
| BibTeX 引用、定位符、参考文献页 | `references.bib` |
| 完整 CommonMark + GFM 语法全览：H1–H6 标题与显式 ID、粗斜删除线、硬换行、行内/引用/自动链接、多语言围栏/无语言/缩进代码块与保护区、多级有序（含自定义起始序号）/无序/混合/宽松/任务列表、多层嵌套引用块、分割线、数字与多段命名脚注、HTML 与 `$`/`@` 安全转义 | `markdown-showcase.md`、`limit.md`、`derivative.md` |
| Notebook：代码回显与隐藏、已有输出 | `ftc.ipynb` |
| 交互式图谱、反向链接、富媒体悬停预览、对象搜索 | 构建产物 |
| KaTeX / MathJax 双渲染器与 `dynamic` / `static` 双模式 | `--renderer`、`--math-mode` |
| 内置主题（`default`、`github`、`newsprint`、`night`、`pixyll`、`whitey`） | `--theme` |
