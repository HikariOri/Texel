# GitHub 主题与 Primer 设计对照

本文记录 [E11 主题审查](../milestones/theme-review/PLAN.md)的调研、实现与浏览器验收。依赖选择见 [ADR 0073](../adr/0073-primer.md)，响应式布局见 [ADR 0074](../adr/0074-github-responsive.md)。当前行为以[主题规范](../spec/THEME_SPEC.md)为准。

## 按页面选择参照

- **个人主页**以维护者提供的 GitHub 离线快照为准。用 [Primer PageLayout](https://primer.style/product/components/page-layout/) 核对主栏与侧栏，用 [UnderlineNav](https://primer.style/product/components/underline-nav/) 核对导航选中线、图标、计数和键盘交互。快照中的个人信息、私有链接和脚本不进入仓库。
- **文章与章节**以 GitHub 仓库 README 的正文为排版参照。按 [Primer React 的 Markdown 说明](https://primer.style/product/getting-started/react/)查看 `.markdown-body`，从[官方 Markdown 样式目录](https://github.com/primer/css/tree/main/src/markdown)追踪各元素规则。[GitHub 写作指南](https://docs.github.com/en/get-started/writing-on-github)用于选择示例语法。个人主页快照无法验证长文排版。
- **博客信息组织**可参考 [MeiK 的博客](https://meik2333.com/)。Texel 使用真实文章与书籍，活动图统计发文日期。内置界面固定英文，保留作者资料、自定义导航和内容语言。见 [ADR 0070](../adr/0070-github-activity.md)、[ADR 0071](../adr/0071-github-ui-language.md) 和 [ADR 0072](../adr/0072-github-profile-layout.md)。

## 首页已测基线

以下数据来自 Edge、1440 × 1320 CSS 像素视口、深色模式，坐标从网页左上角起算。快照与当前 Playground 在这些项目上对齐，文字内容、卡片数量和换行变化时应允许高度自然增长。

| 对象 | 左上角 (x, y) | 宽 × 高 |
| --- | --- | --- |
| 顶栏 | (0, 0) | 1440 × 100 |
| 头像 | (112, 140) | 296 × 296 |
| 作者名 | (112, 452) | 296 × 30 |
| 右栏首个标题 | (432, 132) | 行高 24 |
| 首张卡片 | (432, 164) | 440 × 99 |
| 活动区 | (432, 620) | 日历栏宽 747 |

主体宽 1216px，作者栏和内容栏之间留 24px，两张卡片之间留 16px。比较时先叠加截图检查外框，再检查文字基线、图标轮廓、边框、悬停和焦点状态。单项尺寸相同不能证明整页视觉一致。

## 第二轮对照结果

在 Windows Edge 中按相同缩放和设备像素比打开离线快照和 Playground。快照禁用脚本与联网，仅保存本地验收结果。下表为 Playground 的 CSS 像素值，坐标和尺寸四舍五入。主栏的纵向位置取决于实际资料、标题和摘要换行。

| 视口宽 | 头像边长 | 首张卡片左上角 | 首张卡片宽 × 高 | 日历栏宽 |
| ---: | ---: | --- | --- | ---: |
| 2560 | 296 | (992, 164) | 440 × 99 | 747 |
| 1440 | 296 | (432, 164) | 440 × 99 | 747 |
| 820 | 256 | (296, 164) | 242 × 118 | 500 |
| 375 | 57 | (16, 415) | 343 × 99 | 343 |

在 1440px 深色截图中逐像素比较菜单按钮、GitHub 标志、Overview 标签和首张卡片顶部 16px，四个区域均无差异。375px 下复测 Overview 标签与卡片顶部，结果相同。这个结论仅覆盖指定区域。头像沿用提供的 400px 图片，快照内的源图为 460px。820px 下实际中文标题换行，首排比快照高 19px。

### 日历与贡献时间线

按 [ADR 0076](../adr/0076-github-activity-overview.md)，在 1440px 深色视口下对照快照。标题行高 24px，底部留 8px。日历区域高 161px，方格 10px，间隔 3px，圆角 2px。月份与星期标签为 12px 常规字重。日历与贡献时间线之间留 32px。年份按钮高 34px，间距 8px。窄屏允许图例换行和日历独立滚动。

[ADR 0082](../adr/0082-github-contribution-activity.md) 将下方时间线按月拆成作品类型与操作分组。月份使用 12px 半粗体，年份使用弱化颜色，右侧细线填满余宽。2px 竖线贯穿各组，28px 圆底图标标记操作。标题使用 16px 字号和 24px 行高，右端放折叠图标。明细对齐作品链接、分类或标签色点、简写日期。窄屏隐藏分类列以留出标题空间。

按 [ADR 0083](../adr/0083-github-activity-filter.md)，日期格原位筛选列表，标题右侧出现 Clear filter。空日期保留标题和细线，下方用 14px 次要文字居中显示无活动提示。月度和单日列表底部的 Show more activity 为通栏描边按钮，每次追加前一个自然月，保留已有记录和折叠状态。筛选后格子保持原位，指针不动再次点击即可恢复初始月度列表。收起分组时标题位置不变，其后的内容向上补位。

按 [ADR 0084](../adr/0084-github-calendar-selection-and-home.md)，选中日期保持原色，其余格子使用 50% 不透明度。仅键盘聚焦时显示 2px 蓝色描边，偏移 −1px，浅色为 `#0969da`，深色为 `#1f6feb`。首页不再附加 Bookshelf，完整书架由 Books 入口访问。

星期标签行高 18px，相对方格中心上移 1px。以方格区顶端为起点，Mon、Wed、Fri 的行框顶部依次为 8、34、60px。月份位置和日历高度保持不变。日历容器不额外创建 `translateZ(0)` 合成层，避免高 DPI 下星期标签出现亚像素偏移。

顶栏站点名采用 `14px/24px`（高 24px、顶部 20px），与 32px GitHub 标志（16–48px）保持整数像素居中，避免 1.5x 缩放下的半像素偏移。卡片右上角 `Post` 徽标在 `14px/21px` 行内容器中使用 `vertical-align: middle`，使 1px 边框在 1x 与 1.5x 缩放下的行高变化与 GitHub 一致，活动区 `h2` 显式保持 `display: block`。

最近一年以最后一篇公开文章为截止日。Playground 的 8 篇文章分布在 8 天。快照记录账号贡献，两者的截止日期、着色位置和年份数量会随数据改变。验收时用跨年和闰年站点验证重叠日期、最高色阶和日期链接。

共享阅读器的深色选择器曾覆盖 Primer 的前景色和链接色。复查时读取浏览器计算值，深色正文为 `#f0f6fc`，链接为 `#4493f8`，选中线为 `#f78166`。在 767/768px 和 1011/1012px 两侧检查列宽与溢出。缩小窗口时还要确认当前标签进入视口，页面保持原来的垂直滚动位置。

Windows 本地 HTTP 服务上的 48 项 Playwright 测试通过。最后调整选中线圆角后，复跑了其中 9 项 GitHub 测试。多语言测试同时检查 GitHub 的英文界面和 Source 的作品语言界面。Linux CI 与同文 README 对照待验收。

## 第一轮实施前的差异

| 项目 | Texel 当前实现 | 核对方法 |
| --- | --- | --- |
| 字体与行高 | [共享变量](../../packages/texel/client/src/styles/tokens.css)优先 Inter，默认行高 1.78，GitHub 首页局部使用系统字体和 1.5 | 对照 [Primer Typography](https://primer.style/product/css-utilities/typography/)，分别检查导航 14/21、辅助文字 12/18、标题 16/24、姓名 24/30。检查实际渲染字体与中文回退 |
| 颜色与间距 | [主题 CSS](../../packages/theme-github/theme.css)混用局部色值和共享变量 | 对照 [Primer 变量映射](https://primer.style/product/primitives/migrating/)，分别记录两种模式的画布、边框、正文、弱化文字、链接和焦点色 |
| 图标与控件 | 共享导航主要使用 Lucide，控件由 Texel 自行排版 | 比较同尺寸图标的轮廓、视觉中心、按钮内边距、计数徽标和当前页下划线 |
| 正文 | 共享 `.tx-prose` 与 GitHub 局部规则叠加 | 按[正文源码](https://github.com/primer/css/blob/main/src/markdown/markdown-body.scss)逐项核对段落、标题上下边距、列表缩进、引用、表格、代码块和首尾元素留白 |

## 依赖评估与选择

1. [@primer/primitives](https://github.com/primer/primitives) 用于核对颜色、字体与间距。先做一份 GitHub 专用变量映射，检查对其他预设的影响。
2. [@primer/octicons-react](https://github.com/primer/octicons) 用于评估导航和工具栏图标。比较静态 SVG 输出大小、可访问名称及与现有图标的对齐情况。
3. [@primer/css](https://github.com/primer/css) 用于评估正文样式。仅在 GitHub 正文容器内试用所需规则，避免整站引入 reset。[github-markdown-css](https://github.com/sindresorhus/github-markdown-css) 是第三方备选，单独对照，避免叠加两套正文样式。
4. [@primer/react](https://primer.style/product/getting-started/react/) 仅在单个控件仍有明显差距时试用。检查 React 19 静态渲染、样式注入、严格 CSP、键盘操作与客户端体积。

实际引入前记录版本、许可证、传递依赖和构建体积变化，使用 pnpm 锁定版本。遵守 [ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md)，样式和交互留在 Node 前端层，离线构建产物不依赖 CDN。专属配置另行设计。

## 下一轮验收

- [x] 在同一浏览器、系统字体、缩放和设备像素比下截图。保留 1440px 深色基线，再检查 375、820、2560px 与浅色模式。区分内容变化和样式偏差。
- [ ] 选同一篇 Markdown 样文分别在 GitHub 和 Texel 渲染，记录正文宽度、字号、行高、段间距及换行位置，再决定使用哪些 Primer 规则。
- [x] 在 Playground 验证长公式、定理编号、交叉引用、Shiki 双主题、宽表格、Callout 和真实 Notebook 输出。宽内容仅在自身容器滚动。
- [x] 检查固定 GitHub、固定 Source 和开启切换器三种构建。切换后保留阅读位置、图谱过滤条件与标签页选中状态，其他主题恢复原有语言和样式。
- [x] 先补失败用例，再运行 [主题浏览器测试](../../tests/m37/presets.spec.js)和[独立主题包测试](../../tests/m37/themes.spec.js)。记录 Windows、Linux 验证结果和剩余差异。

## 列表页与阅读界面打磨（ADR 0094 · ADR 0095 · ADR 0096 · ADR 0097 · ADR 0098）

- **Books / Posts 列表页**（[ADR 0094](../adr/0094-github-works-lists.md)）：`books/index.html` 与 `blog/index.html` 在有作者资料时沿用 1216px 双栏个人页（296px / 256px 侧栏 + 右侧流体列表，顶栏随页面滚动；`< 768px` 隐藏重复作者栏），提供 GitHub Repositories 风格的离线搜索、分类/主题筛选、排序与清除栏；列表行去掉外框，采用 20px 蓝色标题、`Book`/`Post`/`Pinned` 徽标、Primer 蓝色 topic 胶囊、一级分类色点、章数或字数/阅读时长、日期与右侧 Primer 次级按钮。
- **Archives / Categories / Series 页面**（[ADR 0097](../adr/0097-github-archives-categories-series.md)）：沿用 1216px 双栏个人页与随文档滚动顶栏，确保切换顶栏标签时左侧作者栏稳定不动；`Archives` 采用 GitHub Commits 年份时间轴与离线关键词/年份/分类筛选；`Categories` 索引采用带最新文章预览与分类色点的目录浏览器，详情页提供层级面包屑与子分类快捷入口；`Series` 索引采用 Lists/Milestones 预览卡片，详情页以 `01`/`02` 序号徽章呈现有序阅读列表。
- **Tags / About / Graph 页面**（[ADR 0098](../adr/0098-github-tags-about-graph.md)）：`Tags` 与 `About` 统一接入 1216px 双栏个人页与随文档滚动顶栏——`Tags` 提供同步过滤顶部 topic 胶囊云与下方 Primer 标签卡片的离线搜索框，`About` 以 `account / about.md` Primer 文档框呈现 16px/24px 正文；`Graph` 在共享样式中修复全部主题的 `.tx-graph-panel` 卡片与 `.tx-graph-list` 裸圆点问题，并在 GitHub 预设下对齐 Primer 顶栏、控件栏、侧栏卡片与深色模式高对比主按钮。
- **Post / Book 阅读界面**（[ADR 0095](../adr/0095-github-reading-views.md)、[ADR 0096](../adr/0096-github-reading-polish.md)）：博客详情页在 `>= 1012px` 采用 1216px 双栏仓库阅读布局（顶部 `account / slug` 路径条、左栏隐藏重复元信息与行内目录的文档框、右侧 296px `About` 栏与粘性 `On this page` 滚动联动目录）；低于 `1012px` 恢复行内元信息与折叠目录。书籍各页统一为等宽 960px 文档框、GitHub 文件树侧栏（顶部对齐多行标题、目录/文件/Notebook 图标与当前章左侧 3px 蓝色指示条）、文件列表式书目与对称双列翻页卡片，并消除 `references.html` 双横线与章节标签缩进。
- **Primer 正文与学术块对齐**：[primer.mjs](../../packages/texel/scripts/primer.mjs) 补充提取官方 Primer 强调色与语义色变量，将 `.markdown-body` 规则覆盖到书籍章节 `<section>`、引言容器以及表格/数学环境/Callout/脚注内的行内代码与定义列表；共享表面/边框/阴影 token 全部映射到 Primer 变量，数学环境采用 Primer 官方语义色，代码块隐藏装饰圆点与行号竖线，Notebook 输出统一为单层左强调框，Callout 对齐 GitHub Alerts 左竖线风格，所有表格统一采用 Primer 1px 网格边框与隔行底色（ADR 0099）。

## 第一轮实施记录

- Texel 主包以 @primer/octicons-react 19.44.0 在 SSG 阶段生成导航、菜单、搜索、侧栏、列表与阅读框 SVG。禁用默认内联对齐样式。主题切换器保留其他布局使用的 Lucide 控件。
- 构建工具使用 PostCSS 8.5.35 从 @primer/css 22.3.5 提取普通 Markdown 元素规则，从 @primer/primitives 11.10.1 提取字体、尺寸和浅深色变量。上述依赖均为 MIT 许可。输出保留 Primer 许可文本，独立主题包仍只需读取 theme.css。没有引入 @primer/react 或额外客户端组件。
- 在 packages/texel 下执行 `node scripts/primer.mjs --write` 更新生成区，执行 `node scripts/primer.mjs` 校验。构建与 CI 时均会校验。只在生成区标记之前手写规则，调整提取范围时修改 [primer.mjs](../../packages/texel/scripts/primer.mjs)。
- Linux Chromium 完整 Playwright 套件（含新增的 Books/Posts 列表筛选排序与 Post/Book 阅读界面回归）已全部通过，覆盖 1440px 与 375px 视口及明暗模式。尚待同文 GitHub README 逐项像素对照。

## 固定字体

[ADR 0075](../adr/0075-github-fonts.md) 将 GitHub 的正文和界面统一到 Primer 无衬线字体栈，代码和键帽使用 Primer 等宽字体栈。图谱画布在切换主题时重新读取标签字体。浏览器按系统可用字体回退，站点无需额外下载字体文件。验收时先在 Source 选择衬线，切到 GitHub 后刷新，检查按钮、正文、控件和代码的实际字体，再切回 Source 检查偏好。

### 同文标题对照

仅比较 CSS 的 `font-family` 无法判断实际字体。在同一台 Windows 设备的 Edge 中，将快照和预览的首张卡片标题临时替换为相同文本，通过开发者工具的 Rendered Fonts 或 `CSS.getPlatformFontsForNode` 核对实际字形，再比较同一位置的截图。快照保留英文页面语言，预览保留简体中文页面语言。

| 样本 | 快照实测 | Texel 调整前 | 调整后 |
| --- | --- | --- | --- |
| Lumen | Segoe UI Semibold | Segoe UI Semibold | Segoe UI Semibold |
| 用一条参数曲线画出三叶结 | Noto Sans SC Bold | Microsoft YaHei Bold | Noto Sans SC Bold |

在简体中文页面，生成器把本地 Noto Sans SC 加在 Primer 的通用 `sans-serif` 之前。标题单独合成以匹配快照的灰度抗锯齿。在 1440px 深色视口、设备像素比 1 下，上述两组和混排样本「Lumen 三叶结」的 182 × 32px 截图均无像素差异。其他系统缺少该字体时继续回退。
