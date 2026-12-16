# 02 项目与配置

**简体中文** · [English](en/02-project.md) · [日本語](ja/02-project.md)

从根目录的 `texel.toml` 判断版本。以下清单均为 UTF-8 TOML。表中“必填”表示在所属表出现时必须填写，未标必填的字段可以省略。空数组写作 `[]`，未指定的可选表使用下列默认值。

| 入口 | 配套清单 | 示例 |
|---|---|---|
| v1，`texel init` | 根目录 `book.toml`，按节发布 | `texel init` 生成的模板 |
| v2，`kind = "book"` | 根目录 `book.toml`，一章一页 | [最小书籍](../../examples/minimal-book/book.toml)、[完整教材](../../examples/textbook/book.toml) |
| v2，`kind = "blog"` | 默认 `blog.toml`，可用 `blog.path` 指定 | [单篇文章](../../examples/minimal-blog/blog.toml) |
| v2，`kind = "project"` | 注册零到多本书和至多一个博客 | [多作品站点](../../examples/site/texel.toml) |

## 最小示例

在空目录新建 `texel.toml`、`book.toml` 和 `limits.md`。运行 `texel check` 和 `texel build`，从 `dist/html/index.html` 进入第一章。仓库中的 [minimal-book](../../examples/minimal-book) 就是这三个文件。

```toml
# texel.toml
schema_version = 2

[project]
kind = "book"
title = "数学笔记"

[math]
renderer = "katex"
```

```toml
# book.toml
schema_version = 2

[book]
id = "analysis"
title = "数学笔记"

[[chapters]]
id = "ch-limits"
title = "极限"
source = "limits.md"
```

```markdown
# 极限

## 数列极限 {#sec-sequence}

$$
\lim_{n\to\infty}\frac{1}{n}=0
$$ {#eq-limit}
```

章页在 `chapters/ch-limits.html`，公式编号为 1.1。完整示例和分层引入规则见[项目、书籍与博客](09-publication.md)。

## 根配置 texel.toml

