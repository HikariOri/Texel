# M33 验收报告：表格样式配置（三线表与普通表格）

- 完成日期：2026-12-16
- 关联 ADR：[ADR 0048](../../adr/0048-table-style.md)
- 任务清单：[TASKS.md](TASKS.md)

## 交付内容
1. **强类型表格样式配置（`crates/core`）**
   - 新增 `TableStyle`（`three-line` 默认 / `normal`）与 `TableConfig`（`[table] style`），挂载至 `Config.table`，保持 100% 向后兼容；非法 `table.style` 报带合法值列表的三语 `E0002`。
   - `BlockKind::Table` 新增 `#[serde(default, skip_serializing_if = "Option::is_none")] style: Option<TableStyle>`：未显式覆写单表时在 IR JSON 中省略，不破坏既有快照。
2. **解析、编译器与多层级覆盖（`crates/parser`、`crates/compiler`）**
   - `crates/parser/src/attributes.rs` 允许 `::: table` 的字符串属性 `style`。
   - `crates/compiler/src/publication.rs` 支持 v2 作品级覆盖（`book.toml` 顶层 `[table]` 与 `blog.toml` 的 `[articles.table]`），遵循「内置默认 → 根 `texel.toml` → 作品清单 → 单表覆写」优先级。
   - `crates/compiler/src/diagnostics.rs` 将 `[table]` 与 `style` 纳入 v1/v2 未知键拼写建议表。
   - `crates/compiler/src/lower.rs` 在 `::: table {style="three-line"|"normal"}`（支持引号与裸标识符，可省略 `#id` 与 `caption`）校验合法值，非法值报 `E0103` 与合法值提示。
   - `crates/compiler/src/notebook.rs` 支持 `#| tbl-style:` 指令与 `cell.metadata.texel["tbl-style"]`，未指定时继承 `[table].style`，非法值报 `E0103`。
3. **HTML 渲染、明暗主题样式与增量缓存（`crates/render-html`）**
   - 输出 `class="tx-table tx-table-<style>"` 与 `data-table-style="<style>"`，正文、反链与悬停预览统一按 `style.unwrap_or(config.table.style)` 生效。
   - 新增 `--tx-table-head-bg` 明暗主题语义变量（同步覆盖 `:root`、`:root[data-theme="dark"]` 与 `@media (prefers-color-scheme: dark)`），为 `table.tx-table.tx-table-normal` 提供完整网格边框与独立表头底色。
   - 将 `config.table.style` 纳入 `compute_global_render_hash`（并升级 schema 至 12），确保仅修改 `[table].style` 即可正确触发增量重建。
4. **规范、三语手册、官网指南与示例**
   - 同步更新 `CONFIG_SPEC.md`、`LANGUAGE_SPEC.md`、`IR_SPEC.md`、`NOTEBOOK_SPEC.md`、中/英/日三语手册（`02-project`、`03-writing`、`04-notebooks`）、`site/guide*` 与 `examples/textbook/showcase/markdown.md`（并同步至 `site/textbook`）。

## 验收命令与结果
- 红灯基线：`tests/m33/test_table_style.py` 6/6 预期失败（日志保留于 `target/m33-red.log`）。
- **Rust 检查与测试（Windows）**：
  - `cargo fmt --all --check`：通过
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`：通过
  - `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked`：通过
  - `cargo test --workspace --locked`（含 `rejects_symlink_or_junction_in_input_and_output_paths` 与新增 `table_style_defaults_and_validates` 及 16 个 doctest）：全部通过
- **M33 集成与浏览器验收**：
  - `tests/m33/test_table_style.py`：**6/6 passed**（默认三线表、全局普通表、v2 项目/书/文章/单表四级覆盖、Notebook 继承与 `#| tbl-style`、非法配置/未知键拼写/非法属性诊断、增量构建缓存失效）
  - `node node_modules/@playwright/test/cli.js test tests/m33/browser.spec.js --reporter=line`：**1/1 passed**（验证浅色/深色模式下普通表网格边框、表头底色与三线表无纵线）
  - `tests/m3/browser.spec.js`（7/7）与 `tests/browser/publication.spec.js`（17/17）：全部通过
  - `scripts/sync_site_guides.py --check` & `scripts/sync_site_demo.py --check`：通过
  - 全部内置 Demo 与官网重新构建通过（`examples/minimal-book`、`examples/minimal-blog`、`examples/textbook`、`examples/site`、`site`）。

## 限制与后续
- 当前仅提供 `three-line` 与 `normal` 两种样式；斑马纹、紧凑间距、合并单元格或自定义表格 CSS 规范留待后续（如待办 `06` 自定义样式规范）。
- 远端 Linux CI 待推送触发。
