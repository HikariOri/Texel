# M3 依赖与内置资产许可审查

日期：2026-12-10。M3 未新增任何 crates.io / npm / PyPI 外部依赖，仅将 M0 已锁定的 `hayagriva = 0.10.1`（含 vendored 安全补丁 `citationberg = 0.7.0`）与 `quick-xml = 0.42.0` 接入 `texel-compiler`，并将已锁定的 MathJax 4.1.3 最小离线运行时与 Hayagriva CSL 署名通知嵌入 `texel-render-html`。

## M3 接入与内置资产

| 项目 | 版本 | 声明许可 | 处置与随包分发 |
|---|---|---|---|
| hayagriva + vendored citationberg | 0.10.1 / 0.7.0 | MIT OR Apache-2.0 | 保留 `vendor/citationberg/` 原许可证与 `TEXEL-PATCH.md`；已包含 quick-xml 0.42.0 命名空间安全补丁 |
| Hayagriva 内置 CSL 样式与 locale | 0.10.1 archive | CC BY-SA 3.0 | 不误记为 MIT；`texel-render-html` 在启用文献时自动输出 `assets/HAYAGRIVA-NOTICE` 保留署名与许可文本 |
| quick-xml | 0.42.0 | MIT | 用于 SVG 结构化 XML 令牌净化与 CSL 解析 |
| MathJax（最小离线 SVG 运行时） | 4.1.3 | Apache-2.0 | `startup.js`、`core.js`、`loader.js`、`tex-base.js`、`ams.js`、`newcommand.js`、`configmacros.js`、`output/svg.js` 与 `LICENSE` 随 `renderer="mathjax"` 输出到 `assets/mathjax/` |
| `@mathjax/mathjax-newcm-font`（SVG 字体与 12 个核心数学动态分片） | 4.1.3 | Apache-2.0 | `svg.js` 与 12 个核心数学动态分片（`double-struck`/`calligraphic`/`fraktur`/`script`/`arrows`/`marrows`/`math`/`symbols`/`accents`/`monospace`/`mshapes`/`variants`）嵌入二进制，无 CDN 或 speech worker |

M0 与 M1 的既有依赖清单与停止维护告警继续以 [M0 许可审查](../m0/LICENSES.md) 和 [M1 许可审查](../m1/LICENSES.md) 为准。
