# ADR 0097　GitHub 归档、分类与系列页面

采纳。延续 [ADR 0094](0094-github-works-lists.md) 的 1216px 双栏个人页布局，按 GitHub Commits 时间线、仓库目录树与 Lists/Milestones 模式重构 GitHub 预设的 `Archives`（`blog/archives/index.html`）、`Categories`（`categories/index.html` 与 `categories/<hash>/index.html`）及 `Series`（`series/index.html` 与 `series/<hash>/index.html`）。

- **统一双栏个人页框架**：以上页面在配置 `site.profile` 时与 Overview / Books / Posts 共享相同的 296px / 256px 左侧作者资料栏与随文档滚动的顶栏（`< 768px` 隐藏重复作者栏），切换顶栏标签时左侧栏位置保持稳定；无作者资料的站点采用单栏流式排布。
- **Archives（GitHub Commits 时间线）**：顶部提供离线关键词搜索、年份筛选与一级分类筛选工具栏（命中为空时自动隐藏空年份分组并展示空态与清除按钮，无 JS 保留完整静态归档）；按年展示 `GitCommitIcon` 竖线时间轴、数量徽标与阅读总时长，条目使用 Primer 圆角边框列表，展示文章链接、一级分类色点、所属系列、阅读时长与右侧等宽日期徽章。同时在共享样式中修复所有主题 `.tx-archive-list` 日期与标题的间距。
- **Categories（GitHub 目录浏览器）**：索引页提供离线关键词筛选与带标题条的 Primer 目录框，按分类层级缩进并展示一级分类色点、`FileDirectoryIcon`、最新文章预览、更新日期与数量胶囊（`< 768px` 收起预览与日期）；分类详情页顶部提供 `account / Categories / ...` 可点击父级面包屑与返回按钮，有子分类时在列表上方展示子分类胶囊条，文章列表展示摘要、分类、系列、字数、阅读时长与日期。
- **Series（GitHub Lists / Milestones）**：索引页提供离线筛选与带标题条的系列列表，展示 `StackIcon`、篇数徽标、前 3 篇有序标题预览、主分类色点、总阅读时长、总字数与最新日期；系列详情页按阅读顺序以 `01`/`02` 等宽序号徽章呈现各篇文章及其摘要、分类与阅读量，保持 `.tx-directory a` 仅为文章链接且每篇 URL 仅出现一次。
- 以上布局与控件均限定于 `[data-preset=github]`，不改变其他预设及无 JS 行为。

- [x] 验证 Archives / Categories / Series 索引与详情页的双栏布局、顶栏滚动、离线筛选与子分类导航。
- [x] 验证 `.tx-directory` 链接契约、`blog.test.ts` 与 `m44/browser.spec.js` 兼容、移动端 375px 零横向溢出及 Source 主题隔离。
- [x] 通过全量验证并同步规范与三语手册。
