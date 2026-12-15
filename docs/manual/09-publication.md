# 项目、书籍与博客

**简体中文** · [English](en/09-publication.md) · [日本語](ja/09-publication.md)

## 建站

以下命令使用 v2，创建后在站点根目录操作。也可给 add、check、build、watch、serve 传 `--project PATH`。

```sh
texel create library --project --language zh-CN --title "数学札记"
cd library
texel add book algebra --title "线性代数"
texel add chapter matrices --book algebra --title "矩阵"
texel add section spectral --book algebra --chapter matrices --title "谱定理"
texel add appendix glossary --book algebra --title "术语对照"
texel add blog svd --title "理解奇异值分解"
texel add blog geometry --title "矩阵的几何意义"
texel check
texel build
texel serve --watch
```

书籍若需要分部，在添加第一章前先用 `texel add part foundations --book algebra`，然后给每次 add chapter 指定 `--part foundations`。同一本书不能混用两种结构。新部和新章需要继续添加子项才能通过检查。空书可以先发布封面。附录按 A、B、C 排序，可手写索引、术语对照或资料页。

`add section`、`add appendix`、`add blog` 可加 `--notebook`。代码执行依旧需要对项目根相对路径显式 trust 并传 `--execute`。单独导出时，未选中的 Notebook 只读取已保存内容。创建和添加支持 `--dry-run`，遇到已有同路径源文件会停止。完成的示例见 [site](../../examples/site)。

## 无需建站的三种用法

```sh
texel create textbook --book --title "数学分析"
texel add chapter limits --project textbook
texel add section sequences --chapter limits --project textbook
texel create article --blog --id euler
texel create posts --blog --collection
texel add blog first --project posts
```

[完整教材](../../examples/textbook)无需指定 --book。单篇文章写在 index.md，首页直接展示正文，见 [minimal-blog](../../examples/minimal-blog)。向单篇根添加第二篇后，首页自动变成文章列表。`--collection` 创建的集合即使仅有一篇也保留列表。

## 清单与外观

项目直接编辑 texel.toml。以下是完整的站点配置示例。图片是可选项，填写时必须存在。用 create 生成的内联表和方括号表等价，替换原表即可，避免重复定义。

```toml
schema_version = 2

[project]
kind = "project"
title = "数学札记"
description = "线性代数与分析"
language = "zh-CN"
output = "dist/html"

[appearance]
favicon = "assets/favicon.svg"
logo = "assets/logo.svg"
banner = "assets/banner.webp"

[profile]
name = "林知"
bio = "整理线性代数读书笔记"
avatar = "assets/avatar.svg"

[[profile.links]]
label = "GitHub"
url = "https://github.com/example"

[footer]
text = "© 2026 林知 · CC BY 4.0"

[[books]]
id = "algebra"
path = "books/algebra/book.toml"

[blog]
path = "blog/blog.toml"

[theme]
name = "default"

[math]
renderer = "mathjax"
font = "newcm"
mode = "dynamic"
```

书籍在 [book.toml](../../examples/site/books/algebra/book.toml) 的 [book] 下设置 id、title，可添加 subtitle、authors 数组、date（首版）、updated（最近更新，不得早于 date）、tags、description 和 cover；各章（`[[chapters]]` 或 `[[parts.chapters]]`）也可单独设置 `tags` 数组。文章在 [blog.toml](../../examples/site/blog/blog.toml) 的每个 [[articles]] 中设置 id、title、source，可添加 author 或 authors、date、updated（最近更新，不得早于 date）、tags、summary 和 cover。日期都写成引号包围的 YYYY-MM-DD，标签不可为空白且自动去重。文章按日期倒序，同日按清单顺序，无日期在最后。

