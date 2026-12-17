---
id: ch-overview
---

# 项目简介

简体中文 · @ref(guide-en::ch-overview, text="English") · @ref(guide-ja::ch-overview, text="日本語")

你正在阅读的这份文档站点，本身就是由 **Texel** 编译生成的静态 HTML 站点。

**Texel** 是一个纯命令行的静态数学出版工具链：底层 Rust 引擎（`texel-engine`）负责解析结构化 Markdown（CommonMark + GFM + 数学扩展）与 Jupyter Notebook（`.ipynb`），完成自动编号、交叉引用、BibTeX / CSL 参考文献、安全净化与知识图谱构建并输出确定性 JSON；上层 Node.js 前端（React 19 SSG + Vite 8 + Tailwind 4）负责预编译数学公式（KaTeX / MathJax）、Shiki 代码语法高亮、样式主题、i18n 与离线静态站点生成。

本站默认使用构建期静态 KaTeX（零运行时 CDN 依赖，自带 `copy-tex`），也可通过 `texel.config.ts` 或 `--renderer mathjax` 切换为静态 MathJax 4 内联 SVG。详见 @sec-math-modes。

![Texel 编译管线示意图](assets/texel-pipeline.svg){#fig-texel-pipeline width="96%" align="center" caption="Texel 从源文件到静态 HTML 与知识图谱的编译管线"}

## 为什么选择 Texel {#sec-why-texel}

在整理数学课程笔记、科研推导与实验 Notebook 时，普通静态博客生成器往往把数学环境、交叉引用与图谱留给零散插件，导致编号容易错乱、跨页引用断裂、重构章节后链接失效。Texel 借鉴 LaTeX 的严谨排版思想 [@knuth1984]，从编译器层面统一解决这些问题：

::: property {#prop-texel-core title="Texel 的核心设计原则"}
1. **纯 CLI 与前后端分离架构**：不捆绑任何桌面 GUI；Rust 引擎零 HTML/CSS，专注确定性文档解析、编号、引用与图谱 IR；Node.js 层借助现代 npm 生态（React 19、KaTeX、MathJax、Shiki、Tailwind 4）负责渲染与交互。
2. **源码只读与安全边界**：构建过程绝不修改用户源文件，拒绝符号链接与越界路径；原始 HTML 与 SVG 经过严格净化；Notebook 默认只读已有输出，绝不自动执行未信任代码。
3. **跨页可重构的语义引用**：作者只需为定义、定理、公式、图表编写稳定语义 ID（如 `@thm-ftc`），无论如何移动章节，编号与链接都会自动重新计算并校验。
4. **即开即用的现代阅读体验**：统一极简学术排版与浅/深色切换、无衬线/衬线字体切换、富文本悬浮预览、分组反向链接、跳转高亮、图片灯箱与 Obsidian 风格的交互式力导向知识图谱。
:::

## 核心能力一览 {#sec-feature-matrix}

::: table {#tbl-feature-matrix caption="Texel 核心功能与阅读器特性总览"}
| 能力域 | 核心特性 | 对应文档与实时演示 |
|:---|:---|:---|
| 笔记与文档源 | CommonMark + GFM + 18 种内置数学环境 + 声明式自定义环境 + `.ipynb` | @ch-writing、@ch-notebooks |
| 书籍、博客与站点 | `texel.config.ts` + Markdown YAML Frontmatter 组织多本书籍与博客 | @ch-config |
| 自动编号与引用 | 跨页、前向与跨作品的 `@id` / `@ref` / `@refs` 引用、BibTeX / CSL 文献 | @ref(notes::ch-limits)、@ref(notes::ch-derivative) |
| 数学公式渲染 | KaTeX（默认）与 MathJax 4，由 npm 包在构建期预编译，零 CDN 离线可用 | @ch-themes-math、@ref(notes::eq-rot-det) |
| 知识图谱与搜索 | 原生 Canvas 力导向图、语义边色、反向链接、中文 / Unicode 离线搜索 | @ch-graph-search、@ref(notes::sec-groups) |
| 富媒体阅读体验 | Shiki 构建期多语言代码高亮、富文本悬浮预览、锚点跳转高亮、图片灯箱 | @ref(notes::alg-diff)、@ref(notes::fig-transforms)、@ref(notes::ch-markdown) |
| 工程与发布 | 原子 staging 发布、字节级确定输出、GitHub Pages 自动部署 | @ch-quickstart、@ch-cli-diagnostics |
:::

## 如何浏览本站 {#sec-how-to-read}

本站是一个包含多本书籍的 Texel 站点，首页列出指南与示例教材，你现在就可以直接体验 Texel 的全部交互特性：

- **《Texel 使用说明》**（本书）：项目说明、安装与快速开始、配置文件详解、写作语法、Notebook 工作流、图谱与主题说明以及 CLI / 诊断码速查。
- **《数学笔记》**：仓库示例 `examples/textbook` 的原样副本，覆盖极限与连续、导数与算法、Jupyter Notebook（@ref(notes::sec-ftc)）、群论语义图谱（@ref(notes::sec-groups)）、矩阵与多图布局（@ref(notes::sec-matrices)），以及集中展示 CommonMark、GFM 与 Texel 全部排版特性的语法全览（@ref(notes::ch-markdown)）。

本书指向示例书的链接使用跨作品引用 `@ref(notes::id)`，写法见 @sec-refs-cites。

::: remark
**立刻试试交互特性**：
- 将鼠标悬停在本页任意蓝色交叉引用（例如 @ref(notes::thm-ftc)、@ref(notes::alg-diff)、@ref(notes::tbl-derivatives)、@ref(notes::fig-transforms)）上，即可查看完整渲染公式、高亮代码、三线表与插图的富文本预览卡片。
- 点击右上角导航栏的「**图谱**」可打开交互式知识图谱，点击「**搜索**」可离线检索两本书的定理、公式与章节，点击「**浅色 / 深色**」可即时切换明暗配色。
- 点击 @fig-texel-pipeline 任意位置可打开内置灯箱放大查看。
:::
