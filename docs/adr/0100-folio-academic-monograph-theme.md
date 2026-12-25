# ADR 0100: 全新原创现代瑞士极简出版主题 Folio（Modern Swiss Editorial）

- **状态**：已接受（2026-12-24，全面重构）
- **关联 ADR**：[ADR 0080](0080-theme-api-v2.md)、[ADR 0099](0099-config-v2-cleanup-and-theme-ownership.md)

## 背景与目标

在 `github` 主题完成对开发者主页、仓库风格列表与 README/文件树阅读界面的深度打磨后，Texel 需要一套与 `github` 形成鲜明互补的**现代学术与研究出版旗舰主题**：

- `github` 面向开发者与工程博客（固定英文界面、Primer 网格表、固定代码配色、GitHub 风格主页与仓库列表）。
- `folio` 面向**现代数学讲义、科研笔记、技术专著与中英日三语研究文章**，目标是将瑞士国际主义平面设计（Swiss Editorial Grid）与现代学术排版结合，而不是在旧共享 DOM 上做复古棉纸换肤。

本次重构彻底摒弃了仅靠 CSS 覆写共享 `Journal` 骨架的复古方案，改为从信息架构、独立 React TSX 渲染组件、客户端渐进增强脚本到样式系统的**完全原创独立设计**。

## 原创设计语言与独立组件架构

1. **色彩与网格体系（Gallery White / Obsidian Ink）**：
   - 浅色模式采用纯画廊白画布（`#ffffff`）、极淡冷灰功能面（`#f6f7f9`）、高对比碳黑墨色（`#0d0f12`）、`1px` 瑞士发丝分割线（`#e6e8ec`）与克制电光钴蓝印色（`#1d4ed8`）。
   - 深色模式采用纯净黑曜石底（`#0b0c0f`）、深炭表层（`#13161b`）、高对比浅灰字（`#f3f4f6`）与柔和电光蓝（`#60a5fa`）。
   - 零复古米黄纸色、零 `3px double` 装饰双线、零厚重 4px 左侧彩色竖条；顶栏采用纯色不透明粘性架构栏，彻底避免滚动内容穿透文字。
2. **独立 React TSX 结构组件（`packages/texel/src/themes/folio/`）**：
   - **`FolioHome`（`home.tsx`）**：
     - **Band 0（非对称瑞士刊头）**：12 栅格非对称排版，左侧为站点等宽统计 Kicker（书籍/文章数）+ 巨幅无衬线主标题 + 极简行动按钮，右侧承接站点主图板或学者规格卡。
     - **Band 01（发丝线分割专著画廊）**：以 `VOL. 01` 等宽编目号、封面、摘要与置顶对齐的章节速览表呈现所有书籍。
     - **Band 02（可筛选研究文章目录）**：内置离线分类筛选胶囊（`[data-fl-cat]`），首篇带封面文章以大图主推板呈现，其余文章采用 4 列瑞士表格式目录行（日期 · 标题/摘要 · 分类标签 · 阅读时长）。
     - **Band 03（出版刊记与索引）**：左侧呈现作者简介、外链与 4 列等宽数字统计栅格，右侧呈现带计数标号的站点归档目录表。
   - **`FolioListToolbar`（`lists.tsx`）**：为 Books 与 Posts 列表页提供极简瑞士离线工具栏（关键词即时筛选、分类/标签下拉过滤、排序切换与等宽计数徽标），由 `packages/texel/client/src/lib/folio.ts` 驱动。
   - **`FolioChapterMasthead` & `FolioPostAside`（`reading.tsx`）**：
     - 书籍章节页新增独立瑞士顶眉（面包屑 + 等宽 `CHAPTER N · 字数 · 阅读时长` + 知识图谱入口）；
     - 博客文章页在桌面端采用**独立双栏阅读壳**（左侧聚焦正文，右侧粘性 `240px` 实时滚动联动大纲 `data-fl-scrollspy` + `AUTHOR / DATE / LENGTH / SERIES` 出版元数据与知识图谱入口），移动端自动折叠回单栏与内联目录。
