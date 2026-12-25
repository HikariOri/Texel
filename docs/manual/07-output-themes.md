# 07 输出、主题与全离线渲染

**简体中文** · [English](en/07-output-themes.md) · [日本語](ja/07-output-themes.md)

## 输出结构

```text
dist/
  index.html  graph.html
  books/
    index.html
    <slug>/index.html  parts/<part>.html  chapters/<ch>.html  references.html
  blog/
    index.html  archives/index.html  <slug>/index.html
  tags/index.html  about/index.html
  graph.json  graph-data.js  search-data.js
  assets/                            本地样式、交互岛、Shiki/公式字体与内容哈希媒体
```

相同输入得到确定性的静态输出，可直接部署到 GitHub Pages、任意静态托管或通过 `texel preview` 本地预览。编译器在发布前自动裁剪所有未被页面、脚本、样式或订阅源引用的无用文件（包括未启用图谱/公式/默认图标、草稿独占资源、未引用的主题或品牌图片等），并对主题样式表、图谱画布脚本与 `graph.json` 压缩输出以尽量缩小产物（详见 [ADR 0103](../adr/0103-prune-unused-output-assets.md)）。中间纯数据 IR 产物存放在 `.texel/ir/`（`site-ir.json`、`graph.json`、`search.json`、`diagnostics.json`、`assets-manifest.json`）。

## 主题与视觉样式定制

在 `texel.config.ts` 写 `theme: 'github'` 即可。需要定制时显式导入[主题配置](../../examples/playground/themes/github.config.ts)。明暗方案（`colorScheme`）、代码行号（`lineNumbers`）与表格边框风格均由主题自身管理；`exampleBook`、`previewSource`、`previewIds`、`showRelations` 直接平铺在配置顶层，详见[完整参考](12-configuration.md)。

- GitHub 主题通过 `github.configure({ colorScheme, lineNumbers, ... })` 控制初始明暗（默认 `'system'`，浏览器保存的读者偏好优先）与代码行号（默认 `false`），表格统一采用 Primer 网格边框与隔行底色（学术/出版主题默认三线表）。
- 默认 GitHub 布局的首页显示最新文章与贡献动态；**Books**、**Posts**、**Archives**、**Categories**、**Series**、**Tags** 与 **About** 沿用统一的 1216px 双栏个人页（桌面端左侧作者资料栏稳定对齐，列表页提供离线关键词搜索、年份/分类/主题筛选与排序并支持无 JS 回退），分别以 Repositories 列表、Commits 时间轴、目录树浏览器、有序系列卡片、同步筛选标签卡片与 `about.md` 文档框呈现；配置 `graph: { enabled: true }` 时开启 **Graph** 知识图谱（默认关闭），采用统一的 Primer 工具栏、画布与侧栏预览卡片。文章详情页在宽屏采用双栏 README 文档框 + 右侧 `About` 资料栏与粘性滚动联动目录（窄屏自动恢复行内元信息与折叠目录），书籍正文采用 GitHub 文件树章节导航、顶部路径条、宽屏目录与 Primer 语义化正文/学术块样式。首页、文章、书架、书籍与图谱共享所选布局和配色。
- GitHub 顶栏头像按 32 × 32 像素显示，主题会在图片外绘制 1 像素圆环，头像文件无需预留边框。
- GitHub 首页文章卡片可整卡点击，只有鼠标移到标题文字上才出现蓝色下划线和手型指针。简体中文标题使用中等字重。若中文站点中有英文文章，在文章 Frontmatter 声明 `lang: en` 即可保留英文标题的 600 字重。
- GitHub 首页卡片与列表页的色点表示一级分类。例如 `categories: [数学, 几何]` 使用「数学」的颜色。在 `github.configure` 的选项中写入 `categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' }` 可指定颜色。其余分类按名称自动取色，未分类显示灰色。
- 在 `texel dev` 运行期间，更改主题和顶层阅读选项后，引擎输入相同则复用编译数据。

## 试用 18 套布局

官网、脚手架和未指定布局的项目都使用 GitHub。实验站首次打开也使用 GitHub，之后沿用读者已保存的有效选择。

[主题参考与自定义实战](10-theme-reference.md)逐套介绍首页、章节排版、动效与适用内容。[潮汐手记](../../examples/custom-theme/README.md)演示了 Theme API v2 的页面插槽与块渲染组件。接口约定见 [Theme API v2](../spec/THEME_API_V2.md) 与[主题规范](../spec/THEME_SPEC.md)。