| 字段 | 类型 | 必填性、默认值与用途 |
|---|---|---|
| `schema_version` | 整数 | 每份清单必填，同一项目统一为 1 或 2 |
| `project.title` | 字符串 | 必填，非空，项目标题 |
| `project.language` | 字符串 | `zh-CN`，非空。中文界面使用 `zh` 开头的语言代码，其他语言显示英文 |
| `project.output` | 路径字符串 | `dist/html`，完整站点输出目录。单独导出有[独立默认目录](09-publication.md#交叉引用与导出) |
| `project.kind` | 字符串 | v2 必填，`project`、`book`、`blog` 三选一。v1 不写 |
| `project.id` | ID 字符串 | 仅 v2，默认省略。作品间引用使用作品清单的 ID |
| `project.description` | 字符串 | 仅 v2，默认无项目简介 |
| `appearance.logo` | 路径字符串 | 仅 v2，默认无项目标志 |
| `appearance.favicon` | 路径字符串 | 仅 v2，默认不指定自定义页签图标 |
| `appearance.banner` | 路径字符串 | 仅 v2，默认无横幅 |
| `profile.name` | 字符串 | 仅 v2 站点或博客，`[profile]` 表内必填且非空。站长信息显示在首页标题与简介之后，独立书写该表报 `E0002` |
| `profile.bio` | 字符串 | 默认无介绍 |
| `profile.avatar` | 路径字符串 | 默认无头像，填写时图片必须存在 |
| `[[profile.links]]` | 表数组 | 默认 `[]`。每项必填非空 `label` 与 `url`，`url` 仅支持 `https://`、`http://`、`mailto:` |
| `footer.text` | 字符串 | 仅 v2，`[footer]` 表内必填且非空。按纯文本显示在每个页面底部，常用于版权或许可声明 |
| `about.path` | 路径字符串 | 仅 v2 站点与博客，`[about]` 表内必填，指向项目根内 `.md` 文件，走完整管线输出到 `about/index.html` |
| `about.title` | 字符串 | 仅 v2，`[about]` 表内可选且非空，用于导航与回退标题，默认按站点语言显示“关于 / About / について” |
| `[[nav]]` | 表数组 | 仅 v2，默认空（自动生成站点导航）。每项必填非空 `label` 与 `href`（站内相对路径、`#锚点` 或 `https://`、`http://`、`mailto:`） |
| `[[books]]` | 表数组 | 仅 v2 站点，默认 `[]`。每本书一项，按登记顺序展示 |
| `books.id` | ID 字符串 | 必填，与该书的 `book.id` 一致 |
| `books.path` | 路径字符串 | 必填，指向书籍清单，如 `books/algebra/book.toml` |
| `blog.path` | 路径字符串 | v2 的 `[blog]` 表内必填。站点省略该表表示不注册博客，独立博客省略时读取 `blog.toml` |

ID 以小写英文字母开头，只含小写英文字母、数字、下划线和连字符。`auto-` 为保留前缀。书和文章的作品 ID 在站点内唯一，结构与对象 ID 在作品内唯一。建议用 `ch-`、`sec-`、`eq-` 等前缀方便查找。

路径用 `/` 分隔。清单中的文件相对所属清单，正文图片和引入文件相对当前源文件。配置路径不能含 `.`、`..` 路径段、反斜杠、设备名或符号链接。`notebook.python` 可用绝对路径。输出目录不得覆盖源文件、配置、声明的输入或 `.texel`。

## 覆盖顺序

1. 先应用内置默认值与根 `texel.toml`。
2. v2 书可在 `book.toml` **顶层**写 `[math]`、`[theme]`、`[table]`、`[bibliography]`、`[numbering]`。文章在相应的 `[[articles]]` 下使用 `[articles.math]`、`[articles.theme]`、`[articles.table]`、`[articles.bibliography]`。没有文章级 `numbering` 表。
3. 作品覆盖同名表的直接字段。嵌套的 `macros` 和 `counters` 表或 `sources` 数组一旦指定，会替换项目提供的对应字段。缺省的计数器仍按内置规则补齐。
4. 最后应用 `--renderer`、`--math-mode`、`--theme` 和 v2 的 `--output`。Notebook 执行策略、图谱和自定义环境都在项目根设置。

## 数学、主题、文献与图谱

| 字段 | 类型 | 默认值、取值与用途 |
|---|---|---|
| `math.renderer` | 字符串 | `mathjax`，也可选 `katex` |
| `math.mode` | 字符串 | `dynamic` 在浏览器从 CDN 加载引擎。`static` 在构建时预排版，离线阅读选静态 MathJax |
| `math.font` | 字符串 | MathJax 字体，v1 默认 `tex`，v2 默认 `newcm`。KaTeX 使用自身字体 |
| `math.strict` | 布尔 | `true`，控制 KaTeX 的严格检查，不保证 `check` 能发现所有排版错误 |
| `math.macros` | 字符串表 | 默认空。键仅含 ASCII 字母，不写反斜杠，值为 TeX 展开内容 |
| `theme.name` | 字符串 | `default`（唯一内置默认主题，内置浅/深切换与无衬线/衬线字体切换） |
| `table.style` | 字符串 | `three-line`（默认，学术三线表），可选 `normal`（带完整单元格边框与表头底色的普通表格）；单表可在 `::: table` 用 `style` 属性覆写 |
| `bibliography.sources` | 路径字符串数组 | `[]`，列出 `.bib` 文件 |
| `bibliography.style` | 字符串 | 默认 `gb-t-7714-2015-numeric`，可选 `apa`、`ieee` 或本地独立 `.csl` 路径 |
| `bibliography.scope` | 字符串 | 默认 `book`，全书统一。`chapter` 分章处理文献 |
| `graph.max_local_nodes` | 正整数 | 300，局部图节点上限 |

```toml
[math.macros]
RR = "\\mathbb{R}"
```

[数学渲染依赖表](07-output-themes.md#数学渲染)列出了四种组合对 Node.js 和浏览器网络的要求。

## 编号与计数器

| 字段 | 类型 | 默认值、取值与用途 |
|---|---|---|
| `numbering.part` | 字符串 | `roman` 显示 I、II，`arabic` 显示 1、2 |
| `numbering.chapter` | 字符串 | 仅 `global`，跨 Part 连续编号 |
| `numbering.counters` | 名称到表的映射 | 按计数器名称替换下表的内置定义，也能新增计数器 |
| `scope` | 字符串 | 每个自定义或覆盖的计数器必填。`book`、`part`、`chapter`、`section` 分别按书、部、章、节重置 |
| `format` | 字符串 | 必填。始终包含 `{n}`。按部还需 `{part}`，按章还需 `{chapter}`，按节还需 `{chapter}` 和 `{section}` |
| `members` | 字符串数组 | 必填，列出全部共享计数的成员，不能为空，同一成员只能属于一个计数器 |

| 内置计数器 | scope | format | members |
|---|---|---|---|
| theorem | section | `{chapter}.{section}.{n}` | definition、theorem、lemma、corollary、proposition、axiom、conjecture、property、identity |
| equation | chapter | `{chapter}.{n}` | equation |
| figure | chapter | `{chapter}.{n}` | figure、figure-group |
| table | chapter | `{chapter}.{n}` | table |
| example | section | `{chapter}.{section}.{n}` | example、counterexample |
| exercise | section | `{chapter}.{section}.{n}` | exercise |
| algorithm | chapter | `{chapter}.{n}` | algorithm |

## 公式编号实测

从仓库根运行以下命令，打开 `tests/m13/fixtures/equations/dist/html/index.html`。依次查看[第一章](../../tests/m13/fixtures/equations/sums.md)的两节和[第二章](../../tests/m13/fixtures/equations/products.md)的跨章引用。两段覆盖配置任选一段加到示例的 `texel.toml` 末尾，重新构建。

```sh
texel build --project tests/m13/fixtures/equations
```

| 写法 | 第一章第一节 | 第一章第二节 | 第二章第一节 |
|---|---|---|---|
| 默认按章 | 1.1、无编号、1.2 | 1.3 | 2.1 |
| 按节重置 | 1.1.1、无编号、1.1.2 | 1.2.1 | 2.1.1 |
| 自定义格式 | E1-1、无编号、E1-2 | E1-3 | E2-1 |

### 按节重置

```toml
[numbering.counters.equation]
scope = "section"
format = "{chapter}.{section}.{n}"
members = ["equation"]
```

### 自定义格式

```toml
[numbering.counters.equation]
scope = "chapter"
format = "E{chapter}-{n}"
members = ["equation"]
```

`@eq-last` 的显示随配置更新为“公式 (E1-3)”，链接仍指向 `ch-sums.html#eq-last`。外层括号由渲染器添加。漏掉必需占位符或重复登记成员会触发 `E0301`。

### 只关掉一条公式的编号

```markdown
$$
2 + 3 = 5
$$ {#eq-skip numbered=false}
```

未编号公式不消耗序号，显式 ID 仍保留。行内公式不编号。当前不能通过该表给 `aligned` 的每行独立编号、指定任意起始值或为单条公式手填编号。文章显示简单序号，附录显示 A.1 等，书籍正文的格式示例不控制这两种显示形式。

## Notebook

`[notebook]` 各字段均为可选项。以下布尔值是单元格默认值，单元格元数据可覆盖它们，开头的 `#|` 指令优先级最高。即使 `eval = true`，仍需作者[审阅、信任并指定执行](04-notebooks.md)。

| 字段 | 类型 | 默认值与用途 |
|---|---|---|
| `python` | 字符串 | `python`，非空，启动 worker 的解释器命令或路径 |
| `kernel_name` | 字符串 | `python3`，内核名称，仅含 ASCII 字母、数字、点、下划线和连字符 |
| `timeout_sec` | 正整数 | 120，单元格超时秒数 |
| `total_timeout_sec` | 正整数 | 600，整份 Notebook 超时秒数 |
| `echo` | 布尔 | `true`，显示代码 |
| `output` | 布尔 | `true`，显示输出 |
| `eval` | 布尔 | `true`，执行模式下运行代码单元格 |
| `warning` | 布尔 | `true`，显示警告 |
| `cache` | 布尔 | `true`，允许复用执行结果 |
| `inputs` | 路径字符串数组 | `[]`，相对项目根，文件内容变化使执行缓存失效 |

## 自定义环境

根清单的 `[environments.名称]` 默认不存在。名称以小写英文字母开头，仅含小写英文字母、数字和连字符，不能与内置环境或容器重名。

| 字段 | 类型 | 必填性、默认值与用途 |
|---|---|---|
| `title` | 字符串 | 必填，非空，显示名称 |
| `numbered` | 布尔 | 指定计数器或列入成员时默认开启，否则关闭 |
| `counter` | 字符串 | 默认无，引用已存在的计数器。显式开启编号时须指定它或加入某个 `members` |
| `style` | 字符串 | 默认环境名，CSS 类名沿用环境名的字符规则 |
| `attributes` | 名称到表的映射 | 默认空。属性名还可含下划线，不与内置属性重名 |
| `attributes.名称.type` | 字符串 | 声明属性时必填，`string`、`int` 或 `bool` |
| `attributes.名称.required` | 布尔 | `false`，设为 `true` 时每个该环境实例必须填写 |

```toml
[environments.technique]
title = "方法"
counter = "theorem"

[environments.technique.attributes.difficulty]
type = "string"
required = false
```

使用 `::: technique {#tech-limit difficulty="基础"}` 开始环境，以独占一行的 `:::` 结束。

## 书籍清单 book.toml

v1 要求 `schema_version = 1` 和非空的 `[[parts]]` → `[[parts.chapters]]` → `[[parts.chapters.sections]]`，书名取 `project.title`。每一级必须有子项直到节。节文件可写一个与节名匹配的 H1。

v2 要求 `schema_version = 2` 与 `[book]`。下表的作品信息只适用于 v2。没有任何章时可以发布空书。顶层 `[[chapters]]` 与 `[[parts]]` 二选一，附录独立声明。

| 字段 | 类型 | 必填性、默认值与用途 |
|---|---|---|
| `book.id` | ID 字符串 | 必填，跨作品引用前缀 |
| `book.title` | 字符串 | 必填，非空，书名 |
| `book.subtitle` | 字符串 | 默认无副标题 |
| `book.description` | 字符串 | 默认无简介 |
| `book.authors` | 字符串数组 | `[]`，作者顺序按数组 |
| `book.date` | 字符串 | 默认无，首版日期，写成 `"2026-09-01"` |
| `book.updated` | 字符串 | 默认无，最近更新日期，格式同上，不得早于 `book.date` |
| `book.cover` | 路径字符串 | 默认无封面，相对本清单 |
| `parts` | 表数组 | v1 必填，v2 默认 `[]`。顺序为分部顺序 |
| `chapters` | 表数组 | 分部下必填，v2 可由分部 `source` 代替。v2 无分部时写在顶层，默认 `[]` |
| `sections` | 表数组 | 章下必填，v2 可由章 `source` 代替 |
| `appendices` | 表数组 | 仅 v2 顶层，默认 `[]`，按顺序标作 A、B 等 |
| 各结构表的 `id`、`title` | ID 字符串、非空字符串 | 每部、章、节、附录均必填，标识与目录标题 |
| 部或章的 `source` | 路径字符串 | 仅 v2，代替子表时必填，指向 `.md`。部文件引入章，章文件以 H1 开头 |
| 节或附录的 `source` | 路径字符串 | 必填，`.md` 或 `.ipynb`。v2 正文独立节文件以 H2 开始，Notebook 由节表提供标题 |

v2 不接受 `book.layout` 或单数 `book.author`。部 ID 保留 `part-texel-body`、`part-texel-post` 和 `part-texel-appendices`。多处出现的结构标题和 ID 必须一致。

## 博客清单 blog.toml

仅 v2。顶层 `schema_version = 2` 必填。以下为 [博客清单示例](../../examples/site/blog/blog.toml) 的字段。

| 字段 | 类型 | 必填性、默认值与用途 |
|---|---|---|
| `blog.title` | 字符串 | 必填，博客标题 |
| `blog.collection` | 布尔 | `false`，独立根仅有一篇时直接显示正文。设为 `true` 始终显示列表 |
| `[[articles]]` | 表数组 | 默认 `[]`，每篇一项，以下字段写在该项下 |
| `id` | ID 字符串 | 必填，作品标识 |
| `title` | 字符串 | 必填，非空，文章标题 |
| `source` | 路径字符串 | 必填，`.md` 或 `.ipynb`，相对博客清单 |
| `date` | 字符串 | 默认无，写成 `"2026-12-13"`。有日期的按日期倒序，同日按清单顺序，无日期置后 |
| `updated` | 字符串 | 默认无，最近更新日期，格式同上，不得早于 `date` |
| `author` | 字符串 | 默认无单独作者，同时提供时追加到 `authors` 后 |
| `authors` | 字符串数组 | `[]`，多位作者 |
| `summary` | 字符串 | 默认无摘要 |
| `tags` | 字符串数组 | `[]`，标签 |
| `cover` | 路径字符串 | 默认无封面，相对博客清单 |

作品层可覆盖的表及优先级见[覆盖顺序](#覆盖顺序)。
