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

- 全部视觉样式完全归属前端 `texel.config.ts` 的 `theme` 字段（Rust 引擎不持有任何 HTML/CSS/JS）：
  - `theme.colorScheme`：`'system'`（默认） | `'light'` | `'dark'`，浅色采用纯白画布 + 克制蓝强调色，暗黑采用中性炭画布 + 柔蓝强调色，支持顶栏按钮切换并持久化至 `localStorage`。
  - `theme.fontFamily`：`'sans'`（默认） | `'serif'`，支持顶栏一键切换正文无衬线/衬线字体。
  - `theme.table.style`：`'three-line'`（学术三线表，默认） | `'normal'`（完整网格边框表），且任意单个表格均可通过 `::: table {style="normal"}` 或 `style="three-line"` 独立覆写。
  - `theme.tokens`：可覆盖任意三层 CSS 变量（如 `{ accent: '#0f766e' }`）。
- 首页、书架、博客列表、博客文章（内置可折叠目录）、归档、标签与关于页全部统一为 `45rem` 居中极简单栏；仅书籍正文提供可折叠/拖宽左侧章节树与宽屏右侧吸顶目录。
- 在 `texel dev` 运行期间，修改 `theme.*`、`site.*` 或 `i18n.*` 会直接跳过 Rust 引擎实现毫秒级重渲染。

## 全离线数学渲染（零强制 CDN）

Texel v2 通过 `pnpm` 本地锁定引入 `mathjax`、`@mathjax/mathjax-tex-font` 与 `katex`，**全部 4 种组合均 100% 离线、零外部 CDN 请求**：

| `math.renderer` | `math.mode` | 渲染机制 | 特点 |
|---|---|---|---|
| `mathjax` | `static`（推荐） | 构建期进程内预编译为内联 SVG，缓存至 `.texel/cache/math-v2/` | 零客户端公式脚本、零外网、秒开 |
| `katex` | `static` | 构建期预渲染静态 HTML，同时复制本地 `katex.min.css` 与 `.woff2` 字体 | 渲染极快、体积轻、100% 本地字体 |
| `mathjax` | `dynamic` | 复制自包含本地包 `assets/mathjax/tex-svg.js` 到产物目录 | 浏览器本地离线排版、零 CDN |
| `katex` | `dynamic` | 复制本地 `assets/katex/katex.min.js`、`katex.min.css` 与 `.woff2` | 浏览器本地离线排版、零 CDN |

## Shiki 双主题代码高亮

- 构建期通过 `shiki` 为带语言标记的围栏代码块与 Notebook 代码单元静态生成 `--shiki-light` / `--shiki-dark` 双主题配色（默认 `github-light` / `github-dark`，可在 `theme.code.theme` 配置），零客户端高亮脚本。
- 客户端自动为代码块右上角挂载“复制”按钮（Notebook 终端输出除外）。

## 严格安全与 CSP

- 静态页面默认输出严格 `'self'` CSP（`default-src 'self'; script-src 'self'; connect-src 'none'; object-src 'none'`），零外网脚本、样式或字体依赖。
- 原始 HTML 按纯文本转义，`javascript:` 等危险协议被拒绝，SVG 与 Notebook HTML 输出均经白名单净化。
- 编译器除显式 `texel format --write` 外绝不修改用户源文件，拒绝符号链接与项目根越界访问。
