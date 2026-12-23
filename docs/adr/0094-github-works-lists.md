# ADR 0094　GitHub 书籍与文章列表页

采纳。扩展 [ADR 0072](0072-github-profile-layout.md) 与 [ADR 0074](0074-github-responsive.md)，将 GitHub 预设的 `Books`（`books/index.html`）与 `Posts`（`blog/index.html`）索引页统一为 GitHub Repositories 风格的个人页列表。

- 有作者资料时，桌面端（`>= 1012px` 与 `768–1011px`）沿用与 Overview 一致的 1216px 双栏网格（左侧 296px / 256px 作者资料栏，右侧流体列表栏），顶栏随页面一起滚动；低于 768px 隐藏重复的作者栏，优先展示筛选栏与列表。无作者资料的站点使用单栏无外框布局。
- 列表顶部提供纯前端离线筛选与排序工具栏：关键词搜索、分类/主题筛选、排序（默认、最近更新、名称、章数/阅读时长）及带清除按钮的结果计数栏；禁用脚本时保留完整静态列表。
- 单条记录去掉外层卡片边框，采用 24px 纵间距与细底边分隔，标题使用 20px/25px 链接并附 `Book`/`Post`/`Pinned` 徽标、Primer 蓝色 topic 标签胶囊、一级分类色点、章数或字数/阅读时长及日期；文章列表保留 `.tx-read` 链接并按 Primer 次级按钮排版。
- 上述布局、工具栏与行内扩展均限定于 `[data-preset=github]`，其他 17 套主题保持各自原有的 `.tx-home`、封面图与 `.tx-reading-side` 布局。

- [x] 验证 `books/index.html` 与 `blog/index.html` 的双栏比例、筛选、排序、清除与空态。
- [x] 验证明暗色、窄屏零横向溢出、无 JS 回退及切换其他主题后的隔离恢复。
- [x] 同步更新规范、设计文档与三语手册。
