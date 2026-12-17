---
id: ch-themes-math
---

# 输出产物、内置主题与数学渲染

简体中文 · @ref(guide-en::ch-themes-math, text="English") · @ref(guide-ja::ch-themes-math, text="日本語")

本章说明 Texel v2 的确定性静态站点产物结构、统一极简主题与排版特性、构建期 KaTeX / MathJax 数学渲染，以及 Shiki 代码高亮与安全边界。

## 输出目录与确定性产物 {#sec-output-layout}

书籍一章一页，正文位于 `books/<id>/chapters/<章 ID>.html`，各节使用页内锚点，附录位于 `books/<id>/pages/<附录 ID>.html`；博客文章位于 `articles/<slug>/index.html`。执行 `texel build` 后生成以下结构：

```
dist/
├── index.html              # 站点首页：列出全部书籍与最新博客
├── books/
│   ├── index.html          # 全部书籍目录页
│   ├── guide/              # 《Texel 使用说明》
│   │   ├── index.html      # 全书目录
│   │   ├── parts/          # 各 Part 目录页
│   │   ├── chapters/       # 各章正文页
│   │   ├── references.html # 本书参考文献（存在引用时生成）
│   │   └── graph.html      # 本书知识图谱
│   └── notes/              # 《数学笔记》，另有 pages/ 存放附录
├── articles/               # 博客文章（存在博客时生成）
├── tags/                   # 全站统一标签索引
├── graph.html              # 汇总全部作品的交互式知识图谱
├── assets/                 # Vite 打包的样式、交互岛脚本、KaTeX 字体与内容寻址媒体资源
└── data/                   # graph.json / search.json / ir.json / manifest.json 等确定性 JSON
```

- **字节级确定性**：相同输入与配置下，每次构建产出的 HTML 与 JSON 字节级完全一致，适合 Git 审查与自动化 CI 校验。
- **原子发布**：构建先写入临时 staging 目录再原子切换，编译报错不会破坏已有可用站点。
- **任意静态托管兼容**：全部站内链接与资源路径均采用相对路径，可直接通过本地文件系统或 GitHub Pages 子路径部署。

## 默认主题、明暗与字体切换 {#sec-themes}

Texel 内置统一默认主题 `default`（基于 React 19 SSG + Tailwind CSS 4 构建），原生支持系统自动明暗与手动切换（`localStorage["texel-theme"]`）以及无衬线 / 衬线正文切换（`localStorage["texel-font"]`）：

::: table {#tbl-themes caption="Texel 默认主题页面布局"}
| 页面类型 | 视觉布局 | 交互特点 |
|:---|:---|:---|
| 首页 / 书架 / 博客列表 / 博客正文 / 标签 / 归档 / 关于 | 统一 `45rem` 单栏极简阅读布局 | 共享 `76rem` 吸顶顶栏、阅读进度条、博客正文内嵌可折叠目录 |
| 书籍阅读页 | 沉浸式电子书阅读壳层 | 可折叠与拖宽的左侧章节目录树、宽屏右侧本页大纲、上下章导航 |
| 知识图谱页 | 全屏交互式 Canvas 画布 | 力导向拖拽缩放、语义边色筛选、右侧富文本预览与键盘列表 |
:::

浅色模式采用纯白画布与学术蓝强调色，暗黑模式采用深炭灰画布，所有数学环境、三线表 / 普通表、Callout、代码块与图谱均随明暗模式实时联动。

## 数学渲染器（KaTeX 与 MathJax 4） {#sec-math-modes}

Texel v2 通过 pnpm 引入现代 `katex` 与 `mathjax` npm 包，在构建期由 Node.js SSG 层直接预编译所有数学公式（零运行时 CDN 依赖，真正离线可用），可通过 `texel.config.ts` 的 `math.renderer` 或 CLI `--renderer` 切换：

::: table {#tbl-math-modes caption="KaTeX 与 MathJax 4 静态预编译对比"}
| 渲染器 | 产出形式与体验 | 运行时网络需求 |
|:---|:---|:---|
| `katex`（默认，本站采用） | 构建期输出静态 HTML + MathML，随站点打包本地 KaTeX 样式与字体，内置 `copy-tex`（选中公式按 `Ctrl+C` 还原 TeX） | **完全离线零 CDN** |
| `mathjax` | MathJax 4 构建期输出纯内联 `<svg>`，经典 LaTeX 数学字形，零浏览器端排版抖动 | **完全离线零 CDN** |
:::

```bash
# 使用默认静态 KaTeX 构建
pnpm exec texel build --project site

# 临时切换为静态 MathJax 4 内联 SVG 构建
pnpm exec texel build --project site --renderer mathjax
```

## Shiki 代码高亮与安全边界 {#sec-security}

点击正文代码块右上角的“复制”，或聚焦按钮后按 Enter，即可保留缩进和换行复制代码。按钮会显示“已复制”或“复制失败”。行内代码和 Notebook 原始输出不显示复制按钮。

- **构建期多语言代码高亮**：Node.js SSG 层集成 **Shiki**（支持浅/深双主题，可在 `texel.config.ts` 中配置 `theme.code.themeLight` 与 `theme.code.themeDark`），构建期直接输出静态高亮 HTML，零客户端高亮脚本开销，悬停预览卡片内同样保持完整语法着色。
- **严格 CSP 与内容净化**：页面输出严格的 `Content-Security-Policy`（无未授权外链脚本与样式）；正文中的原始 HTML 标签按纯文本转义，`javascript:` 等危险链接被直接拒绝；所有用户 SVG 与 Notebook HTML 均在 Rust 引擎层经过严格白名单净化。