3. **现代学术内容排版（`packages/theme-folio/theme.css`）**：
   - 默认无衬线现代正文（`fontFamily: 'sans'`），保留顶栏一键切换衬线体（`serif`）能力。
   - 数学环境采用现代无左竖条版式（`theorem` / `lemma` / `proposition` 等采用 `2px` 顶部主色细线 + 极淡强调色底；`definition` / `notation` / `assumption` 采用顶部 `1.5px` 碳黑细线 + 纯白底；`proof` / `remark` 采用极简无框留白版式）。
   - Booktabs 学术三线表（零竖向单元格边框）、无红黄绿圆点的极简代码块与带行号开关支持。
   - 全部样式严格限定在 `:root[data-preset=folio]` / `[data-preset=folio]` 作用域内，配合 `.tx-fl-only` / `.tx-fl-hide` 隔离机制，在 `defineThemeSet` 多主题切换器中对 `github` 及其他 16 套主题零侵入。

## 专属配置接口：`folio.configure(options)`

通过 `import folio, { type FolioOptions } from 'texel/themes/folio'` 提供强类型配置（`theme: 'folio'` 沿用默认值，且保留对 `@texel/theme-folio` 与 `defineThemeSet` 的完整支持）：

| 选项 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `colorScheme` | `'system' \| 'light' \| 'dark'` | `'system'` | 初始明暗方案 |
| `fontFamily` | `'sans' \| 'serif'` | `'sans'` | 默认正文字族（仍支持顶栏切换） |
| `accent` | `'cobalt' \| 'vermilion' \| 'emerald' \| 'carbon' \| '#RRGGBB'` | `'cobalt'` (`#1d4ed8`) | 现代瑞士强调色预设或自定义 6 位 hex |
| `darkAccent` | `'#RRGGBB'` | 按预设或自动提亮派生 | 深色模式强调色覆盖 |
| `measure` | `'compact' \| 'standard' \| 'wide'` | `'standard'` (`46rem`) | 正文阅读行宽（`41rem` / `46rem` / `52rem`） |
| `lineNumbers` | `boolean` | `false` | 代码块左侧行号开关 |
| `codeTheme` | `{ light?: string; dark?: string }` | `github-light` / `github-dark` | Shiki 浅/深双主题代码配色 |
| `home.postCount` | `number` (`1..12`) | `6` | 首页文章目录展示篇数 |
| `home.showBooks` | `boolean` | `true` | 首页是否展示专著画廊分区 |
| `home.showAuthor` | `boolean` | `true` | 首页是否展示刊头/刊记作者信息 |

所有字段在 `packages/texel/src/themes/folio/options.ts` 严格校验（未知键与非法值报 `E0002`），且绝不进入 Rust 编译引擎负载。非默认 `accent` / `darkAccent` / `measure` 仅生成限定在 `[data-preset="folio"]` 的内联 CSS 变量。

## 验证

- Node 单元测试（41/41）：覆盖 `folio.configure(...)` 默认值、`cobalt`/`vermilion`/`emerald`/`carbon` 预设与自定义 hex、`home` 选项严格校验、ThemeSet 隔离与 Rust 负载隔离。
- Playwright E2E（85/85）：覆盖独立 `FolioHome` 渲染、首页分类胶囊筛选、Posts 离线工具栏筛选与清空、书籍章节顶眉/定理板/Booktabs 三线表/无圆点代码块、博客双栏粘性大纲、暗色切换（`#0b0c0f` / `#f87171`）以及 1440px / 375px 全路由零横向溢出，且 GitHub 及全部其余 16 套预设零回归。
- 实景 Chromium 截图审计：逐页审查浅/深首页、375px 移动端、书籍目录、文章目录、归档时间线、数学定理章节、暗色三线表与浅/深双栏博客共 12 张高分截图，逐项修复排版与对齐细节。
- M40 离线 npm tarball E2E：21 个包打包安装与 `FolioOptions` 严格 TypeScript 类型检查全部通过。
