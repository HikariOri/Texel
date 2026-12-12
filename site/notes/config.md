# 项目配置与目录结构

每个 Texel 项目的根目录包含两个 UTF-8 编码的 TOML 配置文件：`texel.toml` 与 `book.toml`，两者均声明 `schema_version = 1`。配置中所有路径必须为相对于项目根的 POSIX 路径；禁止绝对路径、`..` 越界路径与符号链接，未知配置键会直接报错（`E0002`）。

## texel.toml 完整配置 {#sec-texel-toml}

以下为包含全部可配置段与默认值的参考模板：

```toml
schema_version = 1

[project]
title = "数学笔记"
language = "zh-CN"          # zh-* 使用中文界面，其余语言使用英文界面
output = "dist/html"        # 不得与源文件、配置、.texel 或 notebook.inputs 重叠

[math]
renderer = "mathjax"        # mathjax（默认）| katex
mode = "dynamic"            # dynamic（浏览器渲染）| static（构建期预编译）
strict = true               # 不支持的 TeX 命令报错，绝不静默改写公式

[math.macros]               # 宏名不带前导反斜杠
RR = "\\mathbb{R}"
NN = "\\mathbb{N}"
eps = "\\varepsilon"

[numbering]
part = "roman"              # Part 编号：罗马数字
chapter = "global"          # Chapter 编号：全书连续

[numbering.counters.theorem]
scope = "section"           # 计数器作用域：section | chapter | book
format = "{chapter}.{section}.{n}"
members = ["definition", "theorem", "lemma", "corollary", "proposition"]

[bibliography]
sources = ["references.bib"] # BibTeX 文献源文件列表
style = "styles/my.csl"      # 省略则使用内置 numeric 样式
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

## book.toml 目录编排 {#sec-book-toml}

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
type = "string"             # string | integer | boolean
required = false
```

声明后即可在笔记中直接使用自定义块，例如本站 Demo 中的 @tech-geom：

```markdown
::: technique {#tech-geom title="几何级数求和" difficulty="基础" depends-on="def-limit"}
当 $\left\lvert r \right\rvert < 1$ 时，级数收敛于 $\frac{1}{1 - r}$。
:::
```

自定义环境名不能与 18 种内置环境、内置容器（`table` / `figure-group` / `bibliography`）或保留关键字冲突。
