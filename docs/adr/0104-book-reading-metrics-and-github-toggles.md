# ADR 0104: 整书字数与阅读时长 IR 指标及 GitHub 主题文章/书籍指标开关

- **状态**：已接受（2026-12-25）
- **关联 ADR**：[ADR 0050](0050-v2-rust-engine-and-node-ssg.md)、[ADR 0080](0080-theme-api-v2.md)、[ADR 0099](0099-config-v2-cleanup-and-theme-ownership.md)

## 背景与决策

此前 `texel-engine` 在 IR v3 中仅对 `BlogWorkIrV3` 与单个 `ChapterIrV3` 输出 `word_count` 和 `reading_minutes`，未在整书节点 `BookWorkIrV3` 上直接汇总；同时 GitHub 主题的文章列表、侧栏、归档、分类/系列页与文章/章节栏头中的字数与阅读时长为硬编码显示，书籍列表与书主页亦缺少阅读时长与字数信息。

遵循 Texel v2 架构边界（Rust 负责确定性数据，Node/主题负责展示配置）：

1. **编译器 IR v3（`BookWorkIrV3`）新增整书聚合指标**：
   - 在 `crates/core/src/ir_v3.rs` 的 `BookWorkIrV3` 中新增 `word_count: usize` 与 `reading_minutes: usize`（附 `#[serde(default)]` 兼容历史缓存 JSON）。
   - 在 `crates/compiler/src/engine_v2.rs` 中将每本书全部章节（含 `parts[].chapters` 与扁平 `chapters`）及 `appendices` 的 `word_count`、`reading_minutes` 确定性求和写入 `BookWorkIrV3`，与站点总量口径完全一致。
   - 该字段为纯内容数据，零 HTML/CSS/UI 逻辑；不使用它的主题可直接忽略。
2. **GitHub 主题专属配置 `posts` 与 `books` 开关**：
   - 在 `GitHubOptions` 中新增 `posts?: { showReadingTime?: boolean; showWordCount?: boolean }` 与 `books?: { showReadingTime?: boolean; showWordCount?: boolean }`，默认均为 `{ showReadingTime: true, showWordCount: true }`，仅在 Node 侧校验与消费，绝不进入 Rust 引擎配置。
   - **Posts**：`github.posts.showReadingTime` / `github.posts.showWordCount` 控制 GitHub 主题的 Posts 列表元信息、文章页 `GitHubBoxHead` 与右侧 `GitHubPostAside`、归档页及分类/系列页中的阅读时长与字数。
   - **Books**：`github.books.showReadingTime` / `github.books.showWordCount` 控制 GitHub 主题的 Books 列表元信息（与 Posts 列表一致采用 Primer `ClockIcon` / `TypographyIcon`）、书主页 `README.md` 栏头及单章 `GitHubBoxHead` 中的阅读时长与字数（书无字数时不渲染 0 值）。
