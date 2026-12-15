# M32b 任务清单：个人网站形态补齐

关联待办：[BACKLOG.md](../../design/BACKLOG.md) `27`
关联 ADR：[ADR 0047](../../adr/0047-personal-site-pages.md)

## 任务拆解
- [x] **T1（红灯先行）**：新增 `tests/m32b/test_personal_site.py` 与 `tests/m32b/browser.spec.js`（并加入 `playwright.config.js`），覆盖：
  - `[about]` 编译 `about/index.html`（含静态数学、Callout、跨作品 `@ref`、反向链接与报错校验）；
  - `articles.updated` 日期渲染及非法/早于 `date` 报 `E0002`；
  - 确定性中英混排字数与阅读时长渲染；
  - `books/index.html`、`blog/index.html`、`blog/archives/index.html`、`blog/tags/index.html` 完整生成、排序、标签锚点跳转、暗黑模式与零外链请求；
  - 默认智能导航与自定义 `[[nav]]`（含危险 `javascript:` / `..` 路径拒绝）。
- [x] **T2（配置、校验与阅读统计）**：
  - `crates/core/src/config.rs`：新增 `AboutConfig`、`NavItem`，扩展 `Publication`（`about`、`has_about`、`about_title`、`has_books`、`has_articles`、`nav`、`word_count`、`reading_minutes`）；
  - `crates/compiler/src/diagnostics.rs`：更新 `ManifestKind` 支持 `about`、`nav` 与 `articles.updated`；
  - `crates/compiler/src/publication.rs`：解析并校验 `[about]`、`[[nav]]`、`articles.updated`，实现 `compute_reading_stats`（带单测），支持 1 级深度作品（`about/`）的跨作品引用与反链相对路径。
- [x] **T3（HTML 渲染与样式）**：
  - `crates/render-html/src/publication.rs`：渲染 `books/index.html`、`blog/index.html`、`blog/archives/index.html`、`blog/tags/index.html`，补齐首页分区直达链接与可配置/智能顶栏导航，输出文章 `.tx-reading-stats`；
  - `crates/render-html/src/lib.rs`：为 `m.about == true` 渲染扁平通透 `about/index.html` 壳层，动态计算 `home` 返回相对路径；
  - `crates/render-html/src/assets.rs`：补充书架卡片、博客文章流、年份归档时间线、标签云、阅读时长与关于页的浅/深色样式。
- [x] **T4（示例与文档同步）**：
  - 丰富 `examples/site`（加入 `about.md`、文章 `updated` 与第二篇文章演示归档/标签）；
  - 更新 `docs/spec/CONFIG_SPEC.md`、三语 `docs/manual/{,en/,ja/}{02-project,09-publication}.md`、`site/guide*/`（运行 `sync_site_guides.py --check`）、`ROADMAP.md`、`BACKLOG.md`、`CHANGELOG.md` 与 `docs/milestones/m32b/REPORT.md`。
- [x] **T5（全量验收与截图）**：
  - Windows：`cargo fmt`、`clippy`、严格 `cargo doc`、`cargo test --workspace --locked`、`pytest`、Playwright（含 M32b）、`site` 构建与校验；
  - WSL Linux：`cargo fmt`、`clippy`、严格 `doc`、`cargo test --workspace --locked`；
  - 捕获 `about` / `blog` / `archives` / `tags` 真实截图供审阅。
