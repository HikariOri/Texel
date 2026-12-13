# 示例

**简体中文** · [English](README.en.md) · [日本語](README.ja.md)

四个示例都使用 v2 清单，正文为中文数学笔记，默认用 KaTeX 渲染公式。命令从仓库根目录运行，需先将 `texel` 加入 PATH，或用 `cargo build --bin texel` 后改用 `target/debug/texel`。构建结果写入各示例的 `dist/`，可直接打开其中的 `index.html`。

| 示例 | 用途 | 从这里开始 |
|---|---|---|
| [`minimal-book`](minimal-book) | 能构建的最小书籍，与[配置手册的最小示例](../docs/manual/02-project.md#最小示例)逐字一致 | 第一次试用 |
| [`minimal-blog`](minimal-blog) | 能构建的最小单篇文章 | 只写一篇文章 |
| [`textbook`](textbook) | 书籍正文的全部写法：Part、两种编排、Notebook、附录、文献、自定义环境与语法全览 | 写一本书 |
| [`site`](site) | 一本书、两篇文章与站点外观组成的多作品网站，含跨作品引用和选择性导出 | 建个人站点 |

动态公式和静态 KaTeX 需要浏览器访问锁定的 CDN。离线阅读请用 `--renderer mathjax --math-mode static`，它需要 Node.js 和仓库中已锁定的数学依赖，见[渲染依赖表](../docs/manual/07-output-themes.md#数学渲染)。

[`tests/m14/test_examples.py`](../tests/m14/test_examples.py) 逐条运行下列 `sh` 代码块中以 `texel` 开头的命令，并检查编号、页面和引用。`serve` 与不带 `--once` 的 `watch` 需手动验证。

## `minimal-book`

前提：仅需 `texel`。章页在 `dist/html/chapters/ch-limits.html`，公式编号为 1.1。

```sh
texel check --project examples/minimal-book
texel build --project examples/minimal-book
```

## `minimal-blog`

前提：仅需 `texel`。单篇博客的首页直接显示正文，不生成文章列表。

```sh
texel check --project examples/minimal-blog
texel build --project examples/minimal-blog
```

## `textbook`

前提：执行 Notebook 需要 Python、Jupyter 内核和 `workers/python` 的依赖，见 [Notebook 手册](../docs/manual/04-notebooks.md)。不执行时只读取已保存的输出。静态公式另需 Node.js。官网的《数学笔记》是本示例的副本（[site/textbook](../site/textbook/book.toml)），修改本示例后运行 `python scripts/sync_site_demo.py` 同步，测试会逐文件比对。

```sh
texel check --project examples/textbook
texel build --project examples/textbook
texel build --project examples/textbook --renderer mathjax --output dist/mathjax
texel build --project examples/textbook --theme newsprint --output dist/newsprint
texel build --project examples/textbook --renderer mathjax --math-mode static --output dist/static
texel watch --project examples/textbook --once
texel graph --project examples/textbook --focus thm-ftc --depth 2
texel graph --project examples/textbook --backlinks def-limit --json
texel trust analysis/ftc.ipynb --project examples/textbook  # 先审阅代码再授权
texel build --project examples/textbook --execute
```

手动预览：

```sh
texel serve --project examples/textbook --watch
```

| 功能 | 位置 |
|---|---|
| 书籍信息、三个 Part、附录 | [`book.toml`](textbook/book.toml) |
| 单文件整章，H2 开启各节 | [`analysis/limits.md`](textbook/analysis/limits.md) |
| 每节一个文件，节序写在清单中 | [`analysis/derivative.md`](textbook/analysis/derivative.md)、[`analysis/product-rule.md`](textbook/analysis/product-rule.md) |
| Notebook 节：代码回显、隐藏代码、已保存输出 | [`analysis/ftc.ipynb`](textbook/analysis/ftc.ipynb) |
| Part 和章用 `\include` 编排 | [`algebra/index.md`](textbook/algebra/index.md)、[`algebra/linear/index.md`](textbook/algebra/linear/index.md) |
| 全部 18 种内置环境与全部关系属性 | `analysis/`、`algebra/` 下各文件 |
| 自定义环境 `technique` 与属性 `difficulty`、宏 `\RR` `\NN` `\eps` | [`texel.toml`](textbook/texel.toml)、[`analysis/limits.md`](textbook/analysis/limits.md) |
| 公式编号与 `numbered=false`、具名三线表与 GFM 表格 | [`analysis/derivative.md`](textbook/analysis/derivative.md)、[`analysis/product-rule.md`](textbook/analysis/product-rule.md) |
| 单图、图组网格布局、SVG 净化 | [`algebra/linear/matrices.md`](textbook/algebra/linear/matrices.md) |
| BibTeX 引用、定位符、参考文献页 | [`references.bib`](textbook/references.bib) |
| CommonMark 与 GFM 语法全览、代码高亮、转义 | [`showcase/markdown.md`](textbook/showcase/markdown.md) |
| 附录编号与引用 | [`appendices/notation.md`](textbook/appendices/notation.md) |

## `site`

前提：仅需 `texel`。完整站点在 `dist/html`，单独导出的默认目录见[出版手册](../docs/manual/09-publication.md#交叉引用与导出)。

```sh
texel check --project examples/site
texel build --project examples/site
texel build --project examples/site --book algebra
texel build --project examples/site --blog svd
texel build --project examples/site --all-blogs
texel watch --project examples/site --blog svd --once
```

| 功能 | 位置 |
|---|---|
| 站点标题、简介、页签图标、标志、横幅 | [`texel.toml`](site/texel.toml)、[`assets/`](site/assets) |
| 站长姓名、介绍、头像与外部链接，每页页脚 | [`texel.toml`](site/texel.toml) 的 `[profile]`、`[footer]` |
| 书籍副标题、作者、首版与更新日期、简介、封面与附录 | [`books/algebra/book.toml`](site/books/algebra/book.toml) |
| 文章日期、作者、摘要、标签，以及只填必填字段的文章 | [`blog/blog.toml`](site/blog/blog.toml) |
| 书与文章互相引用 `@ref(作品::ID)` | [`books/algebra/chapters/spectral.md`](site/books/algebra/chapters/spectral.md)、[`blog/svd/index.md`](site/blog/svd/index.md) |
| 单独导出时未收录目标的悬浮说明 | `--blog svd` 的产物 |
