# M32a 任务清单：唯一默认旗舰主题与三壳层布局

关联待办：[BACKLOG.md](../../design/BACKLOG.md) `10`、`27`（M32a 视觉壳层切片）
关联 ADR：[ADR 0046](../../adr/0046-flagship-default-theme.md)

## 任务拆解
- [x] **T1（红灯先行）**：新增 `tests/m32a/browser.spec.js` 并加入 `playwright.config.js`，覆盖：
  - 旧主题名（`github` / `newsprint` / `night` / `academic`）被拒绝；
  - 唯一默认主题在首页（`tx-shell-home` 扁平风 + 非对称 Hero + 学术蓝）、博客文章（`tx-shell-post` 双栏卡片 + TOC/概览切换 + 滚动百分比回顶）、书籍阅读（`tx-shell-book` 可折叠与可拖宽章节目录树 + 上下章翻页 + 暗黑纯深炭灰）的真实渲染与交互；
  - Sans/Serif 字体切换与 `localStorage` 持久化；
  - 窄屏响应式抽屉与零外部非 math 请求。
- [x] **T2（清理旧主题）**：
  - `crates/core/src/config.rs` 收拢 `BUILTIN_THEMES = &["default"]`；
  - 删除 `crates/render-html/src/themes.rs` 与 `THEME_JS_NIGHT_PREF`；
  - 更新 `crates/cli/src/main.rs` 帮助说明与单测。
- [x] **T3（三壳层 HTML 结构与增量哈希）**：
  - `crates/compiler/src/publication.rs`：向站点内文章传递站点 `profile` 与站点统计信息（文章数/书数/标签数），供博客侧栏概览展示；
  - `crates/render-html/src/publication.rs`：重构首页 `tx-shell-home`（毛玻璃顶栏、非对称 Hero、细线分区、等宽日期列文章流、页脚与回顶），保留全部既有测试类与文本契约；
  - `crates/render-html/src/lib.rs`：构建书籍 `tx-shell-book`（左侧全高章节目录树、拖宽手柄、折叠按钮、v2 章节上下页导航）与博客文章 `tx-shell-post`（双栏卡片 + 左侧 TOC/概览切换侧栏），升级 `compute_global_render_hash` 纳入书籍目录结构摘要并保持正文编辑增量复用；顶栏加入 `.tx-font-toggle`，页面底部加入 `.tx-back-to-top` 滚动百分比按钮。
- [x] **T4（统一 CSS & JS 视觉系统）**：
  - `crates/render-html/src/assets.rs`：重构 `THEME_CSS`（学术蓝/墨蓝浅色 + NexT 纯深炭灰暗黑 + Sans/Serif 双字体 + 三壳层样式 + 数学/Callout/代码/灯箱/图谱协调 + 响应式抽屉）与 `THEME_JS` / `TEXEL_JS`（同步主题/字体/侧栏宽度恢复、侧栏折叠与拖拽调宽、TOC/概览切换与滚动高亮、回顶百分比）。
- [x] **T5（同步旧测试与文档）**：
  - 更新 `crates/render-html/src/lib.rs`、`crates/cli/tests/publication.rs`、`tests/m3/browser.spec.js`、`tests/browser/publication.spec.js` 中对已移除旧主题的旧断言；
  - 更新 `docs/spec/CONFIG_SPEC.md`、三语 `docs/manual/{,en/,ja/}{02-project,06-cli,07-output-themes,09-publication}.md`、`site/guide*/`（运行 `scripts/sync_site_guides.py`）、`ROADMAP.md`、`BACKLOG.md`、`CHANGELOG.md` 与 `docs/milestones/m32a/REPORT.md`。
- [x] **T6（全量验收与视觉截图）**：
  - Windows：`cargo fmt`、`clippy`、严格 `cargo doc`、`cargo test --workspace --locked`、`pytest`、全量 Playwright（含 M32a）、`sync_site_guides.py --check`、`texel check/build --project site`；
  - WSL Linux：`cargo fmt`、`clippy`、严格 `doc`、`cargo test --workspace --locked`；
  - 输出真实渲染截图（首页浅/暗、博客文章、书籍章节阅读）给用户直观审阅。
