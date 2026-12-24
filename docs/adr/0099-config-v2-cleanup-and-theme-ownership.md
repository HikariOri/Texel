# ADR 0099: 配置 v2 精简、视觉样式归属主题、图谱开关与彻底移除 v1 主题兼容

- **状态**：已接受（2026-12-24）
- **关联 ADR**：[ADR 0048](0048-table-style.md)（已被本 ADR 取代）、[ADR 0050](0050-v2-rust-engine-and-node-ssg.md)、[ADR 0064](0064-theme-api.md)、[ADR 0079](0079-theme-selection.md)、[ADR 0080](0080-theme-api-v2.md)

## 背景与决策

随着 Theme API v2 与 GitHub 主题体系成熟，原有 `texel.config.ts` 中积累了三类历史包袱：

1. **视觉与排版样式越权进入公共配置甚至 Rust 编译器**：
   - 表格样式（`table.style`、`::: table {style=...}`、Notebook `#| tbl-style`）本质上是主题视觉表现（如 GitHub 主题采用 Primer 网格边框与隔行底色，学术主题默认采用三线表），不应在公共配置和 Rust 编译器中单独控制。
   - `colorScheme`、`code.theme`、`code.lineNumbers` 属于具体主题的外观决策，不同主题是否开放这些选项、默认配色是什么应由各主题自行定义（例如 GitHub 主题代码高亮固定使用 `github-light` / `github-dark`，仅向用户暴露 `colorScheme` 与 `lineNumbers` 开关，默认值分别为 `'system'` 与 `false`）。
2. **`reader` 外壳冗余且 `graph` 缺少总开关**：
   - 移除 `colorScheme`、`table`、`code` 后，`reader` 下仅余 `exampleBook`、`previewSource`、`previewIds`、`showRelations` 四个站点级阅读开关，继续保留 `reader` 包装只增加配置层级。
   - 许多纯博客或文档站并不需要知识图谱页面和前端图谱脚本，原先构建始终无条件产出 `graph.html`、`graph.json`、`graph-data.js` 及 `assets/graph*.js`。
3. **v1 主题对象兼容层冗余**：
   - 旧版 `theme: { preset, switcher, fontFamily, tokens, darkTokens, css, presetCss, categoryColors, slots, components, apiVersion: 1, id }` 对象语法与主入口 `texel` 导出的旧版 `defineTheme` 与 Theme API v2 重复，导致双套解析路径与大量兼容校验代码和文档。

## 最终方案

1. **彻底移除表格样式配置与语法（取代 ADR 0048）**：
   - 从 Rust 编译引擎（`texel-core`、`texel-parser`、`texel-compiler`）移除 `TableStyle`、`TableConfig`、`::: table {style=...}` 与 Notebook `tbl-style` / `#| tbl-style`；书写 `style=` 将由现有未知属性校验（`E0103`）拒绝。
   - 从 Node SSG 与共享 CSS 移除 `table.style`、`data-table-style`、`.tx-table-three-line`、`.tx-table-normal`。所有表格统一渲染为 `table.tx-table`：共享样式默认提供学术三线表，GitHub 主题通过 Primer 样式表统一为所有 `.tx-prose table.tx-table` 施加 1px 网格边框与隔行底色。
2. **`colorScheme`、`code.theme`、`code.lineNumbers` 全部归各主题管理**：
   - 从公共 `texel.config.ts` 移除上述字段。
   - `GitHubOptions` 新增可选 `colorScheme?: 'system' | 'light' | 'dark'`（默认 `'system'`）与 `lineNumbers?: boolean`（默认 `false`），不暴露 `code.theme`（固定 `github-light` / `github-dark`）。
   - Theme API v2 的 `StylePlan` 支持可选返回 `colorScheme` 与 `code: { theme?: { light?: string; dark?: string }; lineNumbers?: boolean }`，供第三方 v2 主题按需暴露自己的配色与代码行号策略。
3. **移除 `reader` 包装层，剩余 4 个字段平铺到 `texel.config.ts` 顶层**：
   - `exampleBook`、`previewSource`、`previewIds`、`showRelations` 直接置于配置顶层，保留原有校验规则与默认值（`'auto'`、`false`、`false`）；传入旧 `reader` 键报 `E0002`。
   - `site.nav` 保持不变。
4. **新增 `graph.enabled` 开关（默认 `false`）**：
   - `graph.enabled` 为 `false`（默认）时：跳过产出 `graph.html`、`graph.json`、`graph-data.js`、`assets/graph.js`、`assets/graph-canvas.js`，并自动隐藏顶栏 `.tx-graph-link`、首页图谱按钮、GitHub 抽屉中的 Knowledge Graph 入口以及文章/书籍页头的 Graph 快捷按钮。
   - 设为 `graph: { enabled: true }` 时恢复完整图谱产物与全部入口。
5. **彻底移除 v1 主题兼容层**：
   - 移除主入口 `texel` 的旧版 `defineTheme` 导出与旧版 `ThemeConfig` 对象支持；传入 `{ preset: ... }`、`{ apiVersion: 1, ... }` 等普通对象一律报 `E0002`。
   - `theme` 仅接受：内置短 ID（如 `'github'`）、`texel/themes/*` 入口、`@texel/theme-*` 官方 v2 主题包、通过 `texel/theme` 的 `defineTheme` 定义并绑定的 v2 主题实例，以及 `defineThemeSet(...)` 返回值。
   - 全部 18 个 `@texel/theme-*` 官方包升级为 Theme API v2 绑定导出 `{ id, stylesheet, css }`（附 `Symbol.for('texel.theme.v2')`），移除 `apiVersion: 1`、`preset`、`presetCss`。
   - `examples/custom-theme` 完整迁移至 Theme API v2（`kind: 'layout'`，`id: 'soundings'`）。

## 影响与验证

- **Rust**：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` 全部通过。
- **Node & 打包**：`node packages/texel/scripts/primer.mjs`、`pnpm --filter texel typecheck && pnpm --filter texel build && pnpm --filter texel test`（40/40）、`tests/m40/test_npm_tarball_e2e.mjs`（21 个 npm tarball 离线验收）全部通过。
- **Python & 浏览器**：`pytest`（12 passed, 1 skipped）、`pnpm test`（84/84 Playwright E2E，含 `texel dev` style-only HMR 与 GitHub Primer 表格渲染验证）及 `scripts/sync_site_demo.py --check` 全部通过。
