# ADR 0100: 全新原创学术旗舰主题 Folio（Monograph & Editorial Press）

- **状态**：已接受（2026-12-24）
- **关联 ADR**：[ADR 0080](0080-theme-api-v2.md)、[ADR 0099](0099-config-v2-cleanup-and-theme-ownership.md)

## 背景与目标

在 `github` 主题完成对开发者主页、仓库风格列表、README/文件树阅读界面的深度打磨后，Texel 急需一套与 `github` 形成清晰互补的**学术出版旗舰主题**：

- `github` 面向开发者与工程博客（固定英文界面、无衬线体、Primer 网格表、固定代码配色）。
- `folio` 面向**数学讲义、学术专著、科学笔记与中英日三语研究长文**，原实现仅 14 行极简换肤 CSS，缺乏独立视觉体系与主题级配置。

本次对 `folio` 进行**完全原创的从零重新设计**，不套用或模仿现有主题/模板，而是从物理精装学术专著（Monograph）与现代刊物版式提炼设计语言，与 `github` 形成「工程旗舰 + 学术旗舰」双主力格局。

## 原创设计语言

1. **色彩体系（Archival Cotton Paper / Observatory Slate Night）**：
   - 浅色模式采用微温棉质学术纸底（`#faf8f4`）、纯白浮层版纸（`#ffffff`）、深石板墨（`#1a1d24`）与普鲁士蓝主印色（`#1f4e79`），并以克制朱砂色（`#9b3b2e`）点缀置顶徽标与警示环境。
   - 深色模式采用低眩光观测台深板岩底（`#12151c`）、温润米白字（`#ece8df`）与柔和天蓝印色（`#7fb2e5`）；亮暗模式均使用高对比 `--folio-on-accent` 确保按钮 AAA 级可读性。
2. **排版与学术内容块**：
   - 标题、书名与章标采用出版级衬线字栈，默认衬线正文（`data-font="serif"`，读者仍可通过顶栏 `.tx-font-toggle` 随时切换无衬线），章节号、日期与表格数据启用等宽数字（`tabular-nums`）。
   - **双阶装帧横线**：首页刊头、书架/文章索引与章/文大标题采用经典 `3px double` 双横线装帧分隔；书籍列表与首页书架采用带左侧 4px 印色书脊条的精装书册卡片。
   - **原创数学环境版式**：核心结论类环境（`theorem`、`lemma`、`corollary`、`proposition`、`property`、`identity`）采用上下 `1.5px` 印色双横线专著框（无左右边框）；定义/公理类采用白纸细框 + 左侧 3px 印色条；`proof` / `solution` / `remark` 采用无底色极简左引线与斜体标题。
   - **Booktabs 三线表与无装饰代码块**：完整呈现 2px 顶/底线 + 1px 栏线三线表与左对齐印色表题；代码块移除红黄绿装饰圆点，采用暖纸底标头栏与大写等宽语言标签。
   - 所有规则严格限定在 `:root[data-preset=folio]` / `[data-preset=folio]` 作用域内，零影响 `github` 及其他 16 套预设。

## 专属配置接口：`folio.configure(options)`

通过 `import folio, { type FolioOptions } from 'texel/themes/folio'` 提供强类型配置（`theme: 'folio'` 沿用默认值，且保留对 `@texel/theme-folio` 与 `defineThemeSet` 的完整支持）：

| 选项 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `colorScheme` | `'system' \| 'light' \| 'dark'` | `'system'` | 初始明暗方案 |
| `fontFamily` | `'serif' \| 'sans'` | `'serif'` | 默认正文字族（仍支持顶栏切换） |
| `accent` | `'prussian' \| 'burgundy' \| 'forest' \| 'slate' \| '#RRGGBB'` | `'prussian'` (`#1f4e79`) | 出版印色预设或自定义 6 位 hex |
| `darkAccent` | `'#RRGGBB'` | 按预设或自动提亮派生 | 深色模式印色覆盖 |
| `measure` | `'compact' \| 'standard' \| 'wide'` | `'standard'` (`46rem`) | 正文行宽（`41rem` / `46rem` / `52rem`） |
| `lineNumbers` | `boolean` | `false` | 代码块左侧行号开关 |
| `codeTheme` | `{ light?: string; dark?: string }` | `github-light` / `github-dark` | Shiki 浅/深双主题代码配色 |
| `dropCap` | `boolean` | `false` | 可选首段出版下沉首字 |

所有字段在 `packages/texel/src/themes/folio/options.ts` 严格校验（未知键与非法值报 `E0002`），且绝不进入 Rust 编译引擎负载。非默认 `accent` / `darkAccent` / `measure` 仅生成限定在 `[data-preset="folio"]` 的内联 CSS 变量，在 `defineThemeSet` 多主题切换器中与其他主题完全隔离。

## 验证

- Node 单元测试（41/41）：覆盖 `folio.configure(...)` 默认值、预设/自定义印色、严格报错、ThemeSet 隔离与 Rust 负载隔离。
- Playwright E2E（85/85）：新增 Folio 专项浏览器验收，验证酒红印色（`#7c2335` / 深色 `#e393a3`）、`52rem` 行宽、默认衬线、行号与下沉首字属性、定理双横线框、Booktabs 三线表、无圆点代码块，以及 1440px 与 375px 零横向溢出。
- 实景截图审查：抽检浅/深首页、375px 移动端、书架、数学定理章节、暗色三线表与博客文章共 7 页截图，全部零溢出。
- M40 离线 npm tarball E2E：21 个包打包安装与 `FolioOptions` TypeScript 严格类型检查全部通过。
