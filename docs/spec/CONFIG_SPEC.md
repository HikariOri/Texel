# Configuration v1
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
mode = "dynamic"            # dynamic（默认，浏览器离线渲染）| static（构建期预编译）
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
name = "default"            # default | github | newsprint | night | pixyll | whitey
[graph]
max_local_nodes = 300
```
bibliography.sources 默认 []，style 默认内置 numeric 样式（必须经许可、CSL golden 验证）；指定 style 必须存在。输出默认 dist/html 且不能与 source 重叠。counter 配置逐 counter 覆盖默认（完整 members）；编号格式/作用域见 NUMBERING。math.macros keys 不带反斜杠，adapter 添加；strict=true 不支持的命令在渲染时诊断，不默默修改 TeX。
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

schema_version=2 的 [project].kind 取 project/book/blog，title 必填。独立根使用同级 book.toml 或 blog.toml，网站通过 [[books]] 的 id、path 及 [blog].path 注册。清单内资源相对清单，图片正文路径仍相对源。[[parts]] 与 [[chapters]] 互斥，[[appendices]] 使用 Section 字段。文章为 [[articles]]，单篇根默认直接发布正文，blog.collection=true 强制列表。v2 默认 theme.name=default（academic 为兼容别名）、math.font=newcm，tex 可选。项目→作品→CLI 覆盖，根独占输出和 Notebook 策略。字段示例见手册。

[使用示例](../manual/09-publication.md)

## M11　按章布局

v2 的 `[book].layout` 可取 `"section"`（默认）或 `"chapter"`。仅后者改变正文。每个 `[[chapters]]` 或 `[[parts.chapters]]` 仍要求唯一 id 和非空 title，另选以下一种输入。

| 输入 | 字段 | 标题来源 |
|---|---|---|
| 单文件章 | 章表的 `source` | 章名与首个 H1 一致，节名取顶层 H2 |
| 多文件章 | 非空 `sections` 数组，每节有 id、title、source | 章名取章表，节名与各文件首个 H2 一致 |

章内两种输入互斥，书内可混用。正文 source 只接受 `.md`，路径相对书籍清单，复用根边界、重名及输出冲突校验。错误报 E0002。附录仍使用原 Section 配置，文章及 v1 行为不变。[完整示例](../manual/09-publication.md#一章一页)
