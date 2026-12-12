# ADR 0017：内置 Typora 风格主题（`github` / `newsprint` / `night` / `pixyll` / `whitey`）与 `--theme` 参数

状态：已接受（2026-12-12）

## 背景
此前 `[theme].name` 仅支持 `"default"`。为提供更丰富的排版与阅读风格，参考 Typora 经典主题的色彩体系与排版比例，在 Texel 内置 5 套风格鲜明、完整适配数学环境块（`.tx-env`）、三线表、知识图谱（`--tx-g-*`）与 light/dark 切换的原创 CSS 主题。

## 决策
- `crates/core/src/config.rs` 新增 `BUILTIN_THEMES`：`default`、`github`、`newsprint`、`night`、`pixyll`、`whitey`；未列出的自定义主题名仍报 `E0001`。
- `crates/cli` 与 `crates/compiler` 为 `check` / `build` / `watch` / `serve` 新增 `--theme <THEME>` 覆盖项（非法值报 `E0002`）。
- `crates/render-html/src/themes.rs` 实现 5 套原创主题样式层，叠加于基础 `THEME_CSS` 之上：
  - `github`：清爽无衬线文档风（`#ffffff` / `#333333` / `#4183c4` + GitHub Dark 配套暗色）；
  - `newsprint`：暖米纸学术报刊衬线风（`#f3f2ee` / `#1f0909` / `#065588` + 暖褐暗色）；
  - `night`：深灰石板暗色主题（`#363b40` / `#b8bfc6` / `#6dc1e7`，默认以暗色模式启动，仍支持手动切换浅色）；
  - `pixyll`：衬线正文 + 无衬线标题的编辑风格（`#ffffff` / `#463f5c` 绛紫蓝点缀 + 暗紫灰暗色）；
  - `whitey`：极简留白书卷风（`#fefefe` / `#2484c1` 蔚蓝链接 + 细线无粗体标题 + 炭黑暗色）。
- `default` 主题输出字节级保持不变，既有 golden 零改动。

## 影响
- 新增 `crates/render-html/src/themes.rs`；更新 `crates/core`、`crates/compiler`、`crates/cli`、`crates/render-html`、Playwright 主题测试、规范与用户手册。
