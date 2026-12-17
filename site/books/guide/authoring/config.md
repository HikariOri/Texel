---
id: ch-config
---

# 项目配置与目录结构

简体中文 · @ref(guide-en::ch-config, text="English") · @ref(guide-ja::ch-config, text="日本語")

Texel 用 `texel create` 创建 v2 项目，入口是根目录 `texel.toml` 中的 `project.kind`：`book` 是一本独立的书，`blog` 是单篇或多篇文章，`project` 把多本书和至多一个博客合成一个站点。本站就是 `kind = "project"`。所有清单使用 UTF-8 TOML。配置路径相对所属清单，正文图片和引入文件相对当前源文件。路径禁止 `..`、越界和符号链接，`notebook.python` 可指定绝对路径。

## 本站的目录结构 {#sec-site-layout}

```
site/
├── texel.toml            # 站点根配置：作品登记、外观、数学、文献、图谱与自定义环境
├── references.bib        # 两本书共用的 BibTeX 文献
├── assets/               # 站点标志与页签图标
├── guide/                # 《Texel 使用说明》
│   ├── book.toml
│   ├── chapters/*.md     # 每个文件一章，H1 为章名，H2 开启各节
│   └── figures/
└── textbook/             # 《数学笔记》，与 examples/textbook 逐字节相同
    ├── book.toml
    └── analysis/ algebra/ showcase/ appendices/ figures/
```

清单路径不能含 `..`，书籍目录必须位于站点根内，所以示例书以副本形式放在 `site/textbook/`，用 `python scripts/sync_site_demo.py` 从 `examples/textbook` 同步，并由仓库测试保证两者一致。

## 站点根配置 {#sec-texel-toml}

以下为本站的根配置。`[[books]]` 的顺序就是首页和导航中的顺序，`id` 必须与书籍清单的 `book.id` 一致，也是跨作品引用的前缀。书籍清单的 `[book]` 还可以写 `subtitle`、`authors`、`date`（首版）、`updated`（最近更新）与 `description`，首页条目和书籍目录页会显示这些信息。

```toml
schema_version = 2

[project]
kind = "project"            # project | book | blog
title = "Texel"
description = "把 Markdown 与 Jupyter Notebook 编译成可交叉引用的数学笔记站点"
language = "zh-CN"          # zh-* 使用中文界面，其余语言使用英文界面
output = "dist/html"        # 不得与源文件、配置、.texel 或 notebook.inputs 重叠

[appearance]                # 可选；填写的图片必须存在
favicon = "assets/favicon.svg"
logo = "assets/logo.svg"

[footer]                    # 可选；纯文本，显示在每个页面底部
text = "© 2026 Texel contributors · MIT License"

# 个人站点可加站长信息、[about] 关于页与 [[nav]] 自定义顶栏；
# 多作品站点会自动生成 books/、blog/、blog/archives/、tags/（书籍/单章/文章统一标签）页面：
# [profile]
# name = "林知"
# bio = "整理数学笔记"
# avatar = "assets/avatar.svg"
# [[profile.links]]
# label = "GitHub"
# url = "https://github.com/example"

[[books]]
id = "guide"
path = "guide/book.toml"

[[books]]
id = "notes"
path = "textbook/book.toml"

# 注册博客时加上：
# [blog]
# path = "blog/blog.toml"

[math]
renderer = "katex"          # mathjax（默认）| katex
mode = "dynamic"            # dynamic（浏览器联网加载 CDN 资源）| static（构建期预编译）
strict = true               # KaTeX 严格检查

[math.macros]               # 宏名不带前导反斜杠
RR = "\\mathbb{R}"
NN = "\\mathbb{N}"
ZZ = "\\mathbb{Z}"
eps = "\\varepsilon"

[bibliography]
sources = ["references.bib"]

[theme]
name = "default"            # 唯一内置主题（浅/深切换 + 无衬线/衬线字体切换）

[table]
style = "three-line"        # three-line（默认，学术三线表）| normal（普通边框表格）

[graph]
max_local_nodes = 300       # 局部知识图谱默认节点上限
```

