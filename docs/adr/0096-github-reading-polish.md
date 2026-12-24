# ADR 0096　GitHub 阅读界面精修与 Primer 正文对齐

采纳。在 [ADR 0095](0095-github-reading-views.md) 的基础上，消除博客与书籍阅读页中的视觉重复和样式断层，将所有学术内容块、代码块、Notebook 输出及辅助浮层统一到官方 Primer 视觉体系。

- **博客桌面阅读去重与粘性目录**：在 `>= 1012px` 桌面视口下，右侧 `About` 栏已完整展示分类、系列、标签、作者、日期与阅读量，因此隐藏正文框内重复的 `.tx-post-info`、`.tx-meta-line` 与 `.tx-tag-list`，让首屏直接呈现文章标题、封面与开篇正文；当文章开启 `show_toc` 且存在标题时，客户端将唯一的 `.tx-article-toc` 迁入右侧栏底部的粘性 `.tx-gh-aside-outline` 槽位并与正文滚动联动高亮（`initBookAsideSpy` 同时监听 `.tx-book-aside .tx-outline` 与 `.tx-article-toc`），无 JS 时保留正文内折叠目录。低于 `1012px` 或切换其他主题时自动恢复行内元信息并将 `.tx-article-toc` 归位至正文框内。
- **书籍阅读布局与分页统一**：为 `main.tx-book-main` 补齐 `flex: 1 1 auto; width: 100%`，使书籍首页、分卷页、章节页与参考文献页保持一致的 960px 文档框宽度；修正章节内 `ul.tx-tag-list` 继承 Primer 列表缩进与 `references.html` 标题下方双横线问题；文件树条目改为顶部对齐以适配多行章名；博客文末系列导航、前后篇与书籍章节翻页统一为双列对称 Primer 卡片（`< 544px` 折为单列），`Copy link` 采用 Primer 按钮样式，反链与相关文章移除多余标题下划线。
- **Primer 正文与语义色完整覆盖**：扩展 `primer.mjs`，将 Primer 行内代码规则覆盖至 `.tx-prose :not(pre) > code`（涵盖表格、数学环境、Callout 与脚注），并补充标题内代码、`dl dt`/`dl dd` 及 Primer danger 语义变量；将共享 `--tx-surface`、`--tx-code-bg`、`--tx-border-strong`、`--tx-accent-soft`、`--tx-table-head-bg`、`--tx-shadow-float` 全部映射到 Primer 变量；数学环境按语义映射到 Primer 官方色（accent / done / success / attention / danger / border）；去除代码行号竖线、消除 Notebook 输出内层 `<pre>` 的双层边框，并精修章节编号间距、脚注、悬浮预览卡片、返回顶部按钮与移动端 H1/H2/H3 标题层级。
- 所有改动仅作用于 `[data-preset=github]`，其他预设与无 JS 阅读保持原状。

- [x] 验证桌面博客页去重、粘性 `On this page` 目录及滚动联动高亮，`toc: false` 文章不渲染目录，窄屏恢复行内元信息与目录。
- [x] 验证书籍首页与参考文献等宽文档框、无双横线、章节标签零缩进、Notebook 输出单层边框及表格/脚注内 Primer 行内代码。
- [x] 通过完整 Node 单元测试、Playwright 浏览器套件、Rust 校验与文档同步。
