# 07 输出、主题与离线

## 输出结构

```
dist/html/
  index.html  graph.html  references.html
  parts/  chapters/  pages/          每个 Part / Chapter / Section 一页
  assets/                            CSS、JS、KaTeX/MathJax、Cytoscape、字体、favicon
  graph.json  search.json  symbols.json  resolved.json  ir.json  manifest.json
```

`graph.json`、`search.json`、`symbols.json` 是公开的机器可读产物；`manifest.json` 列出所有文件。相同输入得到字节级相同的输出。可直接用文件系统打开（`file://`），或放到任意静态服务器。

## light / dark 主题

- 默认跟随系统 `prefers-color-scheme`。
- 导航栏的主题按钮可手动切换，选择保存在浏览器 `localStorage`（键 `texel-theme`）。
- 公式、代码、表格、图谱都随主题变化；没有 JavaScript 时仍按系统偏好显示。
- 目前主题只有内置的 `default`，自定义主题配置会报 `E0001`。

## 数学渲染

`math.renderer` 选 `katex`（快）或 `mathjax`（SVG 输出，覆盖更广）。两者都已随站点本地化，不访问网络。

## 安全与离线

- 页面通过 CSP 限制为仅同源脚本与样式，禁止外部连接。
- 原始 HTML 作为文本输出，`javascript:` 等危险链接被拒绝，SVG 与 notebook HTML 会净化。
- 构建不会修改你的源文件，不会读取项目根之外的文件，拒绝符号链接与越界路径。
- 构建不联网，不自动下载依赖。