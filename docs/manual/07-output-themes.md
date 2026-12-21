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

相同输入得到确定性的静态输出，可直接部署到 GitHub Pages、任意静态托管或通过 `texel preview` 本地预览。中间纯数据 IR 产物存放在 `.texel/ir/`（`site-ir.json`、`graph.json`、`search.json`、`diagnostics.json`、`assets-manifest.json`）。

## 主题、表格样式与 Token 定制

在 `texel.config.ts` 中写 `theme: 'github'` 即可。需要定制时，像[实验站](../../examples/playground/texel.config.ts)一样导入[本地主题模块](../../examples/playground/theme/playground.ts)，在模块中维护下面的选项。已有的内联对象仍然可用。

- 主题模块可以配置以下字段：
  - `theme.colorScheme`：`'system'`（默认） | `'light'` | `'dark'`，浅色采用纯白画布 + 克制蓝强调色，暗黑采用中性炭画布 + 柔蓝强调色，支持顶栏按钮切换并持久化至 `localStorage`。
  - `theme.fontFamily`：`'sans'`（默认） | `'serif'`，支持顶栏一键切换正文无衬线/衬线字体。
  - `theme.table.style`：`'three-line'`（学术三线表，默认） | `'normal'`（完整网格边框表），且任意单个表格均可通过 `::: table {style="normal"}` 或 `style="three-line"` 独立覆写。
  - `theme.tokens`：可覆盖任意三层 CSS 变量（如 `{ accent: '#0f766e' }`）。
- 默认 GitHub 布局在首页按文件列表展示文章与书架。书籍正文提供可拖宽的章节树与宽屏目录。首页、文章、书架、书籍与图谱共享所选布局和配色。
- GitHub 顶栏头像按 32 × 32 像素显示，主题会在图片外绘制 1 像素圆环，头像文件无需预留边框。
- GitHub 首页文章卡片的简体中文标题使用中等字重。若中文站点中有英文文章，在文章 Frontmatter 声明 `lang: en` 即可保留英文标题的 600 字重。
- GitHub 首页卡片的色点表示一级分类。例如 `categories: [数学, 几何]` 使用「数学」的颜色。在 `theme` 中写入 `categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' }` 可指定颜色。其余分类按名称自动取色，未分类显示灰色。
- 在 `texel dev` 运行期间，修改 `theme.*`、`site.*` 或 `i18n.*` 会直接跳过 Rust 引擎实现毫秒级重渲染。

## 试用 18 套布局

官网、脚手架和未指定布局的项目都使用 GitHub。实验站首次打开也使用 GitHub，之后沿用读者已保存的有效选择。原先使用 `theme.name` 的项目请改用 `theme.preset`，可从主题参考中选取布局。

[主题参考与自定义实战](10-theme-reference.md)逐套介绍首页、章节排版、动效与适用内容。[潮汐手记](../../examples/custom-theme/README.md)演示了独立的页面插槽与块渲染组件。接口约定见[主题规范 v1](../spec/THEME_SPEC.md)。

在仓库根目录运行 `pnpm playground`，打开终端打印的网址。点右上角调色板，在同一页比较主题，按 Esc 关闭。手机上也能从顶栏打开选择器。选择保存在同源浏览器，禁用存储时仅本页生效。详见[实验站、参考来源与阅读路线](../../examples/playground/README.md)。

在主题模块中设置 `preset: 'github', switcher: true` 即可默认展示 GitHub 并允许切换。预设沿用同一份内容、公式引擎和地址。图谱页展开“图谱布局”可以调整连线距离等参数。

## 逐例对照排版

在仓库根运行 `pnpm playground`，打开顶栏“语法对照”。输入 `[!tip]`、`@ref` 或“三线表”筛选。点类别名进入整章，点具体示例直达该节。左侧可复制源码，右侧可折叠提示块、切换标签页和查看引用。手机上先显示源码，随后显示结果。勾选“仅看效果”可用整行宽度看表格、长公式或图组。

自己的书可设置 `theme.exampleBook` 为书籍目录名。每节先用四个反引号围出 `markdown` 代码块，再紧接相同的正文。对照页以书稿中的代码块为准，改动时要同步两处。一级、二级标题分别由章名和节名显示。含公式宏、文献或跨章引用的例子需要保留相应项目配置与目标。参见[示例书稿](../../examples/playground/books/syntax/index.md)。

## 引用卡片和关系

默认 `theme.previewSource: 'auto'` 在同章隐藏来源、同书显示章名、跨书显示书名与章名，引用博客时显示文章标题。改成 `'always'` 总是显示完整来源，`'never'` 总是隐藏。调试时可打开 `theme.previewIds`。打开 `theme.showRelations` 可在对象下方展示依赖、相关、证明等链接。

脚注在正文末尾依次编号，可悬停预览、点击跳转或使用 ↩ 返回。数字引文可能被 CSL 压缩成区间，悬浮卡片仍按原输入列出每一条及定位信息。若希望更换正文引文格式，可通过 `bibliography.style` 选择 `apa`、`ieee` 或指定本地 CSL 文件。

## 全离线数学渲染（零强制 CDN）

通过 math.renderer 选择 KaTeX 或 MathJax。浏览器从站点本地加载脚本和字体，无需 CDN。MathJax 公式可右键选择 Copy to Clipboard → TeX Commands。KaTeX 使用选中复制，按 Ctrl+C 或 ⌘C。禁用 JavaScript 时显示 TeX 源码。

## Shiki 双主题代码高亮

- 构建期通过 `shiki` 为带语言标记的围栏代码块与 Notebook 代码单元静态生成 `--shiki-light` / `--shiki-dark` 双主题配色（默认 `github-light` / `github-dark`，可在 `theme.code.theme` 配置），零客户端高亮脚本。
- 客户端在代码块顶部显示语言和“复制”按钮，未标明语言时显示 text。可设置 `theme.code.lineNumbers: true` 在代码左侧显示行号。复制结果不带行号。Notebook 终端输出保留原样。

## 严格安全与 CSP

- GitHub 布局通过 HTTP(S) 切换站内顶栏标签时，蓝条表示页面正在加载。顶栏保持不动，可用前进和后退键切换。直接打开本地文件、关闭 JavaScript 或加载失败时仍可使用普通链接。
- 静态页面默认输出严格 CSP。支持 GitHub 标签导航的页面使用 `connect-src 'self'` 读取本站 HTML，其他页面使用 `connect-src 'none'`。脚本、样式和字体均无需外网。
- 正文仅支持[写作手册](03-writing.md)列出的安全标记，其余原始 HTML 按纯文本转义。`javascript:` 等危险协议被拒绝，SVG 与 Notebook HTML 输出均经白名单净化。
- 编译器除显式 `texel format --write` 外绝不修改用户源文件，拒绝符号链接与项目根越界访问。