在仓库根目录运行 `pnpm playground`，打开终端打印的网址。点右上角调色板，在同一页比较主题，按 Esc 关闭。手机上也能从顶栏打开选择器。选择保存在同源浏览器，禁用存储时仅本页生效。详见[实验站、参考来源与阅读路线](../../examples/playground/README.md)。

需要让读者切换多个内置布局时，使用 `defineThemeSet({ initial: github, alternatives: ['folio', 'source', ...] })`（详见[实验站集合](../../examples/playground/themes/demo.ts)）。预设沿用同一份内容、公式引擎和地址。开启 `graph: { enabled: true }` 后，图谱页展开“图谱布局”可以调整连线距离等参数。

## 逐例对照排版

在仓库根运行 `pnpm playground`，打开顶栏“语法对照”。输入 `[!tip]`、`@ref` 或“表格”筛选。点类别名进入整章，点具体示例直达该节。左侧可复制源码，右侧可折叠提示块、切换标签页和查看引用。手机上先显示源码，随后显示结果。勾选“仅看效果”可用整行宽度看表格、长公式或图组。

自己的书可在配置顶层设置 `exampleBook` 为书籍目录名。每节先用四个反引号围出 `markdown` 代码块，再紧接相同的正文。对照页以书稿中的代码块为准，改动时要同步两处。一级、二级标题分别由章名和节名显示。含公式宏、文献或跨章引用的例子需要保留相应项目配置与目标。参见[示例书稿](../../examples/playground/books/syntax/index.md)。

## 引用卡片和关系

顶层默认 `previewSource: 'auto'` 在同章隐藏来源、同书显示章名、跨书显示书名与章名，引用博客时显示文章标题。改成 `'always'` 总是显示完整来源，`'never'` 总是隐藏。调试时可打开顶层 `previewIds`。打开顶层 `showRelations` 可在对象下方展示依赖、相关、证明等链接。

脚注在正文末尾依次编号，可悬停预览、点击跳转或使用 ↩ 返回。数字引文可能被 CSL 压缩成区间，悬浮卡片仍按原输入列出每一条及定位信息。若希望更换正文引文格式，可通过 `bibliography.style` 选择 `apa`、`ieee` 或指定本地 CSL 文件。

## 全离线数学渲染（零强制 CDN）

通过 `math.renderer` 选择 KaTeX 或 MathJax。浏览器从站点本地加载脚本和字体，无需 CDN。MathJax 公式可右键选择 Copy to Clipboard → TeX Commands。KaTeX 使用选中复制，按 Ctrl+C 或 ⌘C。禁用 JavaScript 时显示 TeX 源码。

## Shiki 双主题代码高亮

- 构建期通过 `shiki` 为带语言标记的围栏代码块与 Notebook 代码单元静态生成 `--shiki-light` / `--shiki-dark` 双主题配色（内置预设采用 `github-light` / `github-dark`，自定义 v2 主题可在 `StylePlan.code.theme` 指定），零客户端高亮脚本。
- 客户端在代码块顶部显示语言和“复制”按钮，未标明语言时显示 text。GitHub 主题可在 `github.configure({ lineNumbers: true })` 开启左侧行号（自定义 v2 主题可在 `StylePlan.code.lineNumbers` 控制）。复制结果不带行号。Notebook 终端输出保留原样。

## 严格安全与 CSP

- GitHub 布局通过 HTTP(S) 切换站内顶栏标签时，蓝条表示页面正在加载。顶栏保持不动，可用前进和后退键切换。直接打开本地文件、关闭 JavaScript 或加载失败时仍可使用普通链接。
- 静态页面默认输出严格 CSP。支持 GitHub 标签导航的页面使用 `connect-src 'self'` 读取本站 HTML，其他页面使用 `connect-src 'none'`。脚本、样式和字体均无需外网。
- 正文仅支持[写作手册](03-writing.md)列出的安全标记，其余原始 HTML 按纯文本转义。`javascript:` 等危险协议被拒绝，SVG 与 Notebook HTML 输出均经白名单净化。
- 编译器除显式 `texel format --write` 外绝不修改用户源文件，拒绝符号链接与项目根越界访问。
