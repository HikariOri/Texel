# M32a 验收报告：唯一默认旗舰主题与三壳层布局

- 完成日期：2026-12-15
- 关联待办：`10`（首套旗舰主题，参考 `davidsunok.github.io` / `theme-next.js.org` / `mdBook`）、`27`（个人网站视觉壳层基线，下一步进入 M32b）
- 关联 ADR：[ADR 0046](../../adr/0046-flagship-default-theme.md)
- 任务清单：[TASKS.md](TASKS.md)

## 交付内容
1. **收拢为唯一内置默认主题 `default`**
   - `crates/core/src/config.rs` 收拢 `BUILTIN_THEMES = &["default"]`，新增 `SiteStats` 与 `Publication.site_stats`。
   - 删除旧 Typora 主题文件 `crates/render-html/src/themes.rs` 与 `THEME_JS_NIGHT_PREF`；旧主题名（`github` / `newsprint` / `night` / `pixyll` / `whitey` / `academic`）按既有诊断规范报 `E0001` / `E0002`。
   - 同步更新 CLI `--theme` 帮助信息、配置规范、三语手册、官网指南与示例命令。
2. **统一视觉系统与字体/明暗切换**
   - `crates/render-html/src/assets.rs`：浅色模式采用纯白/浅灰底配学术墨蓝强调色（`#1d4ed8`），暗黑模式采用 NexT 纯深炭灰画布（`#16171a`）与雾面炭灰卡片（`#1e2024`），并统一数学环境、Callout、代码块、三线表与图谱变量。
   - 顶栏新增无衬线 / 衬线字体切换按钮（`.tx-font-toggle`，默认无衬线，`localStorage["texel-font"]`），在 `<head>` 同步恢复明暗、字体与书页侧栏状态避免首屏闪烁。
3. **三壳层混合表面布局**
   - **个人首页（`tx-shell-home`）**：毛玻璃吸顶顶栏、非对称双栏 Hero（兼容原有 `.tx-profile` / `.tx-footer` 测试契约）、`1px` 细线分区、等宽日期样式。
   - **博客文章（`tx-shell-post`）**：NexT 双栏精致卡片、左侧吸顶 `目录 / 概览` 双标签切换与滚动高亮、站长名片与站点统计（`crates/compiler/src/publication.rs` 注入 `profile` 与 `site_stats`）、右下角带实时滚动百分比（`0%–100%`）的回到顶部按钮。
   - **书籍阅读（`tx-shell-book`）**：mdBook 风格全高可折叠、可拖动调宽（`210px–420px`，持久化 `texel-sidebar-width` / `texel-sidebar-collapsed`）左侧章节目录树（当前章自动展开节列表并带左侧墨蓝指示条）、v2 章节上下页翻页导航（`.tx-pager`）、窄屏侧滑抽屉；升级 `compute_global_render_hash`（schema 10）纳入书籍结构摘要同时保持单节正文编辑的增量复用。

## 验收命令与结果
- 红灯先行基线：`node node_modules/@playwright/test/cli.js test tests/m32a/browser.spec.js --reporter=line` → 4/4 预期失败（日志保留在 `target/m32a-red.log`）。
- **Windows（本机）**：
  - `cargo fmt --all --check`：通过
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`：通过
  - `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked`：通过
  - `cargo test --workspace --locked`：全部通过（82 项含 16 个 doctest；已审阅并更新 `t02_nested.html.golden` 壳层差异）
  - `D:\software\miniconda3\envs\dev\python.exe scripts/sync_site_demo.py --check` & `scripts/sync_site_guides.py --check`：通过
  - `target\debug\texel.exe check --project site` & `build --project site --output dist/m32a-check`：通过（131 sections, 600 blocks, 0 warnings）
  - `D:\software\miniconda3\envs\dev\python.exe -m pytest tests -q --tb=short`：**125 passed**（含真实 Jupyter Notebook 与官网全链校验）
  - `node node_modules/@playwright/test/cli.js test tests/m32a/browser.spec.js --reporter=line`：**4/4 passed**
  - `node node_modules/@playwright/test/cli.js test --reporter=line`：**44/46 passed**（仅 `tests/browser/publication.spec.js` 中 2 项直接覆写 `site/dist/html` 的用例因本机外部窗口占用目录报 `E0003` 目录保护，已通过 `--output dist/m32a-check` 与 `tests/m15` 验证官网完整构建与链接）
- **WSL2 Arch Linux（`CARGO_TARGET_DIR=/tmp/texel-linux-target`）**：
  - `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked`、`cargo test --workspace --locked`、`cargo build --bin texel --locked`、`texel check --project site`：全部通过。
- **视觉截图自检与微调**：使用真实编译的 `examples/site` 与 `examples/textbook` 生成浅色首页、深色首页、博客文章双栏卡片、书籍 mdBook 侧栏 4 张截图并完成视觉审查，据此收紧横幅高度、优化暗黑横幅亮度并将头像框调整为圆形避免圆图与方框角隙。

## 限制与后续
- 本机 `site/dist/html` 仍被外部窗口占用，关闭占用后可复跑 `tests/browser/publication.spec.js` 达成 46/46；远端 GitHub Actions Linux Python + Chromium CI 待推送后触发。
- 下一步待用户审阅 M32a 视觉效果并决定保留/删减细节后，推进 **M32b**（`[about]` 独立关于页、博客文章 `updated` 更新日期、字数与预计阅读时间、独立 `books/` / `blog/` / `archives/` / `tags/` 页面与可配置 `[[nav]]` 顶栏导航）。
