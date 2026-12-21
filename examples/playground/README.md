# Texel 排版实验室

[在线体验](https://hikariori.github.io/Texel/playground/) · [语法对照](https://hikariori.github.io/Texel/playground/books/syntax/index.html) · [官网联合构建与部署](../../docs/manual/11-release.md)

[逐套主题参考](../../docs/manual/10-theme-reference.md) · [主题规范 v1](../../docs/spec/THEME_SPEC.md) · [实现与打包](../../docs/design/THEME_IMPLEMENTATION.md) · [独立主题示例](../custom-theme/README.md)

普通项目可以只写 `theme: 'github'`。实验站在 [texel.config.ts](texel.config.ts) 中选择[布局集合](themes/demo.ts)，通过 `reader` 打开示例书、语义关系和行号。[GitHub 配置](themes/github.config.ts) 单独控制分类颜色、卡片、活动区与资料。详见[配置参考](../../docs/manual/12-configuration.md)。

在仓库根目录运行 `pnpm playground`。第一次开发先按[仓库说明](../../README.md#development)安装锁定依赖并构建 texel-engine。只需要静态文件时运行 `pnpm playground:build`，发布目录是本项目的 `dist/`。

点顶栏右侧调色板选择主题，用 Tab 移动、Enter 选择、Esc 关闭。选择保存在同源浏览器。GitHub 使用固定的 Primer 字体，切回其他主题后恢复之前的字体偏好。这个站点的作者、邮箱和公开域名为演示数据。发布到自己的域名前请更新 `texel.config.ts` 的资料和 `site.url`，分享、RSS 与 Atom 都使用它。

## 语法对照

顶栏“语法对照”进入 `books/syntax/index.html`，按标题或原始标记筛选。两部分共 13 章、109 例。点具体一例直达锚点，切换主题保留当前页。每节的首个 Markdown 围栏提供可复制的源码，下面的实际正文走 Rust 编译、编号、解析引用和 React 静态渲染流程。

| 分类 | 书稿与检查范围 |
| --- | --- |
| Markdown 与 GFM | [结构和段落](books/syntax/markdown/text.md)、[行内格式](books/syntax/markdown/inline.md)、[列表和引用](books/syntax/markdown/lists.md)、[链接和脚注](books/syntax/markdown/links.md)、[代码保护区](books/syntax/markdown/code.md) |
| 提示与数学 | [11 种 Callout、6 个别名与折叠](books/syntax/extensions/callouts.md)、[公式和宏](books/syntax/extensions/math.md)、[18 种内置环境和自定义环境](books/syntax/extensions/environments.md) |
| 引用与数据 | [对象引用、关系、CSL 与文献表](books/syntax/extensions/references.md)、[GFM 对齐、三线表和网格表](books/syntax/extensions/tables.md) |
| 媒体和交互 | [图片与图组](books/syntax/extensions/figures.md)、[本地视频和外部嵌入](books/syntax/extensions/media.md)、[嵌套及同步标签页](books/syntax/extensions/tabs.md) |

范围依据 [Markdown 事件](../../crates/parser/src/markdown.rs)、[容器属性](../../crates/parser/src/attributes.rs)、[环境与提示类型](../../crates/core/src/model.rs)、[块与行内渲染](../../packages/texel/src/ssg/blocks.tsx)。按 Texel 语法类别覆盖，公式选取常见结构，不枚举第三方 TeX 宏包的每个命令。开放有限的排版标记，其他原始 HTML 按文本展示。脚注集中在页尾。预览来源按章节距离自动选择，正文显示语义关系，文献卡片逐条列出定位信息。标签页数字索引从 0 开始。Notebook 输出单独见下方积分章。

## 阅读路线

| 入口 | 观察重点 |
| --- | --- |
| [三叶结](blogs/knots/index.md) | 首页插图的参数方程、证明、跨作品引用、悬浮预览、灯箱 |
| [行波](blogs/waves/index.md) | 本地 WebM、同步选项卡与代码复制。切换主题后继续阅读同一个选项卡 |
| [采样](blogs/sampling/index.md)与[矩阵](books/notes/algebra/matrices.md) | 带边框表格、跨列图组、子图与图注 |
| [数学分析与代数](books/notes/index.md) | 分部、章、附录、CSL 文献、数学环境和自定义 technique。第 3 章读取已保存的 Notebook 输出，第 6 章集中展示 GFM、脚注、表格与公式 |
| [线性代数](books/algebra/index.md) | 直接编排章节，沿谱定理跳到博客中的奇异值分解，再查看反向链接 |
| [英文](blogs/difference/index.md)与[日文](blogs/circle/index.md) | 作品语言、提示块、可折叠内容与主题选择器的本地化 |
| [渲染管线](blogs/rendering-pipeline/index.md) | Sketchfab、Desmos 和 YouTube 只在点击加载后联网 |
| 顶栏和关于页 | 搜索、图谱局部与全局视图、力参数、归档、分类、系列、标签、作者统计和订阅 |

首页和文章封面是本地绘制的 SVG。书籍、Notebook、部分博客与媒体复用了本仓库的 [textbook](../textbook)、[site](../site) 和[官方站](../../site)样例，并按阅读路线改编。构建不执行 Notebook。示例使用 KaTeX，改成 MathJax 后需要重新构建。

## 主题参考与取舍

前九个名称没有唯一指定的上游。下列链接记录实际选用的风格参考。七个 Hexo 项目以指定仓库为准，GitHub 参考公开的 Primer 项目。所有预设在 Texel 里独立实现，共用编译结果，不打包上游代码、字体或演示素材。

| 预设 ID | 参考 | 在本站的表现 |
| --- | --- | --- |
| folio | [al-folio](https://github.com/alshedivat/al-folio) | 学术主页，以参数曲线引入近期文章和分册书架 |
| atlas | [Atlas](https://themeforest.net/item/atlas-creative-magazine-news-blogger-theme/36329659) | 杂志头条与双列次要文章，书架作侧栏 |
| kami | [Mix Space Kami](https://github.com/mx-space/kami) | 轻快的彩色扁平版面，圆形缩略图与交替图文 |
| codex | [Hugo Codex](https://github.com/jakewies/hugo-theme-codex) | 居中介绍，窄栏标题和日期索引 |
| bloom | [Ghost Bloom](https://storiedthemes.com/docs/bloom/) | 图片卡片网格和独立文章目录 |
| frost | [Frost](https://frostwp.com/) | 模块化首页、左置书架与半透明阅读面板 |
| riso | [Ghost Riso](https://forum.ghost.org/t/free-riso-a-whimsical-theme-for-personal-and-hobby-blogs/64403) | 双墨色印刷效果、错位阴影和图文反排 |
| gazette | [Starter Gazette](https://wordpress.org/themes/starter-gazette/) | 报头、双栏文章、黑白头图和衬线标题 |
| claude | [Typora Claude](https://theme.typora.io/theme/Claude/) | 暖纸色、细边线、明暗阅读与文件树 |
| github | [Primer React](https://github.com/primer/react) | 仓库文件列表、可直接进入的章节树、右侧资料和 README 式正文 |
| next | [NexT](https://github.com/next-theme/hexo-theme-next) | 黑白站名栏、左侧目录与居中标题 |
| butterfly | [Butterfly](https://github.com/jerryc127/hexo-theme-butterfly) | 大幅题图、作者侧栏和交替封面 |
| 3-hexo | [3-hexo](https://github.com/yelog/hexo-theme-3-hexo) | 分类、可按标题或标签检索的文章列表、正文三栏联动 |
| icarus | [Icarus](https://github.com/ppoffice/hexo-theme-icarus) | 左侧资料、中间文章流和右侧书籍章节组件 |
| fluid | [Fluid](https://github.com/fluid-dev/hexo-theme-fluid) | 宽页眉与上浮阅读面板 |
| cactus | [Cactus](https://github.com/probberechts/hexo-theme-cactus) | 等宽排版、日期前置、紧凑文本索引 |
| material | [Material](https://github.com/iblh/hexo-theme-material) | 分块页头、带阴影的通栏媒体卡片与高对比操作按钮 |

这些布局保留 Texel 的学术编号、公式、图谱与离线交互。外部评论、分析服务和第三方主题插件不随站点加载。
