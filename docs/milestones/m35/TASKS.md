# M35 任务清单：Rust 纯数据引擎（`texel-engine`）与 IR v3 契约

- 关联 ADR：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- 关联规范：[CONFIG_SPEC](../../spec/CONFIG_SPEC.md) · [IR_SPEC](../../spec/IR_SPEC.md) · [COMPILER_SPEC](../../spec/COMPILER_SPEC.md) · [GRAPH_SPEC](../../spec/GRAPH_SPEC.md) · [LANGUAGE_SPEC](../../spec/LANGUAGE_SPEC.md)
- 对应待办：`V2-01`、`V2-02`

## 任务项
- [x] 在 `texel-core` 定义 IR v3 数据契约（`ir_v3.rs`）：`EngineConfig`、`SiteIrV3`、`GraphV3`、`SearchIndexV3`、`DiagnosticsReportV3`、`AssetsManifestV3`、结构化 `StyledSpanV3` 与 `EngineDiagnosticV3`（`key + params`）。
- [x] 在 `texel-parser` 实现零外部依赖、保留精确 UTF-8 字节 span 的 YAML Frontmatter 解析器（`frontmatter.rs`），并在正文 AST 解析后准确偏移 span。
- [x] 在 `texel-compiler` 实现 v2 引擎管线（`engine_v2.rs`）：
  - [x] 内容发现与安全校验：`blogs/<slug>/index.md`、`books/<slug>/index.md`（`parts` / `chapters` 互斥）、`books/<slug>/<part>/index.md`、原子单文件章（`*.md` / `*.ipynb`）、`about/index.md`（或 `about.md`）。
  - [x] 标题层级与一致性校验（`E0105`）：博客必填 Frontmatter `title` 且须与 `#` 一致；书/Part 可选 `#` 写了须一致；单章 `#` 恒为章标题、`##` 恒为节标题、Frontmatter `title` 可选写了须一致。
  - [x] 复用解析、降级、编号、跨作品引用、反链、Hayagriva CSL（转为结构化 `StyledSpanV3`，零 HTML）、Notebook 安全净化与知识图谱，输出零 HTML、零 `.html` 路径的纯确定性 JSON 与内容哈希资产。
  - [x] 样式属性（如表格 `style="normal"|"three-line"`、图片 `width`/`align`）作为 `meta.attrs` 纯元数据透传。
- [x] 新建 `crates/engine`（`texel-engine` 可执行文件，不依赖 `texel-render-html`），支持 `compile` / `check` / `format` / `trust` 与 `--config-stdin`。
- [x] 新增覆盖完整站点编译、失败阻断、Notebook 单章、`format` 子命令与字节级确定性的集成测试（`crates/engine/tests/engine_v2.rs`）。
- [x] 全量运行 `cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo doc`、`cargo test --workspace --locked` 并产出 `REPORT.md`。
