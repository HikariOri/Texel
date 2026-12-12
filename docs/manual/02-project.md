# 02 项目与配置

项目根目录有两个配置文件，均为 UTF-8 TOML，`schema_version = 1`。路径一律是相对根目录的 POSIX 路径；禁止绝对路径、`..`、符号链接。未知键会报错。

## texel.toml

```toml
schema_version = 1

[project]
title = "数学笔记"
language = "zh-CN"          # zh-* 使用中文界面，其余为英文
output = "dist/html"        # 不得与源文件、配置、.texel 重叠

[math]
renderer = "mathjax"        # mathjax | katex
mode = "dynamic"            # dynamic（浏览器离线渲染）| static（构建期预编译）
strict = true               # 不支持的命令报诊断，不静默修改 TeX

[math.macros]               # 键不带反斜杠
RR = "\\mathbb{R}"

[numbering]
part = "roman"
chapter = "global"

[numbering.counters.theorem]            # 逐 counter 覆盖，需给出完整 members
scope = "section"
format = "{chapter}.{section}.{n}"
members = ["definition", "theorem", "lemma", "corollary", "proposition"]

[bibliography]
sources = ["references.bib"]            # BibTeX
style = "styles/my.csl"                 # 省略则使用内置 numeric 样式
scope = "book"                          # book | chapter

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
inputs = []                             # 声明 notebook 读取的数据文件，参与缓存键

[theme]
name = "default"                        # 内置主题：default | github | newsprint | night | pixyll | whitey（均支持 light/dark）

[graph]
max_local_nodes = 300
```

命令行选项 `--renderer` 会覆盖 `math.renderer`，`--math-mode` 会覆盖 `math.mode`，`--theme` 会覆盖 `theme.name`。

## book.toml

用数组顺序定义结构；每个 section 对应一个源文件，一个文件只能属于一个 section：

```toml
schema_version = 1

[[parts]]
id = "part-analysis"
title = "分析"

[[parts.chapters]]
id = "ch-limits"
title = "极限与连续"

[[parts.chapters.sections]]
id = "sec-limit"
title = "极限与连续"
source = "notes/limit.md"      # .md 或 .ipynb
```

- ID 全局唯一，格式 `^[a-z][a-z0-9_-]*$`；推荐前缀 `part-/ch-/sec-/def-/thm-/eq-/fig-/tbl-`，前缀与类型不符给出警告 `W0203`。`auto-` 前缀保留。
- 源文件的第一个 H1（若有）必须与 section 的 `title` 一致，否则 `E0105`。
- Part 编号为罗马数字，章节编号全书连续，节编号为 `章.节`；定理类对象默认在每节内重置。

## 自定义环境

无需改代码，在 `texel.toml` 声明：

```toml
[environments.technique]
title = "方法"
numbered = true
counter = "theorem"       # 必须是已存在的 counter
style = "technique"       # 安全的 CSS class token
```

之后即可使用 `::: technique {#tech-x title="..."}`。名称不能与内置环境、容器或保留类型冲突。

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)
