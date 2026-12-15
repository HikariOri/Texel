# M32b 验收报告：个人网站形态补齐

- 完成日期：2026-12-15
- 关联待办：`27`（强化个人网站形态）
- 关联 ADR：[ADR 0047](../../adr/0047-personal-site-pages.md)
- 任务清单：[TASKS.md](TASKS.md)

## 交付内容
1. **`[about]` 独立关于页（`about/index.html`）**
   - `crates/core/src/config.rs` 新增 `AboutConfig`、`NavItem` 与 `Publication` 扩展字段（`about`、`site_title`、`has_about`、`about_title`、`has_books`、`has_articles`、`nav`、`word_count`、`reading_minutes`），统一 `Publication::is_single_page()`。
   - `crates/compiler/src/publication.rs` 解析校验 `[about]`（仅允许站点与博客，拒绝独立书、越界路径与非 `.md` 文件），将其接入完整 Texel 编译管线（支持公式、静态预编译、Callout、跨作品 `@ref`、悬停预览与双向反向链接），并将跨作品相对路径改为按目录深度动态计算（`1` 级 `about/` 与 `2` 级 `books/<id>/`、`articles/<id>/` 准确互链）。
   - `crates/compiler/src/lower.rs` 允许 `about.md` 的 H1 标题独立于顶栏短导航名，同时保留单页单 H1 与禁跳级校验。
2. **博客文章 `updated` 更新日期与编译期阅读统计**
   - `blog.toml` 的 `[[articles]]` 新增可选 `updated = "YYYY-MM-DD"`，复用严格日历日期校验，早于 `date` 报 `E0002`。
   - 新增确定性中英混排字数与阅读时长统计 `compute_reading_stats`（CJK 字符逐字计 1、拉丁词按词计 1、行内公式计 1、行间公式计 4，按 300 字/分与 200 词/分向上取整）与单元测试，以独立 `.tx-reading-stats` 展示于中/日/英三语页面。
3. **首页/书籍/文章彻底分离、全量标签（文章+书籍+单章）、书籍章页去重目录与智能导航**
   - `crates/core/src/config.rs`、`crates/core/src/model.rs`、`crates/compiler/src/chapters.rs`、`crates/compiler/src/publication.rs` 为 `[book]`、`[[chapters]]`/`[[parts.chapters]]` 与 `[[articles]]` 统一支持 `tags`（禁止空白项、自动去重、v1 书籍禁止章标签），计入 `SiteStats.tags` 与增量渲染缓存哈希。
   - `crates/render-html/src/publication.rs` 将 `index.html` 改为纯粹个人主页（站点标题、简介、`[profile]` 与专栏入口卡片），书籍列表独立在 `books/index.html`、文章流独立在 `blog/index.html`，并自动生成 `blog/archives/index.html`（按年倒序时间线 + 未标日期分组）与全站统一 `tags/index.html`（标签计数云 + 书籍/章节/文章类型徽标分组）。
   - `crates/render-html/src/lib.rs` 在 v2 书籍章阅读页移除正文开头重复的 `.tx-chapter-toc` 内联目录、将本章参考文献并入左侧 `aside.tx-book-sidebar`、在章 `<h1>` 下方渲染独立 `.tx-chapter-tags`，并为含标签的独立书自动生成 `tags.html` 与侧栏标签入口。
   - 支持可选 `[[nav]]` 自定义顶栏导航（严格校验安全链接与站内相对路径，并按页面深度自动重写）；省略时统一以 `首页 / 书籍 / 文章 / 归档 / 标签 / 关于` 直达各独立页面并标亮当前页。
   - 更新 `crates/compiler/src/diagnostics.rs` 未知键拼写提示表，丰富 `examples/site` 与 `examples/textbook`（加入 `about.md`、文章 `updated`、书籍与章节 `tags`）。

## 验收命令与结果
- 红灯先行基线：`pytest tests/m32b/test_personal_site.py` 预期失败（日志保留在 `target/m32b-red.log`）。
- **Windows（本机）**：
  - `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked`：全部通过
  - `cargo test --workspace --locked`：**84 passed**（含新增 `reading_stats_counts_cjk_latin_and_math_deterministically`、`normalize_tags_trims_deduplicates_and_rejects_blank` 与 16 个 doctest）
  - `scripts/sync_site_guides.py --check` & `scripts/sync_site_demo.py --check`：通过
  - `target\debug\texel.exe check --project site` & `build --project site --output dist/m32b-check`：通过（`131 sections, 600 blocks, 0 warnings`）
  - `D:\software\miniconda3\envs\dev\python.exe -m pytest tests -q --tb=short`：**139 passed**（含 M32b 14 项、M14 含 `examples/site` 新页面、M15 官网链接与 M4 真实 Notebook）
  - `node node_modules/@playwright/test/cli.js test tests/m32b/browser.spec.js --reporter=line`：**1/1 passed**
  - `node node_modules/@playwright/test/cli.js test --reporter=line`：**47/47 passed**（全部通过，含 M32a 4/4、M32b 1/1 与全量浏览器验收）
- **WSL2 Arch Linux（`CARGO_TARGET_DIR=/tmp/texel-linux-target`）**：
  - `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked`、`cargo test --workspace --locked`、`cargo build --bin texel --locked`、`texel check --project site`：全部通过。
- **视觉截图自检与修复**：捕获 `examples/site` 的 `about`、`blog`、`archives`、`tags` 4 页截图并自检，及时发现并修复了 `about/index.html` 顶栏品牌名误显示为页面标题而非站点名的缺陷，并补上侧栏简介 `text-wrap: balance`。

## 限制与后续
- 远端 GitHub Actions Linux Python + Chromium CI 待推送触发。
- 待办 `10` 与 `27` 均已完成；下一阶段可按计划进入 **06（提炼自定义样式规范）→ 09（重做/新增主题）**，或按你意愿挑选 **26（mdBook 调研）**、**04b（丰富图谱节点）**、**29（Juggl 图谱重构评估）**、**25（CLI 命令重构）**。
