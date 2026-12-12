# 项目配置与目录结构

本站使用 `texel init` 对应的 v1 双清单。v2 用 `texel create` 创建站点、独立书或博客，入口是 `texel.toml` 中的 `project.kind`。所有清单使用 UTF-8 TOML。配置路径相对所属清单，正文图片相对源文件。路径禁止越界和符号链接，`notebook.python` 可指定绝对路径。

## v2 书籍与博客

在 `schema_version = 2` 的项目中，`kind = "project"` 通过 `[[books]]` 的 `id`、`path` 和 `[blog]` 的 `path` 注册作品。独立书和博客分别使用 `kind = "book"`、`kind = "blog"`。独立书默认读取 `book.toml`，独立博客默认读取 `blog.toml`。

v2 书籍一章一页。章表的 `source` 可指向以 H1 开头的整章文件。章内用 H2 分节，或在导言后逐行写 `\include{section.md}` 引入以 H2 开始的节文件。也可在章表下按顺序列出 `sections`，此时章名取自清单。每个父项只选一种顺序来源。

## v1 根配置示例 {#sec-texel-toml}

以下为 v1 根配置示例。v2 的书和文章可覆盖数学、主题和文献设置，书还可以覆盖计数器，命令行选项优先。

```toml
schema_version = 1

[project]
title = "数学笔记"
language = "zh-CN"          # zh-* 使用中文界面，其余语言使用英文界面
output = "dist/html"        # 不得与源文件、配置、.texel 或 notebook.inputs 重叠

[math]
renderer = "mathjax"        # mathjax（默认）| katex
mode = "dynamic"            # dynamic（浏览器联网加载 CDN 资源）| static（构建期预编译）
strict = true               # KaTeX 严格检查

[math.macros]               # 宏名不带前导反斜杠
RR = "\\mathbb{R}"
NN = "\\mathbb{N}"
eps = "\\varepsilon"

[numbering]
part = "roman"              # Part 编号：罗马数字
chapter = "global"          # Chapter 编号：全书连续

[numbering.counters.theorem]
scope = "section"           # 计数器作用域：section | chapter | part | book
format = "{chapter}.{section}.{n}"
members = ["definition", "theorem", "lemma", "corollary", "proposition", "axiom", "conjecture", "property", "identity"]

[bibliography]
sources = []                 # 有文献时填写 .bib 路径
style = "gb-t-7714-2015-numeric"
scope = "book"               # book | chapter

[notebook]
python = "python"
kernel_name = "python3"
timeout_sec = 120
total_timeout_sec = 600
echo = true
output = true
eval = true
warning = true
cache = true
inputs = []                  # 声明 notebook 读取的外部数据文件，参与缓存键

[theme]
name = "default"             # default | github | newsprint | night | pixyll | whitey

[graph]
max_local_nodes = 300        # 局部知识图谱默认节点上限
```

命令行选项 `--renderer`、`--math-mode` 与 `--theme` 会分别覆盖 `math.renderer`、`math.mode` 与 `theme.name`，便于在不改动配置文件的情况下快速切换构建目标。

## 公式编号

行间公式默认按章编号，如 1.1、1.2。闭合行写 `$$ {numbered=false}` 可跳过一条，不占用序号。要按节重置，把下表放入 `texel.toml`，第一章第二节的首条公式将标为 1.2.1。

```toml
[numbering.counters.equation]
scope = "section"
format = "{chapter}.{section}.{n}"
members = ["equation"]
```

若希望显示 E1-1、E1-2，则把 `scope` 改为 `"chapter"`，`format` 改为 `"E{chapter}-{n}"`。同一计数器只声明一次。

## v1 书籍目录编排 {#sec-book-toml}

`book.toml` 通过数组顺序显式声明整本书的三级结构（`parts` → `chapters` → `sections`），每个 section 绑定一个 `.md` 或 `.ipynb` 文件，同一个源文件不能重复绑定到多个 section：

```toml
schema_version = 1

[[parts]]
id = "part-analysis"
title = "分析学"

[[parts.chapters]]
id = "ch-limits"
title = "极限与连续"

[[parts.chapters.sections]]
id = "sec-limit"
title = "极限与连续"
source = "notes/limit.md"
```

### ID 命名规范与全局防重 {#sec-id-rules}

- **格式要求**：所有 ID 必须满足小写 ASCII 正则 `^[a-z][a-z0-9_-]*$`；保留前缀 `auto-` 仅供编译器内部使用（违规触发 `E0206`）。
- **语义前缀**：推荐使用 `part-`、`ch-`、`sec-`、`def-`、`thm-`、`lem-`、`cor-`、`eq-`、`fig-`、`tbl-`、`alg-`、`ex-`、`exr-` 等语义前缀；前缀与对象类型冲突时编译器会给出警告 `W0203`。
- **全局唯一命名空间**：整本书共享单一对象 ID 命名空间，使得跨页交叉引用不受章节移动影响。若多处定义了同名 ID，编译器会报 `E0202`，并同时打印首次定义位置（`related`）以及按所在小节重命名的修复建议（`hint`）。
- **标题一致性**：若源文件首行包含一级标题（`# 标题`），其文本必须与 `book.toml` 中对应的 `section.title` 完全一致，否则报错 `E0105`。

## 声明式自定义环境 {#sec-custom-env}

无需修改编译器源码，只需在 `texel.toml` 中声明新的环境及其带类型自定义属性即可生效：

```toml
[environments.technique]
title = "方法"
numbered = true
counter = "theorem"         # 复用已有 counter（例如 theorem）
style = "technique"         # 安全的 CSS class token

[environments.technique.attributes.difficulty]
type = "string"             # string | int | bool
required = false
```

声明后即可在笔记中直接使用自定义块，例如本站 Demo 中的 @tech-geom：

```markdown
::: technique {#tech-geom title="几何级数求和" difficulty="基础" depends-on="def-limit"}
当 $\left\lvert r \right\rvert < 1$ 时，级数收敛于 $\frac{1}{1 - r}$。
:::
```

自定义环境名不能与 18 种内置环境、内置容器（`table` / `figure-group` / `bibliography`）或保留关键字冲突。
