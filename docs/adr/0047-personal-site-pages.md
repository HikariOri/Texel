# ADR 0047：个人网站形态补齐——关于页、文章更新日期、阅读统计、聚合页与可配置导航（M32b）

- 状态：已采纳（2026-12-15）
- 关联待办：`27`（强化个人网站形态）
- 前置里程碑：[M32a / ADR 0046](0046-flagship-default-theme.md)（唯一默认旗舰主题与三壳层布局）

## 背景

M32a 已将默认主题统一为「学术个人主页（扁平通透）+ 博客文章（NexT 双栏卡片）+ 书籍阅读（mdBook 目录树）」三壳层体系。为让多作品或博客集合站点具备完整的个人网站体验，本阶段补齐以下站点级能力：独立关于页、博客文章更新日期、编译期字数与预计阅读时间、独立书架/博客/归档/标签聚合页，以及智能与可配置顶栏导航。

## 决策

### 1. `[about]` 独立关于页（`about/index.html`）
- 在 v2 根清单 `texel.toml` 新增可选 `[about]` 表（仅支持 `kind = "project"` 与 `kind = "blog"`；`kind = "book"` 报 `E0002`）：
  ```toml
  [about]
  path = "about.md"
  title = "关于" # 可选，省略时按站点语言默认“关于 / About / について”
  ```
- `about.path` 必须为项目根内合法相对 POSIX `.md` 路径，不得与输出目录或其他源文件重叠。
- 关于页复用完整 Texel 编译管线（作为内部合成单页作品 `texel-about`，`prefix = "about/"`），支持公式（含静态预编译）、Callout、跨作品 `@ref(work::id)`、悬停预览、反向链接、文献与图片灯箱；在 `body.tx-shell-home` 扁平个人页面壳层下渲染至 `about/index.html`。
- 跨作品相对链接前缀按作品目录深度计算（`"../".repeat(prefix.matches('/').count())`），保证 1 级目录 `about/` 与 2 级目录 `books/<id>/`、`articles/<id>/` 双向互链准确无误。
- 选择性发布（`--book` / `--blog` / `--all-blogs`）默认不包含站点级 `about/index.html`，全量站点构建时自动生成。

### 2. 博客文章 `updated` 更新日期
- `blog.toml` 的 `[[articles]]` 新增可选字段 `updated = "YYYY-MM-DD"`，复用书籍的严格日历日期校验，且不得早于 `date`（否则报 `E0002`）。
- 在博客列表页、归档页、标签页与文章正文头部统一展示。

### 3. 编译期字数与预计阅读时间
- 编译器对文章 IR 确定性统计正文字数（CJK 字符逐字计 1，连续非 CJK 字母数字串计 1 词，行内公式计 1 词、行间公式计 4 词，覆盖段落、标题、列表、引用、环境、Callout、表格与图注，不受 LaTeX 宏长度干扰）。
- 预计阅读时间按 `ceil(cjk / 300 + latin / 200)` 向上取整（非空正文至少 1 分钟）。
- 输出使用独立语义元素 `<p class="tx-reading-stats">`，与作者/日期 `.tx-meta` 解耦，保持既有无元信息文章测试契约不变，并按中/日/英三语展示。

### 4. 首页与独立站内聚合页分离（多作品/集合站点 `landing == true` 时生成）
- `index.html`（纯粹个人主页，`tx-shell-home`）：仅展示可选横幅、站点标题与简介、`[profile]` 站长信息及精简的专栏入口卡片（直达书籍、文章、关于与图谱），不将书籍列表与文章列表混排在首页。
- `books/index.html`（存在书籍时）：独立书架页（`tx-shell-home`），展示全部书籍封面、副标题、作者、日期、标签与简介。
- `blog/index.html`（存在博客文章时）：独立博客文章流（NexT 双栏卡片 `tx-shell-post`），按发布日期倒序（同日或无日期保持声明顺序），左侧为吸顶站长概览、统计与归档/标签入口。
- `blog/archives/index.html`（存在博客文章时）：按年份倒序分组的时间线归档页（等宽 `MM-DD` 日期列、标题、更新日期、标签；无日期文章置于末尾“未标日期 / Undated”分组）。
- `tags/index.html`（存在博客文章或任一书籍/章节声明 `tags` 时）：全站统一标签页，提供标签总览云（带计数与稳定锚点 `#tag-<slug>`）及按标签字典序分组的条目列表，同时聚合**书籍**（`books/<id>/index.html`）、**书籍单章**（`books/<id>/chapters/<ch>.html`）与**文章**（`articles/<id>/index.html`），并标明类型标签（书籍/章节/文章）。
- 独立书籍（`kind = "book"` 或 `--book` 选择性导出）若书本或章节声明了 `tags`，在书籍根生成 `tags.html`（沿用书籍侧栏壳层），并在书本封面、章页标题下方与侧栏底部提供可点击标签入口。
- 所有聚合页复用站点根 `assets/`，零重复资源、全相对路径、离线可用。

### 5. 全站标签支持（文章、书籍与书籍单章）
- `blog.toml` 的 `[[articles]]`、`book.toml` 的 `[book]` 与 `[[chapters]]` / `[[parts.chapters]]` 均支持可选 `tags = ["..."]`（v1 `book.toml` 声明章节 `tags` 报 `E0002`）。
- 编译器统一对标签去首尾空白、拒绝空白标签（`E0002`）并按声明顺序去重；书籍与章节标签同步计入 `SiteStats.tags` 并写入增量渲染哈希。
- 章页（`chapters/<id>.html`）在章 `<h1>` 下方渲染独立 `.tx-chapter-tags`，链接至站点 `tags/index.html#tag-<slug>`（或独立书 `tags.html#tag-<slug>`）。

### 6. 智能默认导航与可选 `[[nav]]` 自定义导航
- v2 根清单新增可选 `[[nav]]` 数组，每项包含非空 `label` 与安全 `href`（允许站点相对路径、`#anchor` 或 `https://` / `http://` / `mailto:`，拒绝 `javascript:` / `data:` / `..` 越界，报 `E0002`）。
- 未配置 `[[nav]]` 时：首页、各聚合页与关于页采用统一顶栏导航，按实际模块自动显示 `首页 / 书籍 / 文章 / 归档 / 标签 / 关于`（全部指向独立页面）并标亮当前页。
- 配置 `[[nav]]` 后：顶栏按作者声明顺序渲染，站内相对路径自动按当前页面深度重写。
- 同步更新 `ManifestKind` 未知键建议表，支持 `about`、`nav`、`book.tags`、`chapters.tags` 与 `articles.updated` 的拼写提示。

### 7. 书籍章页去重目录
- v2 书籍章阅读页（`chapters/<id>.html`）已提供 mdBook 风格左侧全书与当前章分节目录树（`aside.tx-book-sidebar`），不再在正文开头重复渲染内联 `<nav class="tx-toc tx-chapter-toc">`，并将本章参考文献入口收纳至当前章侧栏分节列表末尾（v1 纯章目录页因无正文仍保留其分节列表）。

## 后果与影响
- `examples/site` 将补充 `about.md`、博客文章 `updated` 日期与第二篇文章，作为完整的个人网站参考示例纳入自动验收。
- 站点聚合页均为纯静态零额外 JS 依赖 HTML，保持字节级确定性与既有增量构建语义。
