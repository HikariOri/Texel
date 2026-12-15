# ADR 0046：唯一默认旗舰主题与三壳层布局（M32a）

- 状态：已采纳（2026-12-15）
- 关联待办：`10`（参考 Hexo NexT 等设计打造首套主题）、`27`（个人网站形态 — 视觉壳层基线），前置拆分为 M32a（视觉系统与三壳层）→ M32b（个人站点页面与元数据）
- 替代与修订：取代 [ADR 0017](0017-typora-builtin-themes.md) 中的旧 Typora 内置主题列表与 [ADR 0023](0023-default-theme-alias.md) 中的 `academic` 兼容别名

## 背景

此前 Texel 沿用了 v1 单栏学术样式及 5 套 Typora 风格主题（`github` / `newsprint` / `night` / `pixyll` / `whitey`），但首页、博客文章与书籍章节共享同一种朴素单栏壳层，既缺少个人网站的结构感与识别度，也没有面向长篇书籍的沉浸式章节侧栏阅读体验。

经与用户对齐参考站点（`davidsunok.github.io`、`theme-next.js.org`、`rust-lang.github.io/mdBook/`）后，决定先打造一套统一、高质量的**唯一内置默认主题**作为基线，待实际使用与打磨后再于待办 `06` 沉淀自定义样式规范，并据此推进其他主题（`09`）。

## 决策

### 1. 收拢为唯一内置默认主题 `default`
- `BUILTIN_THEMES` 收拢为 `&["default"]`；移除 `crates/render-html/src/themes.rs` 与旧主题 `github`、`newsprint`、`night`、`pixyll`、`whitey` 及别名 `academic`。
- 保留 `[theme]` 配置表与 CLI `--theme` 覆盖入口（目前仅接受 `default`，其他值按既有规则报 `E0001` / `E0002` 并提示可选值），为后续 `06`/`09` 多主题扩展留出稳定接口。

### 2. 统一配色与可切换字体体系
- **浅色模式（学术蓝 / 墨蓝）**：扁平页画布 `#ffffff`、博客卡片页画布 `#f5f6f8`、正文 `#181a1f`、次要文字 `#5b6472`、细边框 `#e5e8ee`、主强调色学术蓝 `#1d4ed8`（深墨蓝悬停 `#163b9e`、柔蓝底 `#edf3ff`），配毛玻璃吸顶顶栏。
- **暗黑模式（NexT 纯深炭灰）**：画布 `#16171a`、卡片与侧栏表面 `#1e2024`、提升表面 `#25272d`、细边框 `#2e3138`、正文 `#e5e7eb`、柔墨蓝强调色 `#6ea8fe`，无蓝紫偏色。
- **无衬线 / 衬线字体切换**：顶栏提供 `.tx-font-toggle` 按钮，在 `data-font="sans"`（默认）与 `data-font="serif"` 间切换并持久化至 `localStorage["texel-font"]`；`theme.js` 在 `<head>` 同步恢复主题、字体与书页侧栏状态，避免首屏闪烁。
- 数学环境、Callout、代码块高亮、三线表、灯箱与知识图谱配色统一对齐上述浅色墨蓝与深炭灰 Token。

### 3. 三壳层混合表面布局（同一套视觉语言）
1. **个人首页壳层（`body.tx-shell-home`，参考 `davidsunok.github.io` 扁平通透风）**
   - 毛玻璃吸顶顶栏（站点标识/Logo、分组锚点、图谱、搜索、字体切换、明暗切换）。
   - 若配置了 `[profile]`，以非对称双栏 Hero 呈现（左：名称/简介/外链，右：肖像头像），保留原有 `.tx-profile` / `.tx-profile-name` / `.tx-profile-bio` / `.tx-avatar` / `.tx-links` 语义结构与测试契约。
   - 书籍区与文章区通过留白与 `1px` 细线分区；文章列表采用等宽日期列 + 标题/简介/标签排版；底部简洁页脚附 `Back to top ↑`。
2. **博客文章壳层（`body.tx-shell-post`，参考 `NexT.Gemini` 双栏卡片风）**
   - 柔和浅灰 / 纯深炭灰画布配细边框卡片主体。
   - 左侧吸顶侧栏提供 **目录（TOC）/ 概览（Overview）** 双标签切换：当正文存在大纲时默认显示 `.tx-outline`（带滚动高亮），概览面板展示站长/站点信息与入口（窄屏自动折叠到正文上方）。
   - 保留右下角带**实时滚动百分比（`0%–100%`）的回到顶部按钮**（`.tx-back-to-top`）。
3. **书籍阅读壳层（`body.tx-shell-book`，参考 `mdBook` 沉浸阅读器）**
   - 适用于书籍首页、Part 页、章页、节页与参考文献页：极简毛玻璃顶栏（左侧目录折叠按钮、面包屑/书名、右侧图谱/搜索/字体/明暗工具）。
   - 左侧全高可折叠、可拖动调宽（`210px`–`420px`，持久化至 `texel-sidebar-width` / `texel-sidebar-collapsed`）的章节目录树（`aside.tx-book-sidebar`）：显示编号的 Part 与 Chapter，当前章节自动展开章内小节并以左侧墨蓝竖条标记当前页，底部附参考文献与知识图谱入口；窄屏下以抽屉覆盖层展开。
   - 正文居中单栏（舒适行宽），v2 章节页补齐上一章 / 下一章翻页导航（`.tx-pager`），右下角附滚动百分比回到顶部按钮。
   - 为保证增量构建缓存正确性，`compute_global_render_hash` 升级 schema 版本并纳入书籍目录结构摘要（Part/Chapter/Section 的 ID、标题与编号，不含正文内容），编辑单节正文时仍复用其余未改动页面。

## 后果与影响
- 旧测试与文档中引用 `github`/`newsprint`/`night`/`pixyll`/`whitey`/`academic` 的用例需同步更新为唯一默认主题验收与非法主题拒绝测试。
- 书籍章节页的排版宽度和视觉布局发生预期升级，[tests/browser/publication.spec.js](../../tests/browser/publication.spec.js) 中的旧布局像素对比用例更新为基于新默认主题的章节布局一致性验收。
- 本阶段不引入新的清单字段或新增页面路由；关于页、文章更新日期、字数/阅读时长、独立归档/标签/书架页与可配置导航留待 M32b 在本视觉基线上顺滑接入。
