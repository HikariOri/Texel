# 07 输出、主题与离线

## 输出结构

```
dist/html/
  index.html  graph.html  references.html
  parts/  chapters/  pages/          每个 Part / Chapter / Section 一页
  assets/                            CSS、JS、KaTeX/MathJax、Cytoscape、字体、favicon
  graph.json  search.json  symbols.json  resolved.json  ir.json  manifest.json
```

上图是 v1 书籍的输出。v2 书籍采用[一章一页](09-publication.md#一章一页)，正文放在 `chapters/<章 ID>.html`，各节使用页内锚点。

`graph.json`、`search.json`、`symbols.json` 是公开的机器可读产物；`manifest.json` 列出所有文件。相同输入得到字节级相同的输出。可直接用文件系统打开（`file://`），或放到任意静态服务器。

## light / dark 主题

- 默认跟随系统 `prefers-color-scheme`。
- 导航栏的主题按钮可手动切换，选择保存在浏览器 `localStorage`（键 `texel-theme`）。
- 公式、代码、表格、图谱都随主题变化；没有 JavaScript 时仍按系统偏好显示。
- 数学环境按语义族区分颜色（概念设定青绿、核心定理蓝、例题方法翠绿、算法紫、习题琥珀橙、猜想与反例玫瑰红、证明/解答/注中性灰），并与知识图谱节点配色保持一致。
- 内置主题（通过 `texel.toml` 的 `[theme].name` 或命令行 `--theme` 指定，均完整支持 light/dark 切换与图谱配色）：
  - `default`：默认学术衬线主题；
  - `github`：Typora 风格清爽无衬线文档主题；
  - `newsprint`：Typora 风格暖米纸学术报刊衬线主题；
  - `night`：Typora 风格深石板暗色主题（默认暗色启动，仍可手动切换浅色）；
  - `pixyll`：Typora 风格衬线正文 + 无衬线标题编辑主题；
  - `whitey`：Typora 风格极简留白书卷主题。
- 未列出的自定义主题配置会报 `E0001`。

## 数学渲染

- `math.renderer` 选 `mathjax`（默认，经典 LaTeX TeX 字体 SVG 输出，覆盖更广）或 `katex`（快）。KaTeX 与 MathJax 的浏览器端 JS/CSS/字体默认通过锁定版本的 jsDelivr CDN 加载，不再内嵌到 `texel` 二进制或输出目录的 `assets/`（图谱 `cytoscape` 仍保持本地内置）。
- `math.mode` 支持两种模式（也可由 `--math-mode` 覆盖）：
  - **`dynamic`（默认）**：纯 Rust 零外部依赖构建，浏览器打开页面后从锁定版本 CDN 加载渲染；`mathjax` 自动启用原生右键菜单（`ui/menu`，支持查看与复制 TeX / MathML / SVG、缩放等），`katex` 自动启用官方 `copy-tex`（拖选含公式的正文按 `Ctrl+C` 自动还原 `$...$` / `$$...$$`）。
  - **`static`（构建期预编译）**：构建时调用本地 Node worker（`workers/math/render_math.mjs`）并写入 `.texel/cache/math/` 缓存。`mathjax` 输出**完全零 JS、零 CDN、离线可读**的纯内联 `<svg>`；`katex` 输出静态 HTML+MathML（仅需 CDN 的 `katex.min.css` 与 `copy-tex.min.js`，无需 `katex.min.js`）。缺少 Node 时直接报错，不静默降级。

## 代码语法高亮

- 带语言标记的围栏代码块与 Notebook 代码单元均在构建期由内置 Rust 高亮器静态着色（零额外 JS、零外网请求、悬停预览卡片内同样生效），并自动适配所有内置主题的 light / dark 配色；无语言标记或缩进代码块保持纯文本输出。

## 安全与离线

- 页面通过 CSP 限制为仅同源脚本与样式，禁止外部连接。
- 原始 HTML 作为文本输出，`javascript:` 等危险链接被拒绝，SVG 与 notebook HTML 会净化。
- 构建不会修改你的源文件，不会读取项目根之外的文件，拒绝符号链接与越界路径。
- 构建不联网，不自动下载依赖。

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)

v2 沿用 v1 的 default 单栏样式和通栏三线表，已有 academic 配置自动沿用 default。表头默认与内容左对齐，数字列可用 `---:` 靠右，居中列用 `:---:`。
