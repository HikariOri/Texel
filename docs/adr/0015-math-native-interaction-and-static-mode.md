# ADR 0015：数学公式原生交互（MathJax `ui/menu` / KaTeX `copy-tex`）与静态预编译模式

状态：已接受（2026-12-12）

## 背景
1. 用户希望在浏览器中便捷复制公式 TeX 源码或查看公式结构，但不引入自研通用公式菜单，而是分别复用各渲染引擎的官方原生交互方案。
2. 部分离线归档、打印或零 JS 场景希望在构建期就将公式预编译进 HTML（如纯 `<svg>`），同时保留默认纯 Rust 零 Node 依赖的动态渲染模式。

## 决策
- **动态模式原生交互（各用官方，不做通用自研层）**：
  - **MathJax（`mathjax@4.1.3`，Apache-2.0）**：在 `crates/render-html/assets/mathjax/` 嵌入官方 `ui/menu.js` 与其依赖 `a11y/sre.js`；在 `texel.js` 中改用文档级 `MathJax.typesetPromise`（限定 `processHtmlClass: 'tx-math'`），关闭 `enrich` / `speech` / `braille` / `collapsible` / `assistiveMml` 以保持零外部请求、无 blob worker，并在 `startup.ready` 中移除 `SvgMath.styles['@font-face /* zero */']` 内联 data-URI 字体规则，确保严格 CSP（`script-src 'self'; font-src 'self'`）零违规。
  - **KaTeX（`katex@0.19.1`，MIT）**：嵌入官方 `contrib/copy-tex.min.js`，动态与静态 KaTeX 页面均自动支持拖选正文与公式后按 `Ctrl+C` 还原 `$...$` / `$$...$$`。
- **双渲染模式（`math.mode = "dynamic" | "static"` 与 `--math-mode`）**：
  - `dynamic`（默认）：纯 Rust 零外部依赖构建；HTML 保留 `data-tex`，由本地打包的 MathJax / KaTeX 在浏览器端排版。
  - `static`：构建期由 `crates/compiler/src/math_static.rs` 批量调用本地 Node worker（`workers/math/render_math.mjs`，复用已锁定 `mathjax@4.1.3` / `katex@0.19.1`）预编译并缓存于 `.texel/cache/math/`：
    - `mathjax` 使用 `svg: { fontCache: 'none' }` 输出无自增 ID、字节级确定性的纯内联 `<svg>`，全部经 `sanitize_svg` 净化，输出站点不再包含 `assets/mathjax/*`；
    - `katex` 使用 `katex.renderToString` 输出静态 HTML+MathML，输出站点不再包含 `katex.min.js`，仅保留 `katex.min.css`、字体与 `copy-tex.min.js`。
  - 缺少 Node 或 worker 时显式返回 `E0002` 失败，绝不静默降级为 `dynamic`。
- **经典 TeX 字体**：将 MathJax 4 字体包从偏粗的 `@mathjax/mathjax-newcm-font` 替换为官方经典 LaTeX/Computer Modern 字体包 `@mathjax/mathjax-tex-font@4.1.3`（Apache-2.0，单文件 `tex/svg.js`），动态与静态模式统一配置 `output: { font: 'mathjax-tex' }`。
- **许可范围**：仅将已锁定的 `@mathjax/mathjax-newcm-font@4.1.3` 替换为同源同版本同许可（Apache-2.0）的 `@mathjax/mathjax-tex-font@4.1.3`，其余复用既有 `mathjax@4.1.3` 与 `katex@0.19.1`。

## 影响
- 更新 `crates/core`（`MathMode`、`MathConfig::mode`、`ResolvedBook::precompiled_math`）、`crates/cli`（`--math-mode`）、`crates/compiler`（`math_static.rs`）、`crates/render-html`、`workers/math/render_math.mjs`、`scripts/package.py` 与文档规范。
- 既有动态模式 `t02_nested` IR / HTML golden 保持逐字节不变。