`[notebook]` 执行策略、`[graph]` 与 `[environments]` 只能写在站点根。书可在 `book.toml` 顶层覆盖 `[math]`、`[theme]`、`[table]`、`[bibliography]` 与 `[numbering]`，文章可在 `[[articles]]` 下覆盖前四者。命令行选项 `--renderer`、`--math-mode` 与 `--theme` 最后生效，便于在不改动配置文件的情况下快速切换构建目标。

## 公式编号

行间公式默认按章编号，如 1.1、1.2。闭合行写 `$$ {numbered=false}` 可跳过一条，不占用序号。要按节重置，把下表放入 `texel.toml` 或书的 `book.toml`，第一章第二节的首条公式将标为 1.2.1。

```toml
[numbering.counters.equation]
scope = "section"
format = "{chapter}.{section}.{n}"
members = ["equation"]
```

若希望显示 E1-1、E1-2，则把 `scope` 改为 `"chapter"`，`format` 改为 `"E{chapter}-{n}"`。同一计数器只声明一次。

## 书籍目录编排 {#sec-book-toml}

v2 书籍一章一页。`[book]` 写书名等作品信息，顶层 `[[parts]]` 与 `[[chapters]]` 二选一，附录用 `[[appendices]]` 单独声明。本书的清单节选如下，每章由一个 Markdown 文件写成：

```toml
schema_version = 2

[book]
id = "guide"
title = "Texel 使用说明"
subtitle = "安装、配置、写作与发布"

[[parts]]
id = "part-authoring"
title = "项目配置与写作规范"

[[parts.chapters]]
id = "ch-config"
title = "项目配置与目录结构"
source = "chapters/config.md"
```

章表的 `source` 指向以 H1 开头的整章文件，章内用 H2 分节，或在导言后逐行写 `\include{section.md}` 引入以 H2 开始的节文件。也可在章表下按顺序列出 `sections`，每节指向 `.md` 或 `.ipynb`，此时章名取自清单。每个父项只选一种顺序来源。《数学笔记》同时演示了这几种写法：@ref(notes::ch-limits) 是单文件整章，@ref(notes::ch-derivative) 在清单里列出两节，@ref(notes::sec-ftc) 的节是一份 Notebook，代数部分则用 `\include` 排列章节。

### ID 命名规范 {#sec-id-rules}

- **格式要求**：所有 ID 必须满足小写 ASCII 正则 `^[a-z][a-z0-9_-]*$`；保留前缀 `auto-` 仅供编译器内部使用（违规触发 `E0206`）。
- **语义前缀**：推荐使用 `part-`、`ch-`、`sec-`、`def-`、`thm-`、`lem-`、`cor-`、`eq-`、`fig-`、`tbl-`、`alg-`、`ex-`、`exr-` 等语义前缀；前缀与对象类型冲突时编译器会给出警告 `W0203`。
- **作品内唯一**：同一本书或同一篇文章共享单一对象 ID 命名空间，章节移动不影响引用。若多处定义了同名 ID，编译器会报 `E0202`，并同时打印首次定义位置（`related`）以及按所在小节重命名的修复建议（`hint`）。不同作品可以重名，跨作品引用写 `@ref(作品ID::对象ID)`。
- **标题一致性**：章文件的 H1 必须与清单中的章名完全一致，标题缺失、冲突或跳级报 `E0105`。

## 声明式自定义环境 {#sec-custom-env}

无需修改编译器源码，只需在站点根 `texel.toml` 中声明新的环境及其带类型自定义属性即可在所有作品中使用：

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

声明后即可在笔记中直接使用自定义块，例如《数学笔记》中的 @ref(notes::tech-geom)：

```markdown
::: technique {#tech-geom title="几何级数求和" difficulty="基础" depends-on="def-limit"}
当 $\left\lvert r \right\rvert < 1$ 时，级数收敛于 $\frac{1}{1 - r}$。
:::
```

自定义环境名不能与 18 种内置环境、内置容器（`table` / `figure-group` / `bibliography`）或保留关键字冲突。

## 从 v1 升级

`texel init` 仍生成 v1 双清单（`schema_version = 1`，节文件可写与节名一致的 H1，每节一页），已有 v1 项目可以照常构建。升级时把根配置改为 `schema_version = 2` 并补上 `project.kind`，书籍清单加上 `[book]` 表，再按上文调整标题层级。本站即由 v1 单书迁移而来，原先每节一个文件的写法改成了每章一个文件。
