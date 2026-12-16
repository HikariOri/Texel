# 清单配置

[逐字段参考](../manual/02-project.md) · [命令选项](../manual/06-cli.md)

## v1
阶段合同：M5 已完整接通多 Part/Chapter、Markdown/Notebook（`.ipynb`）源、`[numbering]`、`[bibliography]`、`[notebook]`、`[graph]`、`[environments]` 与 `math.renderer = "katex" | "mathjax"`；自定义主题仍报 E0001，未知键报 E0002。路径使用相对 POSIX 路径（`notebook.python` 可为绝对路径），拒绝 `..`、反斜杠、设备名与 symlink/reparse，输出不得覆盖源、配置或 `.texel`。详见 ADR 0007–0011。
TOML UTF-8，根 texel.toml + book.toml，schema_version=1。未知键默认 error（扩展命名空间除外）；不存在必填项 error。优先级内置 defaults→project→CLI override；Notebook cell 另见 NOTEBOOK。所有路径相对配置根（图片相对源文件），禁止绝对或越界路径，Python interpreter 可用绝对路径。ID 跨结构和对象全局唯一；一个 source 只属于一个 section；空 Part/Chapter error。书籍顺序为数组顺序。
## texel.toml
```toml
schema_version = 1
[project]
title = "Mathematics"
language = "zh-CN"
output = "dist/html"
[math]
renderer = "mathjax"
mode = "dynamic"            # dynamic（默认，浏览器通过 CDN 加载公式资源）| static（构建期预编译）
strict = true
[math.macros]
RR = "\\mathbb{R}"
[numbering]
part = "roman"
chapter = "global"
[numbering.counters.theorem]
scope = "section"
format = "{chapter}.{section}.{n}"
members = ["definition","theorem","lemma","corollary","proposition","axiom","conjecture","property","identity"]
[bibliography]
sources = ["references.bib"]
style = "styles/gb-t-7714-2015-numeric.csl"
scope = "book"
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
inputs = []
[theme]
name = "default"            # 唯一内置主题（ADR 0046）
[table]
style = "three-line"        # three-line（默认，学术三线表）| normal（普通边框表格，ADR 0048）
[graph]
max_local_nodes = 300
```
bibliography.sources 默认 []，style 默认内置 numeric 样式（必须经许可、CSL golden 验证）；指定 style 必须存在。输出默认 dist/html 且不能与 source 重叠。counter 配置逐 counter 覆盖默认（完整 members）；编号格式/作用域见 NUMBERING。math.macros keys 不带反斜杠，adapter 添加；strict 控制 KaTeX 的严格检查。动态公式在浏览器中排版，静态公式由本地 Node worker 预编译。静态 KaTeX 仍需要 CDN 上的 CSS、字体与复制脚本。静态 MathJax 以内联 SVG 支持离线阅读。
## book.toml
```toml
schema_version = 1
[[parts]]
id = "part-calculus"
title = "微积分"
[[parts.chapters]]
id = "ch-limits"
title = "极限"
[[parts.chapters.sections]]
id = "sec-limit"
title = "连续"
source = "notes/limit.md"
[[parts.chapters]]
id = "ch-integral"
title = "积分"
[[parts.chapters.sections]]
id = "sec-integral"
title = "积分基本定理"
source = "notes/integral.ipynb"
```
之前讨论过 chapters.sections 字符串数组，这里改为显式 section 对象（避免路径派生 ID）。MVP 不自动扫描目录；init 生成模板；未来导入文件夹生成配置需用户确认。TOC global index 包含全部层级，part 页面仅所属章节，chapter 页面仅所属 sections；当前 section H2–H6 另生成页面 outline。书名仅 project.title。

## M7–M10 多作品出版

schema_version=2 的 [project].kind 取 project/book/blog，title 必填。独立根使用同级 book.toml 或 blog.toml，网站通过 [[books]] 的 id、path 及 [blog].path 注册。清单内资源相对清单，图片正文路径仍相对源。[[parts]] 与 [[chapters]] 互斥，[[appendices]] 使用 Section 字段。文章为 [[articles]]，单篇根默认直接发布正文，blog.collection=true 强制列表。v2 默认 theme.name=default（唯一内置默认主题，见 ADR 0046）、math.font=newcm，tex 可选。项目→作品→CLI 覆盖。作品级 math、theme、table、bibliography 和书籍的 numbering 覆盖各表直接字段，macros、counters 各自整体替换同名字段，再应用内置计数器默认值。作品不得设置输出或 Notebook 策略。

v2 根清单可选 `[appearance]`、`[profile]`、`[about]`、`[[nav]]` 与 `[footer]`。`[profile]` 需非空 `name`，可选 `bio`、`avatar` 和 `[[profile.links]]`（非空 `label`，`url` 仅限 `https://`、`http://`、`mailto:`），只用于站点与博客，`kind = "book"` 报 E0002。`[about]` 指定项目根内相对 `.md` 文件 `path`（与可选 `title`），同样只用于站点与博客，走完整编译管线输出至 `about/index.html`。`[[nav]]` 允许自定义顶栏链接（非空 `label` 与站内相对路径、`#anchor` 或 `https://`/`http://`/`mailto:` 的 `href`）。`[footer]` 需非空 `text`，以纯文本输出在全部 v2 页面。`[book]` 与 `[[articles]]` 均可选 `date`、`updated`（格式 `YYYY-MM-DD`，`updated` 不得早于 `date`）；`[book]`、`[[chapters]]` / `[[parts.chapters]]` 与 `[[articles]]` 均可选 `tags`（字符串数组，禁止空白项，按声明顺序去重）。多作品/集合站点自动生成 `books/index.html`、`blog/index.html`、`blog/archives/index.html` 与全站统一 `tags/index.html`（聚合书籍、单章与文章；独立书有标签时生成 `tags.html`），文章自动计算中英混排字数与预计阅读时间。见 [ADR 0031](../adr/0031-work-metadata-profile.md) 与 [ADR 0047](../adr/0047-personal-site-pages.md)。

[使用示例](../manual/09-publication.md)

## 未知键提示

编译器在清单加载失败时按原始表定位未知键。首选原文中最早的未知键，范围包括键名自身的引号。候选限于当前表允许且尚未填写的字段，忽略 ASCII 大小写后按编辑距离比较。长度不超过 3 的键至多允许一次编辑，其余至多两次。相同最短距离或无近似字段时仅提示检查表归属或删除未知键。宏名、自定义环境名、属性名与计数器名由作者定义。提示不输出配置值，不修改文件。详见[诊断明细](COMPILER_SPEC.md#m20-诊断明细)。

## v2 书籍正文

正文统一按章输出，`[book]` 不接受 `layout`。Part、章、节表都要求有效且唯一的 `id` 和非空 `title`。每个父项独立选择子项的来源。两种声明同时出现或均缺失时报告 E0002。

| 父项 | 清单编排 | Markdown 编排 |
|---|---|---|
| `[[parts]]` | 非空 `chapters` 数组 | `source` 指向引入各章的目录文件 |
| `[[chapters]]` 或 `[[parts.chapters]]` | 非空 `sections` 数组 | `source` 指向以 H1 开始的章文件 |

表中的 `source` 相对书籍清单。Part 与章只接受 `.md`，节表允许 `.md` 或 `.ipynb`。Markdown 节文件以 H2 开始，Notebook 的节标题取自清单。附录、文章与 v1 项目使用各自原有规则。标题校验与引入见[语言规范](LANGUAGE_SPEC.md#分层引入)，两种顺序声明见[同书对照](../manual/09-publication.md#用-markdown-引入章和节)。
