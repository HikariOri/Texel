# ADR 0105: GitHub 主题正文阅读器与 Primer `.markdown-body` 完整对齐

- **状态**：已接受（2026-12-25）
- **关联 ADR**：[ADR 0080](0080-theme-api-v2.md)、[ADR 0099](0099-config-v2-cleanup-and-theme-ownership.md)

## 背景与决策

对比真实 GitHub `.markdown-body`（`@primer/css@22.3.5` 与 Primer Primitives）与此前 `packages/theme-github/theme.css` 的正文渲染，排查出以下结构性与样式偏差，现通过扩展 `packages/texel/scripts/primer.mjs` 生成规则与 `packages/theme-github/theme.css` 正文覆写统一修正：

1. **嵌套列表项目符号与序号层级**：
   - `base.css` 全局 `ul { list-style-type: disc }` / `ol { list-style-type: decimal }` 覆盖了浏览器嵌套层级，而 `primer.mjs` 此前遗漏了 Primer 的嵌套列表标记规则。
   - 现从 `@primer/css/dist/markdown.css` 完整导入无序列表（`disc` → `circle` → `square`）与有序列表（`decimal` → `lower-roman` → `lower-alpha` 及 `ol[type]`）层级规则，并排除 `.tx-tag-list`、`.tx-contents`、`.tx-toc`、`.tx-backlink-list`、`.tx-bib-list` 等非正文列表组件。
2. **紧凑列表间距与缩进（修复 IR `<p>` 包装引起的 16px 膨胀）**：
   - Texel IR 对紧凑列表项同样使用 `<p>` 包裹文本，此前 `primer.mjs` 原样导入 `li > p { margin-top: var(--base-size-16) }` 导致每个紧凑列表项额外增加 16px 顶距，叠加 `base.css` / `content.css` 的 `li` 间距后显著稀疏于 GitHub。
   - 现跳过原始 `li > p` 导入，在 `theme.css` 中将 `li` 上下外边距归零、首段 `li > p` 上下外边距归零、`li + li` 保持 Primer `0.25em`（4px），仅对多段/多块列表项（`li > :not(input) + p`、`li > p + :not(ul, ol)`）施加 `16px` 间距；同时任务列表 `li.tx-task` 保持无圆点与 `4px` 间距。
   - 列表缩进 `padding-left: 2em` 与嵌套列表 `margin: 0` 不再局限于 `.tx-prose` 直接子代，而是覆盖所有嵌套深度。
3. **任意嵌套深度的 Markdown 块规则**：
   - 将 `primer.mjs` 中 `proseHost > <tag>` 直接子代选择器改为 `.tx-prose :where(...)` 后代选择器（特指度 `(0,3,0)`，高于 `base.css`/`content.css` 且低于 GitHub 主题组件规则），使嵌套在 `blockquote`、`callout`、`details`、`tabs`、`env` 内的段落、引用、列表、分割线与标题同样遵循 Primer `.markdown-body`。
4. **排版与内联/块级细节对齐**：
   - 正文标题 `h1`–`h6` 重置 `letter-spacing: normal`（消除 `base.css` `-0.02em`/`-0.03em` 负字距）；标题内联代码 `h1..h6 code` 保持 `font-size: inherit` 与 `0 .2em` 内边距而不被通用 `:not(pre) > code` 覆盖。
   - `b`/`strong` 使用 Primer `font-weight: 600`（消除 `base.css` `640`）；同步对齐 `small`、`sub`/`sup`（`line-height: 0`）、`mark`（`--bgColor-attention-muted`）与 `kbd`（Primer 11px 键帽样式）。
   - 代码块导入 `pre code { font-size: 100% }` 与 `pre > code` 重置，修复此前因 `content.css` `code { font-size: 0.88em }` 导致的二次缩放（`11.97px` → GitHub 标准 `85% = 13.6px`），并将 `<pre>` 对齐 GitHub 无外边框、全四角 `6px` 圆角、`16px` 内边距与 `min-height: 52px`；隐藏 GitHub 主题下的语言顶栏，改为右上角悬浮 `32×32` Primer `CopyIcon` 图标按钮（复制成功切换绿色 `CheckIcon`，非 GitHub 主题仍保留原语言顶栏与文本按钮）。
   - 表格正文对齐 GitHub `1em`（16px）及 `td > :last-child { margin-bottom: 0 }`；GitHub Alerts（`.tx-callout-*`）对齐 Primer `--borderColor-*-emphasis` 强调边框色与 `16px` 标题；脚注区对齐 Primer `12px` 与 `:target` 高亮框。
5. **文档顶栏与列表筛选交互对齐 GitHub Primer**：
   - 移除文章页（`GitHubPostHeader`）、书籍页（`GitHubBookHeader`）与分类/系列详情页（`GitHubGroupHeader`）右上角冗余的 `← Posts` / `Books` / `← Categories` / `← Series` 返回按钮（顶栏标签与左侧面包屑已提供返回入口），仅在启用知识图谱时保留 `Graph` 操作按钮。
   - 将列表工具栏中的原生 `<select>` 替换为 Primer `SelectMenu` 浮层组件（`<details class="tx-gh-select-menu">` + 含 `TriangleDownIcon` 的触发按钮 + 带标题与 `XIcon` 关闭按钮的 `300px` 浮层面板 + 左侧 `CheckIcon` 对勾对齐的单选项列表；`< 544px` 移动端自动切换为带遮罩的 Primer 居中模态面板，支持 `Escape` / 方向键 / 点击外部关闭与左边界翻转防裁剪）。
