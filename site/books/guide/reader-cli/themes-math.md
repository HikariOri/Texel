---
id: ch-themes-math
---

# 输出产物、内置主题与数学渲染

简体中文 · @ref(guide-en::ch-themes-math, text="English") · @ref(guide-ja::ch-themes-math, text="日本語")

本章说明 Texel v2 的静态站点产物、阅读主题、自定义组件、本地 KaTeX 与 MathJax 数学渲染、Shiki 代码高亮和安全边界。

## 输出目录与确定性产物 {#sec-output-layout}

书籍一章一页，正文与附录位于 `books/<slug>/chapters/<章 ID>.html`，各节使用页内锚点。博客文章位于 `blog/<slug>/index.html`。执行 `texel build` 后可以看到以下文件。

```
dist/
├── index.html              # 站点首页：列出全部书籍与最新博客
├── books/
│   ├── index.html          # 全部书籍目录页
│   ├── guide/              # 《Texel 使用说明》
│   │   ├── index.html      # 全书目录
│   │   ├── parts/          # 各 Part 目录页
│   │   ├── chapters/       # 各章正文页
│   │   └── references.html # 本书参考文献（存在引用时生成）
│   └── notes/              # 《数学笔记》
├── blog/                   # 博客文章（存在博客时生成）
├── tags/                   # 全站统一标签索引
├── graph.html              # 汇总全部作品的交互式知识图谱
├── assets/                 # Vite 打包的样式、交互岛脚本、KaTeX 字体与内容寻址媒体资源
├── graph.json              # 公开图谱数据
├── graph-data.js           # 本地图谱加载入口
└── search-data.js          # 离线搜索数据
```

- **字节级确定性**：相同输入与配置下，每次构建产出的 HTML 与 JSON 字节级完全一致，适合 Git 审查与自动化 CI 校验。
- **原子发布**：构建先写入临时 staging 目录再原子切换，编译报错不会破坏已有可用站点。
- **任意静态托管兼容**：全部站内链接与资源路径均采用相对路径，可直接通过本地文件系统或 GitHub Pages 子路径部署。

## 默认主题、明暗与字体切换 {#sec-themes}

Texel 默认使用 GitHub 布局。在 `texel.config.ts` 中写 `theme: 'github'` 即可。需要定制时，将下方第一段保存为 `themes/github.config.ts`，在根配置中显式导入。公共阅读偏好放在 `reader`。

::: table {#tbl-themes caption="Texel 默认主题页面布局"}
| 页面类型 | 视觉布局 | 交互特点 |
|:---|:---|:---|
| 首页与书架 | 仓库文件列表式书架，按书展开章节 | 点击章节可以直接进入正文 |
| 博客与索引 | 文章列表和 README 风格正文 | 吸顶顶栏、文章阅读进度与可折叠目录 |
| 书籍阅读页 | 沉浸式电子书阅读壳层 | 可折叠与拖宽的左侧章节目录树、宽屏右侧本页大纲、上下章导航 |
| 知识图谱页 | 全屏交互式 Canvas 画布 | 力导向拖拽缩放、语义边色筛选、右侧富文本预览与键盘列表 |
:::

浅色模式采用纯白画布与学术蓝强调色，暗黑模式采用深炭灰画布，所有数学环境、三线表 / 普通表、Callout、代码块与图谱均随明暗模式实时联动。

## 预设和自定义主题 {#sec-custom-theme}

下一例把最新文章数量设为四篇，保留活动列表并隐藏日历。

```ts
import github from 'texel/themes/github';

export default github.configure({
  colorScheme: 'system',
  lineNumbers: true,
  categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' },
  cards: { count: 4 },
  activity: { showCalendar: false },
});
```

```ts
import { defineConfig } from 'texel';
import github from './themes/github.config';

export default defineConfig({
  theme: github,
});
```

切换集合使用 `texel/theme` 导出的 `defineThemeSet`。完整选项见 `docs/manual/12-configuration.md`。第三方与自定义主题统一使用 `texel/theme` 的 `defineTheme`（Theme API v2）与同步 Standard Schema 校验器，示例见 `examples/theme-paper` 与 `examples/custom-theme`：

```ts
import { h } from 'texel';
import { defineTheme } from 'texel/theme';

export default defineTheme({
  apiVersion: 2,
  kind: 'layout',
  id: 'field-notes',
  displayName: 'Field Notes',
  stylesheet: new URL('./theme.css', import.meta.url),
  schema: { '~standard': { version: 1, vendor: 'field-notes', validate: () => ({ value: {} }) } },
  render: () => ({
    colorScheme: 'light',
    tokens: { accent: '#00695c' },
    darkTokens: { accent: '#76e3c1' },
    components: {
      callout: ({ block, children }) =>
        h('div', { 'data-kind': block.callout_kind }, children),
    },
  }),
});
```

在仓库的 `examples/custom-theme` 中可以查看完整的书籍站点。`docs/manual/10-theme-reference.md` 列出逐套参考，`docs/spec/THEME_API_V2.md` 与 `docs/spec/THEME_SPEC.md` 定义主题接口、插槽、块组件与变量，`docs/design/THEME_IMPLEMENTATION.md` 说明实现和打包。

## 数学渲染器（KaTeX 与 MathJax 4） {#sec-math-modes}

通过 math.renderer 选择 KaTeX 或 MathJax。浏览器从站点本地加载脚本和字体，无需 CDN。MathJax 公式可右键选择 Copy to Clipboard → TeX Commands。KaTeX 使用选中复制，按 Ctrl+C 或 ⌘C。禁用 JavaScript 时显示 TeX 源码。

::: table {#tbl-math-modes caption="KaTeX 与 MathJax 4 动态排版对比"}
| 渲染器 | 产出形式与体验 | 运行时网络需求 |
|:---|:---|:---|
| `katex`（本站采用） | 浏览器输出 HTML + MathML，随站点打包本地 KaTeX 样式与字体，内置 `copy-tex`（选中公式按 `Ctrl+C` 还原 TeX） | **完全离线零 CDN** |
| `mathjax`（默认） | MathJax 4 浏览器端输出纯内联 `<svg>`，经典 LaTeX 数学字形 | **完全离线零 CDN** |
:::

```bash
# 按本站配置使用 KaTeX 构建
pnpm exec texel build --project site

# 临时切换为 MathJax 4 内联 SVG 构建
pnpm exec texel build --project site --renderer mathjax
```

## Shiki 代码高亮与安全边界 {#sec-security}

点击正文代码块右上角的“复制”，或聚焦按钮后按 Enter，即可保留缩进和换行复制代码。按钮会显示“已复制”或“复制失败”。行内代码和 Notebook 原始输出不显示复制按钮。

- **构建期多语言代码高亮**：Node.js SSG 层集成 **Shiki**（构建期直接输出浅/深双主题静态高亮 HTML，默认由主题控制配色，例如 GitHub 固定 `github-light` / `github-dark` 并提供 `lineNumbers` 开关），零客户端高亮脚本开销，悬停预览卡片内同样保持完整语法着色。
- **严格 CSP 与内容净化**：页面输出严格的 `Content-Security-Policy`（无未授权外链脚本与样式）；正文支持有限的排版标记，未允许的 HTML 标签按纯文本转义，`javascript:` 等危险链接被直接拒绝；所有用户 SVG 与 Notebook HTML 均在 Rust 引擎层经过严格白名单净化。
