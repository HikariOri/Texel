# 07 输出、主题与离线

**简体中文** · [English](en/07-output-themes.md) · [日本語](ja/07-output-themes.md)

## 输出结构

```
dist/html/
  index.html  graph.html  references.html
  parts/  chapters/  pages/          每个 Part / Chapter / Section 一页
  assets/                            本地样式、脚本、图谱渲染脚本、图片等资源
  graph.json  search.json  symbols.json  resolved.json  ir.json  manifest.json
```

上图是 v1 书籍的输出。v2 书籍采用[一章一页](09-publication.md#一章一页)，正文放在 `chapters/<章 ID>.html`，各节使用页内锚点。

`graph.json`、`search.json`、`symbols.json` 是公开的机器可读产物；`manifest.json` 列出所有文件。相同输入得到字节级相同的输出。可直接用文件系统打开（`file://`），或放到任意静态服务器。

## 默认主题、明暗模式与字体切换

- 当前内置唯一默认主题 `default`（通过 `texel.toml` 的 `[theme].name` 或命令行 `--theme` 指定；未列出的主题名报 `E0001` / `E0002`）。
- 浅色模式采用极简纯白画布（`#ffffff` + 克制蓝 `#2563eb`），暗黑模式采用深邃中性炭（`#0c0c0e` + 柔蓝 `#60a5fa`）；默认跟随系统 `prefers-color-scheme`，顶栏图标按钮可手动切换并保存在 `localStorage`（键 `texel-theme`）。
- 顶栏字体按钮支持在无衬线（默认）与衬线正文间实时切换并持久化（键 `texel-font`）；站点全页共享统一 `76rem` 吸顶顶栏、全局导航与顶部阅读进度条，移动端自动收拢为单行顶栏加折叠导航抽屉。
- 首页、书架、博客列表、博客文章、归档、标签与关于页全部采用统一的 `45rem` 居中极简单栏排版（文章提供可折叠内联目录）；仅书籍正文保留可折叠、可拖动调宽的左侧章节目录树（宽屏多节章页右侧提供极简吸顶「本页目录」）。前端样式与交互组件由仓库内 `web/`（Vite + React + Tailwind）工程编译后静态嵌入 CLI，读者离线打开无需 Node.js。
- 公式、代码、表格、Callout 与图谱都随明暗主题自动适配；没有 JavaScript 时仍按系统偏好显示。
- 数学环境按语义族区分颜色（概念设定青绿、核心定理蓝、例题方法翠绿、算法紫、习题琥珀橙、猜想与反例玫瑰红、证明/解答/注中性灰），并与知识图谱节点配色保持一致。

## 数学渲染

**离线分发含公式的站点，选静态 MathJax。** 默认的动态模式把排版留给读者的浏览器。构建过程不会下载公式依赖，阅读时能否断网取决于以下组合。

| renderer | mode | 构建端 | 浏览器阅读公式时 |
|---|---|---|---|
| `mathjax` | `dynamic`（默认） | 无需 Node.js | 从 jsDelivr 加载引擎、字体组件和右键菜单 |
| `katex` | `dynamic` | 无需 Node.js | 从 jsDelivr 加载引擎、样式、字体和 `copy-tex` |
| `mathjax` | `static` | 本地 Node.js、worker 和数学包 | 直接显示内联 SVG，公式无需脚本或 CDN |
| `katex` | `static` | 本地 Node.js、worker 和数学包 | 已生成 HTML 与 MathML，仍从 jsDelivr 加载样式、字体和 `copy-tex` |

MathJax 默认字体在 v1 为 `tex`，v2 为 `newcm`。KaTeX 的 `copy-tex` 支持选中公式后复制 TeX 源码。图谱渲染脚本、搜索数据和主题脚本随站点发布。

### 构建离线公式

发行包和源码均提供 `workers/math/render_math.mjs` 与依赖锁文件。请另备 Node.js 和 pnpm。在解压目录或源码根目录运行 `pnpm install --frozen-lockfile --ignore-scripts`。单独安装 CLI 时，可把 `TEXEL_MATH_WORKER` 指向已备好依赖的可信脚本。

```sh
texel build --project examples/textbook --renderer mathjax --math-mode static
```

打开 `examples/textbook/dist/html/index.html`。静态公式缓存在 `.texel/cache/math/`。需要预编译而缺少依赖时，构建会报错。仅运行 `check` 不能验证静态排版。

## 代码语法高亮

正文代码块右上角有“复制”按钮。点击或聚焦后按 Enter 可复制代码，保留缩进和换行。按钮会短暂显示“已复制”或“复制失败”。若浏览器禁止写入剪贴板，可手动选中代码复制。行内代码和 Notebook 输出没有此按钮。

- 带语言标记的围栏代码块与 Notebook 代码单元均在构建期由内置 Rust 高亮器静态着色（零额外 JS、零外网请求、悬停预览卡片内同样生效），并自动适配所有内置主题的 light / dark 配色；无语言标记或缩进代码块保持纯文本输出。

## 安全与离线

- CSP 限制资源来源。需要在线公式资源时，允许从 `cdn.jsdelivr.net` 加载脚本、样式与字体。
- 原始 HTML 作为文本输出，`javascript:` 等危险链接被拒绝，SVG 与 notebook HTML 会净化。
- 编译器不改写笔记，拒绝越界的项目文件和符号链接。显式执行的 Notebook 代码拥有当前用户的权限，可能读写其他文件或访问网络。

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)

v2 与 v1 共享唯一默认主题 `default` 与三线表排版。表头默认与内容左对齐，数字列可用 `---:` 靠右，居中列用 `:---:`。
