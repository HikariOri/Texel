# ADR 0016：KaTeX 与 MathJax 改用锁定版本在线 CDN 并移除内置本地资源

状态：已接受（2026-12-12）

## 背景
此前 `crates/render-html/assets/{katex,mathjax}/` 通过 `include_bytes!` 将整套 KaTeX（JS/CSS/60 个字体文件）与 MathJax 4（核心运行时、`ui/menu`、`a11y/sre`、`tex/svg.js`）全部嵌入 `texel` 二进制并复制到每次构建的 `dist/html/assets/` 中，导致二进制与输出站点体积显著增大。

## 决策
- **移除本地内置 KaTeX 与 MathJax 静态文件**：删除 `crates/render-html/assets/katex/` 与 `crates/render-html/assets/mathjax/`，不再将其嵌入 Rust 二进制或复制到输出目录 `dist/html/assets/`。`assets/cytoscape/` 仍保持本地内置。
- **使用锁定精确版本的 jsDelivr CDN**（部分替代 ADR 0004 中“不走 CDN”的限制）：
  - KaTeX `0.19.1`：`https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.css`、`dist/katex.min.js`（仅 `dynamic`）、`dist/contrib/copy-tex.min.js`（`dynamic` 与 `static`）。
  - MathJax `4.1.3`（仅 `dynamic`）：`https://cdn.jsdelivr.net/npm/mathjax@4.1.3/startup.js` 与 `paths: { mathjax: 'https://cdn.jsdelivr.net/npm/mathjax@4.1.3', 'mathjax-tex': 'https://cdn.jsdelivr.net/npm/@mathjax/mathjax-tex-font@4.1.3' }`（经典 LaTeX/Computer Modern 字体 + `ui/menu`）。
- **按页最小化 CSP**：
  - 无需数学 CDN 的页面（`index.html`、`graph.html`、`parts/`、`chapters/`、`references.html` 以及 **`mathjax + static` 章节页**）继续使用严格同源 `CSP_SELF`（`script-src 'self'; font-src 'self'; connect-src 'none'`），完全离线零 CDN。
  - 需要加载数学 CDN 的章节页仅对 `https://cdn.jsdelivr.net` 放开 `script-src` / `style-src` / `font-src`，其余指令保持严格（`default-src 'self'; connect-src 'none'`）。
- **构建期与 CI 验证**：
  - `math.mode = "static"` 的构建期 worker（`workers/math/render_math.mjs`）仍只读取本地 `node_modules`，不访问网络。
  - Playwright 浏览器验收通过 `tests/browser/cdn_mock.mjs` 拦截并仅对上述精确锁定版本的 jsDelivr URL 以本地 `node_modules` 文件响应，同时拦截并报错任何其他外部请求，确保 CI 快速、确定且无外联泄露。

## 影响
- 更新 `crates/render-html/src/{assets.rs,lib.rs}`、`tests/browser/cdn_mock.mjs`、`tests/m1..m5/browser.spec.js`、`tests/m1/test_cli.py`、`tests/m3/test_m3_cli.py`。
- `crates/compiler/tests/golden/t02_nested.html.golden` 同步更新第 6 行 CSP（仅新增 `https://cdn.jsdelivr.net` 源，其余内容逐字节不变）。
