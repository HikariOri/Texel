# ADR 0095　GitHub 文章与书籍阅读界面

采纳。扩展 [ADR 0073](0073-primer.md) 与 [ADR 0075](0075-github-fonts.md)，按 GitHub 仓库 README 与文件树视图打磨 GitHub 预设的博客详情页（`blog/<slug>/index.html`）及书籍阅读页（`books/<slug>/index.html`、分卷、单章与参考文献）。

- 博客详情页采用 1216px 双栏仓库阅读布局（`>= 1012px`）：顶部展示 `account / slug` 面包屑与返回/图谱快捷操作；左栏为带 Primer 灰色标题条（`README.md` 与字数/阅读时长）的文档框，右栏为 296px `About` 资料栏（摘要、topic 标签、一级分类色点、系列、作者、日期与许可）；窄屏自动收起重复的右侧 `About` 栏。
- 书籍阅读页在左侧章节树采用 GitHub 文件树样式（书名头、目录/文件/Notebook 图标与当前章左侧 4px 蓝色指示条），顶栏侧栏按钮对齐 32×32 Primer 控件；书籍首页 `.tx-contents` 呈现为 GitHub 文件列表，各书页顶部展示 `account / slug / page` 路径条与文档框标题条。
- 扩展 `primer.mjs` 使 Primer Markdown 排版规则同时作用于博客正文与书籍章节 `<section>` 及引言容器，补充 Primer 官方强调色与语义提醒色变量；在 GitHub 预设中隐藏代码块装饰圆点、将 Callout 对齐 GitHub Alerts 样式、区分三线表与普通网格表，并确保宽表格与公式仅在自身容器滚动。
- 以上变更均限定于 `[data-preset=github]`，保留其他主题的排版与阅读交互。

- [x] 验证博客详情页与书籍各页的面包屑、文档框标题条、About 栏、章节文件树与目录大纲。
- [x] 验证书籍章节内 Primer 正文排版、代码块、GitHub Alerts、三线表与普通表格、Notebook 输出及窄屏零溢出。
- [x] 验证固定 GitHub、固定 Source 与切换器模式下的隔离行为，并更新规范与手册。
