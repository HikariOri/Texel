# M35 验收报告：Rust 纯数据引擎（`texel-engine`）与 IR v3 契约

- 完成日期：2026-12-16
- 关联 ADR：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- 任务清单：[TASKS.md](TASKS.md)

## 交付内容

1. **强类型 IR v3 与引擎配置契约（`crates/core/src/ir_v3.rs`）**
   - 定义 `EngineConfig`（接收自 `--config-stdin` JSON，仅含编译相关字段，不含任何主题/样式/UI i18n 字段）。
   - 定义纯数据 `SiteIrV3`、`GraphV3`、`SearchIndexV3`、`DiagnosticsReportV3`、`AssetsManifestV3`，采用逻辑定位（`work_id` / `page_id` / `anchor`），零 `.html` 路径、零 HTML 模板字符串；诊断输出 `key + params + fallback_message` 结构化载荷供前端 i18n 渲染。
2. **零外部依赖、字节 span 精确对齐的 YAML Frontmatter 解析器（`crates/parser/src/frontmatter.rs`）**
   - 支持 UTF-8 BOM、CRLF/LF、标量/引号转义、布尔值、行内流式数组 `[...]` 与块级列表 `- item`，检测未闭合块（`E0101`）与重复键（`E0102`），并将后续 Markdown AST 与全部诊断 span 精确偏移回原文件字节位置。
3. **v2 内容发现与纯数据编译管线（`crates/compiler/src/engine_v2.rs` + `crates/compiler/src/bib.rs`）**
   - 自动发现 `books/<slug>/index.md`（严格校验 `parts` / `chapters` 互斥）、`books/<slug>/<part>/index.md`、单文件原子章（`*.md` / `*.ipynb`，拒绝 `\include`）、`blogs/<slug>/index.md` 与 `about/index.md` / `about.md`（互斥）。
   - 严格校验标题一致性（`E0105`）：博客 `#` 必须与 Frontmatter `title` 一致；书/Part 与原子章可选匹配，冲突时同时指出正文 `#` 与 Frontmatter `title` 两处精确行列。
   - 在 `bib.rs` 新增 `resolve_bibliography_v3`，直接将 Hayagriva `ElemChildren` 转换为结构化 `StyledSpanV3`（支持斜体/粗体/小型大写/上下标/协议校验链接，零 HTML）。
   - 表格单表样式（`style="normal"|"three-line"`）与图布局（`width`/`align`）通过 `meta.attrs` 纯元数据透传给前端；默认表省略 `style` 以继承前端 `texel.config.ts`。
   - 原子 staging 目录写出 5 份 JSON 与净化后的内容哈希资产，编译失败时完整保留旧输出目录，拒绝输出目录与源目录重叠。
4. **独立纯数据二进制 `crates/engine`（`texel-engine`）**
   - 依赖树验证（`cargo tree -p texel-engine`）：仅依赖 `texel-compiler`、`texel-core`、`clap`、`serde`、`serde_json`，**零 `texel-render-html` 依赖**，且零新增第三方 crate。
   - 实现 `compile`、`check`、`format`、`trust` 四个内部子命令与规范退出码（`0` / `1` / `2`）。

## 验收命令与真实结果

- `cargo fmt --all --check`：通过
- `cargo tree -p texel-engine --depth 2 --locked`：确认无 `texel-render-html` 依赖
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：0 warnings 通过
- `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked`：0 warnings 通过
- `cargo test --workspace --locked`（含 `texel-engine` 新增 3 组端到端集成测试、`texel-parser` 新增 2 组 Frontmatter 单测、全部 17 个 doctest 及 Windows `rejects_symlink_or_junction_in_input_and_output_paths`）：全部通过

## 限制与下一步

- 当前 M35 仅交付 Rust 纯数据引擎内核与 IR v3 契约，v1 `texel` CLI 与 `crates/render-html` 仍保留并全量通过回归，待 M39 统一切换移除。
- 下一里程碑：**M36（Node.js CLI、`texel.config.ts`、`texel new book/part/chapter/blog` 与全前端 i18n）**。
