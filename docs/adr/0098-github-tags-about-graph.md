# ADR 0098　GitHub 标签、关于与知识图谱界面

采纳。延续 [ADR 0094](0094-github-works-lists.md) 与 [ADR 0097](0097-github-archives-categories-series.md) 的 1216px 双栏个人页与 Primer 组件规范，完成 GitHub 预设剩余三个二级页面 `Tags`（`tags/index.html`）、`About`（`about/index.html`）与 `Graph`（`graph.html`）的视觉与交互统一。

- **Tags（`tags/index.html`）**：沿用 1216px 双栏个人页与随文档滚动顶栏（桌面端左侧作者资料栏稳定对齐，`< 768px` 隐藏重复作者栏）；新增离线关键词搜索栏（`Find a tag…`），输入时同步筛选顶部 Primer topic 胶囊云与下方标签分组卡片（无命中时隐藏胶囊云并展示空态与清除按钮，切换主题或无 JS 保留完整静态索引）；每个标签分组采用带 `TagIcon` 与计数徽标的 Primer 圆角边框卡片，保留锚点 `id`，列表行按目标类型显示 `BookIcon` / `FileIcon` 与右侧所属书名胶囊。
- **About（`about/index.html`）**：沿用 1216px 双栏个人页与随文档滚动顶栏；右侧主体采用与仓库 README 一致的 Primer 文档框，顶部提供 `account / about.md` 标题栏与字数/阅读时长统计（`< 544px` 隐藏右侧统计避免挤压），正文保留 `#sec-texel-post` 锚点并应用 16px/24px Primer 正文与移动端标题阶梯。
- **Graph（`graph.html`）**：在保持全部图谱 DOM ID、多语言文案与交互逻辑不变的前提下，于 `components.css` 统一修复全 18 套主题的 `.tx-graph-panel` 卡片样式并将 `.tx-graph-list` 对齐 `.tx-graph-node-list` 去除裸项目符号；GitHub 预设新增带 `ShareAndroidIcon` 与 `Overview` 返回按钮的顶部栏，采用 Primer 工具栏、画布边框、侧栏卡片、可读的节点预览与滚动节点列表，并修复深色模式下 `#tx-graph-open` 主按钮对比度（使用 `--fgColor-onEmphasis` 白字配 `--bgColor-accent-emphasis`）。
- 以上 GitHub 专属结构包装器在非 GitHub 预设中保持 `display: contents` / `.tx-gh-only` 隐藏，不影响其他预设及无 JS 回退。

- [x] 验证 Tags、About 的双栏个人页布局、顶栏滚动、标签云与分组同步离线筛选以及 `#sec-texel-post` / 标签锚点保留。
- [x] 验证 Graph 的 Primer 面板卡片、去圆点节点列表、深色主按钮白字高对比度与全部现有图谱过滤/多语言测试兼容。
- [x] 验证移动端 375px 零横向溢出、Source 主题隔离、深浅色与移动端截图验收，并同步规范与三语手册。
