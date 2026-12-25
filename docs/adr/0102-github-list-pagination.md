# ADR 0102: GitHub 主题 Posts / Books 列表 Primer 分页与可配置开关

- **状态**：已接受（2026-12-25）
- **关联 ADR**：[ADR 0094](0094-github-works-lists.md)、[ADR 0099](0099-config-v2-cleanup-and-theme-ownership.md)

## 调研结论（GitHub Repositories 列表分页）

对照线上 `github.com/<user>?tab=repositories` 实际页面与 `@primer/css/pagination/pagination.scss`、`@primer/primitives` 源码，GitHub 个人主页仓库列表的分页样式与行为如下：

1. **样式**：
   - 位于列表最后一条记录的底部分割线（`1px solid var(--tx-border-subtle)`）之下，外层 `.paginate-container` 居中对齐且上下留白 `16px`（`var(--base-size-16)`）。
   - 仅渲染 `< Previous` 与 `Next >` 两个按钮（不展示页码数字），`min-width: 32px`、`padding: 5px 10px`、`14px/20px` 无衬线字体、`1px solid transparent` 边框、`6px` 圆角。
   - 可用态文字与箭头使用 `--fgColor-accent`（浅色 `#0969da` / 深色 `#4493f8`），悬停/聚焦时边框过渡为 `--borderColor-default`，按压态为 `--borderColor-muted`。
   - 禁用态（`disabled` / `aria-disabled="true"`）使用 `--fgColor-disabled`（浅色 `#818b98` / 深色 `#656c76`），`cursor: default`，悬停不显示边框。
   - 左右尖角箭头通过 Primer 官方 `16px × 16px` `clip-path: polygon(...)` 伪元素与 `var(--base-size-4)` 间距绘制。
2. **行为**：
   - 默认每页 **30** 条；当全部条目（或当前筛选结果）不超过一页时，不展示翻页控件。
   - 第 1 页禁用 `Previous`、末页禁用 `Next`；翻页同步 URL 查询参数 `?page=N`（第 1 页省略）并支持浏览器前进/后退，翻页后将列表顶部滚动回视口内。
   - 搜索、分类/标签过滤与排序均作用于全部条目并重置回第 1 页，状态栏显示全部匹配数。

## 设计决策

1. **`GitHubOptions.pagination` 配置项**：
   - 支持 `pagination?: boolean | { enabled?: boolean; pageSize?: number }`，默认值 `{ enabled: true, pageSize: 30 }`（默认开启分页）。
   - `github.configure({ pagination: false })` 或 `{ pagination: { enabled: false } }` 可关闭分页，页面不再输出翻页控件并直接显示全部列表项。
   - `pageSize` 接受 `1–100` 之间的整数，非法值或未知字段报 `E0002`；该选项仅由 Node SSG / 前端消费，不进入 Rust 引擎请求。
2. **静态可访问性与主题隔离**：
   - 静态 HTML 仍保留全部条目以兼容无 JS 浏览、SEO 及其他主题；`.tx-gh-paginate-container` 标记 `.tx-gh-only`，切换到其他主题时自动隐藏翻页栏并恢复展示全部条目。