书籍列表页（`books/index.html`）、博客列表页（`blog/index.html`）与作品页显示同一组信息：副标题；作者、日期和“更新于”日期合为一行；标签；简介或摘要；书籍单章的独立标签显示在章页标题下方；文章另由编译器自动计算字数与预计阅读时间。未填写的字段不占位。首页（`index.html`）保持为纯粹个人主页，展示站点标题、简介、`[profile]` 站长信息（姓名、介绍、头像和外部链接，只用于站点和博客）以及直达各专栏的精简入口，不将书籍与文章列表混排在首页。`[about]` 可编译独立关于页 `about/index.html`（完整支持公式、Callout 与跨作品引用）；多作品站点自动生成独立 `books/index.html`、`blog/index.html`、`blog/archives/index.html` 与全站统一 `tags/index.html`（聚合书籍、单章与文章；独立书含标签时自动生成 `tags.html`），顶栏默认智能导航也可通过 `[[nav]]` 自定义。`[footer]` 的文字出现在每个页面底部，独立书也可使用。字段约束见[配置参考](02-project.md#根配置-texeltoml)。

作品本地源、封面、文献路径相对其清单。项目公共文献在根 [bibliography] 设置，书籍可用 [bibliography] 覆盖，文章可用 [articles.bibliography] 覆盖。在每个作品中独立计算文献编号，正文仍用 `[@key]`。主题、数学设置可在书籍和单篇文章下覆盖，最后应用 CLI 参数。默认主题为唯一内置主题 `default`（支持浅/深切换与无衬线/衬线字体切换）。MathJax 可用 newcm 或 tex，KaTeX 字体不变。动态公式和静态 KaTeX 需要浏览器访问锁定 CDN，详见[渲染依赖](07-output-themes.md#数学渲染)。离线数学阅读使用已备好 Node 和依赖的环境运行 `texel build --renderer mathjax --math-mode static`。

## 一章一页

v2 书籍正文每章生成一页，左侧可折叠目录树列出全书章节、当前章各节与本章参考文献，正文开头不再重复插入内联目录。全书和各 Part 的目录都可以直接跳到节。可以用一个文件写完一章，也可以将各节拆开，用 TOML 或 Markdown 排列顺序。

### 用一个 Markdown 文件写整章

在章表中填写 `source`，路径相对 `book.toml`。下面是一份无 Part 的完整书籍清单。

```toml
schema_version = 2
[book]
id = "calculus"
title = "微积分"

[[chapters]]
id = "ch-limits"
title = "极限"
source = "limits.md"
```

`limits.md` 的第一个块必须是与章名一致的 H1。开头可以有导言。每个 H2 开启一节，H3 开启节内小标题。

```markdown
# 极限

先看函数在某一点附近的变化。

## 函数极限 {#sec-limit}

下一节介绍 @sec-continuity。

## 连续性 {#sec-continuity}

### 在一点连续
```

显式 ID 能让引用在重排后仍指向同一节。省略时，第一节自动使用 `sec-ch-limits-1`，后续按顺序递增。

### 用多个节文件组成一章

保留上面的书籍和章表，去掉 `source = "limits.md"`，在章表后添加以下两节。

```toml
[[chapters.sections]]
id = "sec-limit"
title = "函数极限"
source = "limit.md"

[[chapters.sections]]
id = "sec-continuity"
title = "连续性"
source = "continuity.md"
```

章标题来自清单。两个文件分别以 `## 函数极限` 和 `## 连续性` 开始，每个文件只写一节。节 ID 已在清单中声明，可以省略 Markdown 中的 ID。若重复声明，两处必须一致。用 `texel add section` 添加节会自动写入 H2。单文件章请直接在原稿中增加 H2。

Notebook 也可以作为 TOML 中的一节。把节的 `source` 指向 `.ipynb`，编译器用节表的 `title` 生成 H2。Markdown 单元格里从 H3 开始写小标题。仅阅读已保存的输出无需执行。

### 用 Markdown 引入章和节

以[分析入门](../../tests/m12/fixtures/include/book.toml)为例，基础部分先讲极限，再讲连续性。极限一章又分数列极限和函数极限两节。**每一级只在一处维护顺序**。经常调整章序时，用 Markdown 写目录就能直接移动整行。需要集中查看标题、ID 或混入 Notebook 时，建议用 TOML 列出子项。

在 `book.toml` 里给 Part 指定目录文件。

```toml
[[parts]]
id = "part-basic"
title = "基础"
source = "basic/index.md"
```

在 [basic/index.md](../../tests/m12/fixtures/include/basic/index.md) 里按顺序引入两章。第一行的 Part 标题可以省略，写了就要和清单一致。

```markdown
# 基础

\include{limits/index.md}
\include{continuity.md}
```

在 [basic/limits/index.md](../../tests/m12/fixtures/include/basic/limits/index.md) 的 H1 和导言之后引入两节。每条指令顶格独占一行，路径相对**写指令的文件**。因此下面的 `sequence.md` 指的是 `basic/limits/sequence.md`。

```markdown
# 极限 {#ch-limits}

这一章从数列开始。

\include{sequence.md}
\include{function.md}
```

[数列极限](../../tests/m12/fixtures/include/basic/limits/sequence.md)以 `## 数列极限 {#sec-sequence}` 开头。另一章[连续性](../../tests/m12/fixtures/include/basic/continuity.md)直接在章文件里写 H2。一个章内不能同时使用两种写法。

如果希望用 TOML 排列同一本书的章序，把上面的 Part 表替换成下面三张表。章文件及其内部的引入指令保持不变。

```toml
[[parts]]
id = "part-basic"
title = "基础"

[[parts.chapters]]
id = "ch-limits"
title = "极限"
source = "basic/limits/index.md"

[[parts.chapters]]
id = "ch-continuity"
title = "连续性"
source = "basic/continuity.md"
```

交换两条引入指令或两张章表，目录、编号和引用会一起更新。建议给会被引用的章和节写明 ID。示例中的第一章若省略 ID，编译器会按位置生成 `ch-part-basic-1`，重排后该 ID 就属于新的第一章。

`\include` 只接受项目内的 `.md`，路径用 `/` 分隔，不能含 `..`。节文件不能再引入文件。遇到 `E0106` 时先检查报错行的路径和层级，再检查文件是否已被其他指令引入。`texel add` 只向由清单管理的父项添加子项，Markdown 目录请直接编辑。

```sh
texel check --project tests/m12/fixtures/include
texel build --project tests/m12/fixtures/include
```

### 试读和迁移

在仓库根目录可直接编译[同时使用两种写法的示例](../../tests/m11/fixtures/chapters/book.toml)。有 Part 时使用 `[[parts.chapters]]` 和 `[[parts.chapters.sections]]`。

```sh
texel check --project tests/m11/fixtures/chapters
texel build --project tests/m11/fixtures/chapters
```

从 `dist/html/index.html` 进入。原来的 `pages/sec-limit.html` 现在对应 `chapters/ch-limits.html#sec-limit`。编译器会更新语义引用，手写链接和外部书签需要自行迁移。遇到 `E0105` 时对照错误中的 Markdown 行号和清单位置，检查标题文字、ID 和层级。

升级已有 v2 书稿时，删除 `[book]` 中的 `layout`。独立节文件的 H1 改成 H2，后续标题相应降一级，检查是否超过 H6。Notebook 节去掉与清单重复的标题。附录和博客沿用各自的规则。

## 交叉引用与导出

本作品内写 `@thm-spectral`。其他作品的对象写 `@ref(algebra::thm-spectral)` 或 `@refs(algebra::thm-spectral, svd::eq-svd)`。冒号前是清单中的作品 ID。书和文章共用作品 ID 空间，作品内对象可与另一本书重名。

| 命令 | 默认输出 |
|---|---|
| texel build | dist/html |
| texel build --book algebra | dist/books/algebra |
| texel build --blog svd | dist/articles/svd |
| texel build --blog geometry --blog svd | dist/blog |
| texel build --all-blogs | dist/blog |

check、watch、serve 支持同样的选择参数。一次选择一本书或一组文章。多次导出不同集合会复用 dist/blog，可用 `--output dist/selected` 分开。输出必须在项目内。发布时复制整个所选目录。

**隐私提示**　选择性编译仍会解析所有登记作品并验证引用。未收录的目标不生成页面，也不进入搜索列表，但其出处、富文本摘要、公式和预览所需图片会随产物分发。可悬浮、聚焦或触碰虚线引用查看原因。目标不存在时修复 E0201 后再发布。

## 从 v1 升级

原有 texel init 和 v1 双清单继续工作。迁移时先备份，手动将两份清单的 schema_version 改为 2，在 texel.toml 的 [project] 增加 kind = "book"，在 book.toml 增加 [book]、id 和 title。保留原有 [[parts]] 层级和相对路径，按[一章一页](#一章一页)的规则调整节标题。要保持原样式，显式指定 theme.name = "default" 和 math.font = "tex"。运行 texel check 后再 build。要加入网站，将书稿连同资源放在 books/作品ID 下，在站点注册 book.toml，并将信任和输出配置放在站点根。
