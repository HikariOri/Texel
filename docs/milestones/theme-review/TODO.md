# E11 主题审查清单

按[审查计划](PLAN.md)逐套记录。初始名单来自 [themePresets](../../../packages/texel/src/types.ts)，GitHub 是当前默认主题。顺序可自由调整。

逐套记录维护者的决定和理由。保留的主题可独立重做首页、书页、文章页、导航、移动端布局和动效。每套都要检查破坏性变更，写明受影响的配置、样式或组件及迁移办法。完成打磨或移除并验收后再勾选。

| 完成 | 主题 | 决定 | 试读页面与反馈 | 独立布局与交互方案 | 破坏性变更与迁移 | 验收记录 |
| --- | --- | --- | --- | --- | --- | --- |
| ☑ | [Folio](../../../packages/theme-folio/theme.css) | 保留并重做 | 已逐页抽检浅/深首页、375px 移动端、书架、数学定理章、暗色三线表与博客文章（全部 0 横向溢出） | 全新原创学术专著版式（[ADR 0100](../../adr/0100-folio-academic-monograph-theme.md)）：棉纸/深板岩色系、双横线刊头、精装书脊卡片、双横线定理框、Booktabs 三线表、无圆点代码块与 `folio.configure(...)` | 新增 `texel/themes/folio` 可选配置入口，默认 `theme: 'folio'` 完全兼容 | Node 41/41 + Playwright 85/85 + M40 打包验收通过 |
| ☐ | [Atlas](../../../packages/theme-atlas/theme.css) | 待审 | — | — | — | — |
| ☐ | [Kami](../../../packages/theme-kami/theme.css) | 待审 | — | — | — | — |
| ☐ | [Codex](../../../packages/theme-codex/theme.css) | 待审 | — | — | — | — |
| ☐ | [Bloom](../../../packages/theme-bloom/theme.css) | 待审 | — | — | — | — |
| ☐ | [Frost](../../../packages/theme-frost/theme.css) | 待审 | — | — | — | — |
| ☐ | [Riso](../../../packages/theme-riso/theme.css) | 待审 | — | — | — | — |
| ☐ | [Gazette](../../../packages/theme-gazette/theme.css) | 待审 | — | — | — | — |
| ☐ | [Claude](../../../packages/theme-claude/theme.css) | 待审 | — | — | — | — |
| ☐ | [GitHub](../../../packages/theme-github/theme.css) | 打磨中 | 已核对首页断点、导航、字体、卡片、热力图、时间线、Books/Posts 仓库风格列表及文章/书籍阅读界面 | [Primer 调研与验收清单](../../design/GITHUB_THEME.md) | 暂无新增配置，保留 `source` | 已通过 Linux Chromium 完整回归，待同文 README 像素对照 |
| ☐ | [NexT](../../../packages/theme-next/theme.css) | 待审 | — | — | — | — |
| ☐ | [Butterfly](../../../packages/theme-butterfly/theme.css) | 待审 | — | — | — | — |
| ☐ | [3-hexo](../../../packages/theme-3-hexo/theme.css) | 待审 | — | — | — | — |
| ☐ | [Icarus](../../../packages/theme-icarus/theme.css) | 待审 | — | — | — | — |
| ☐ | [Fluid](../../../packages/theme-fluid/theme.css) | 待审 | — | — | — | — |
| ☐ | [Cactus](../../../packages/theme-cactus/theme.css) | 待审 | — | — | — | — |
| ☐ | [Material](../../../packages/theme-material/theme.css) | 待审 | — | — | — | — |
