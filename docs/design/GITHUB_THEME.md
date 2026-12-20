# GitHub 主题与 Primer 设计对照

本文记录 [E11 主题审查](../milestones/theme-review/PLAN.md)的调研与实施候选方案。下文列出的依赖尚未选定。当前行为以[主题规范](../spec/THEME_SPEC.md)为准。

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

## 待解决的差异

| 项目 | Texel 当前实现 | 核对方法 |
| --- | --- | --- |
| 字体与行高 | [共享变量](../../packages/texel/client/src/styles/tokens.css)优先 Inter，默认行高 1.78，GitHub 首页局部使用系统字体和 1.5 | 对照 [Primer Typography](https://primer.style/product/css-utilities/typography/)，分别检查导航 14/21、辅助文字 12/18、标题 16/24、姓名 24/30。检查实际渲染字体与中文回退 |
| 颜色与间距 | [主题 CSS](../../packages/theme-github/theme.css)混用局部色值和共享变量 | 对照 [Primer 变量映射](https://primer.style/product/primitives/migrating/)，分别记录两种模式的画布、边框、正文、弱化文字、链接和焦点色 |
| 图标与控件 | 共享导航主要使用 Lucide，控件由 Texel 自行排版 | 比较同尺寸图标的轮廓、视觉中心、按钮内边距、计数徽标和当前页下划线 |
| 正文 | 共享 `.tx-prose` 与 GitHub 局部规则叠加 | 按[正文源码](https://github.com/primer/css/blob/main/src/markdown/markdown-body.scss)逐项核对段落、标题上下边距、列表缩进、引用、表格、代码块和首尾元素留白 |

## 依赖评估顺序

1. [@primer/primitives](https://github.com/primer/primitives) 用于核对颜色、字体与间距。先做一份 GitHub 专用变量映射，检查对其他预设的影响。
2. [@primer/octicons-react](https://github.com/primer/octicons) 用于评估导航和工具栏图标。比较静态 SVG 输出大小、可访问名称及与现有图标的对齐情况。
3. [@primer/css](https://github.com/primer/css) 用于评估正文样式。仅在 GitHub 正文容器内试用所需规则，避免整站引入 reset。[github-markdown-css](https://github.com/sindresorhus/github-markdown-css) 是第三方备选，单独对照，避免叠加两套正文样式。
4. [@primer/react](https://primer.style/product/getting-started/react/) 仅在单个控件仍有明显差距时试用。检查 React 19 静态渲染、样式注入、严格 CSP、键盘操作与客户端体积。

实际引入前记录版本、许可证、传递依赖和构建体积变化，使用 pnpm 锁定版本。遵守 [ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md)，样式和交互留在 Node 前端层，离线构建产物不依赖 CDN。专属配置另行设计。

## 下一轮验收

- [ ] 在同一浏览器、系统字体、缩放和设备像素比下截图。保留 1440px 深色基线，再检查 375、820、2560px 与浅色模式。区分内容变化和样式偏差。
- [ ] 选同一篇 Markdown 样文分别在 GitHub 和 Texel 渲染，记录正文宽度、字号、行高、段间距及换行位置，再决定使用哪些 Primer 规则。
- [ ] 在 Playground 验证长公式、定理编号、交叉引用、Shiki 双主题、宽表格、Callout 和真实 Notebook 输出。宽内容仅在自身容器滚动。
- [ ] 检查固定 GitHub、固定 Source 和开启切换器三种构建。切换后保留阅读位置、图谱过滤条件与标签页选中状态，其他主题恢复原有语言和样式。
- [ ] 先补失败用例，再运行 [主题浏览器测试](../../tests/m37/presets.spec.js)和[独立主题包测试](../../tests/m37/themes.spec.js)。记录 Windows、Linux 验证结果和剩余差异。
