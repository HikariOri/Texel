# 输出产物、内置主题与数学渲染

简体中文 · @ref(guide-en::ch-themes-math, text="English") · @ref(guide-ja::ch-themes-math, text="日本語")

本章说明 Texel 生成的静态站点目录结构、6 套内置排版主题、MathJax / KaTeX 双渲染器与 `dynamic` / `static` 双模式的区别，以及构建期安全机制。

## 输出目录与确定性产物 {#sec-output-layout}

v2 书籍一章一页，正文在 `chapters/<章 ID>.html`，各节使用页内锚点，附录在 `pages/<附录 ID>.html`。站点把每部作品放在各自的目录下，本站的 `texel build` 生成以下结构。

```
dist/html/
├── index.html              # 站点首页：列出全部书籍与文章
├── graph.html              # 汇总全部作品的交互式知识图谱
├── books/
│   ├── guide/              # 《Texel 使用说明》
│   │   ├── index.html      # 全书目录
│   │   ├── parts/          # 各 Part 目录页
│   │   ├── chapters/       # 各章正文页
│   │   ├── references.html # 本书参考文献（存在引用时生成）
│   │   └── graph.html      # 本书知识图谱
│   └── notes/              # 《数学笔记》，另有 pages/ 存放附录
├── assets/                 # CSS、JS、Cytoscape、SVG/图片资源与离线搜索数据
└── *.json                  # graph.json / search.json / ir.json / manifest.json
```

每部作品的目录下另有自己的 `assets/` 与 `symbols.json`、`resolved.json` 等 JSON 产物。用 `--book guide` 单独导出时，结果写入 `dist/books/guide`，可独立部署。

- **字节级确定性**：在相同输入与配置下，每次构建产出的 HTML 与 JSON 文件字节级完全一致，极适合 Git 审查与自动化 CI 校验。
- **原子发布与增量缓存**：构建先写入临时 staging 目录并在替换前保留旧备份，任何编译错误都不会破坏已有可用站点；未变更页面按内容哈希在 `.texel/cache/` 中增量复用。
- **任意静态托管兼容**：全部站内链接均采用相对路径，既可直接通过文件系统（`file://`）打开，也可无缝部署到 GitHub Pages 子路径或任意静态文件服务器。

## 6 套内置主题与明暗切换 {#sec-themes}

在 `texel.toml` 的 `[theme].name` 中配置，或构建时通过 `--theme <name>` 临时覆盖，全部主题均原生支持浅色 / 深色自动跟随系统与手动切换（状态保存在 `localStorage["texel-theme"]`）：

::: table {#tbl-themes caption="Texel 全部 6 套内置排版主题"}
| 主题名 | 风格定位 | 视觉特点 |
|:---|:---|:---|
| `default` | 学术衬线默认主题 | 清晰层次、经典学术书籍阅读比例 |
| `github` | Typora 风格无衬线文档 | 清爽现代的技术文档与代码阅读体验 |
| `newsprint` | Typora 风格暖纸报刊 | 温暖米纸底色与经典衬线排版 |
| `night` | Typora 风格深石板暗色 | 默认暗色启动，仍可手动切换浅色模式 |
| `pixyll` | Typora 风格编辑杂志 | 衬线正文搭配利落无衬线标题 |
| `whitey` | Typora 风格极简书卷 | 宽裕留白与低干扰纯净版面 |
:::

所有内置主题均继承统一的语义环境色族（青绿概念、学术蓝定理、翠绿例题、典雅紫算法、琥珀橙习题、玫瑰红猜想 / 反例、中性灰证明 / 注记）与图谱配色体系。

## 数学渲染器与双模式对比 {#sec-math-modes}

Texel 支持 `katex` 与 `mathjax` 两种数学引擎，以及 `dynamic`（动态浏览器渲染）与 `static`（构建期预编译）两种模式，可通过配置或 `--renderer` / `--math-mode` 自由组合：

::: table {#tbl-math-modes caption="数学渲染器与渲染模式对比"}
| 组合 | 交互体验 | 构建依赖 | 运行时网络需求 |
|:---|:---|:---|:---|
| `katex` + `dynamic`（本站采用） | 渲染极快，内置 `copy-tex`（拖选正文含公式按 `Ctrl+C` 还原 TeX） | 纯 Rust 零外部依赖 | 锁定版本 jsDelivr CDN |
| `mathjax` + `dynamic` | 经典 LaTeX TeX 字体，内置原生右键菜单（查看 / 复制 TeX、MathML、SVG） | 纯 Rust 零外部依赖 | 锁定版本 jsDelivr CDN |
| `mathjax` + `static` | 纯内联 `<svg>`，零浏览器 JS 排版抖动 | 本机 Node.js + `workers/math/render_math.mjs` | **完全离线零 CDN** |
| `katex` + `static` | 构建期输出静态 HTML + MathML，仍支持 `copy-tex` | 本机 Node.js + `workers/math/render_math.mjs` | CDN 样式、字体与 `copy-tex` |
:::

静态模式还需要本地安装 worker 使用的数学包。从源码构建时先在仓库根准备锁定的 Node 依赖。发行包提供脚本，未附带 node_modules。预编译结果会自动缓存于 `.texel/cache/math/`；若本机缺少 Node.js 环境，编译器会直接报错而绝不静默降级。

## 代码高亮与安全边界 {#sec-security}

点击正文代码块右上角的“复制”，或聚焦按钮后按 Enter，即可保留缩进和换行复制代码。按钮会显示“已复制”或“复制失败”。浏览器禁止写入剪贴板时，可手动选中代码复制。行内代码和 Notebook 输出没有复制按钮。

- **零 JS 构建期代码高亮**：内置纯 Rust 词法高亮器支持 Python、Rust、JS / TS、C / C++、Go、Java、Julia、Shell / Bash / PowerShell、JSON、TOML、YAML、Markdown、TeX / LaTeX、HTML / XML / SVG、CSS、SQL 等常见语言，悬停预览卡片内同样保持完整语法着色。
- **严格 CSP 与内容净化**：页面输出严格的 `Content-Security-Policy` 标头，限制脚本、样式、字体来源。需要在线排版资源的页面允许 `cdn.jsdelivr.net`；正文中的原始 HTML 标签按纯文本转义，`javascript:` 等危险链接被直接拒绝；所有用户 SVG 与 Notebook HTML 均经过严格白名单净化。
