# ADR 0048　表格样式配置（三线表与普通表格）

2026-12-16 · 采纳

## 背景

Texel 先前将全部 Markdown GFM 表格、`::: table` 容器表格与 Notebook 输出表格统一渲染为学术三线表（上下 2px 粗线、表头下 1px 横线、无纵线）。实际写作中，部分站点、书籍、文章或特定数据对比表更适合使用带完整单元格边框与表头底色的普通表格。用户需要既能统一配置默认表格样式，也能针对单个表格单独覆写。

## 决策

1. **强类型表格样式枚举 `TableStyle`**：
   - 在 `texel-core` 定义 `TableStyle` 枚举，支持两个规范值：
     - `three-line`（默认）：学术三线表，保持 100% 向后兼容；
     - `normal`：普通表格，具备完整网格边框与独立表头底色。
2. **多层级统一配置与覆盖顺序**：
   - 根清单 `texel.toml`（v1 与 v2）新增可选表 `[table]`，含字段 `style = "three-line" | "normal"`，默认 `"three-line"`。
   - v2 作品清单支持按作品覆盖：`book.toml` 顶层可选 `[table]`，`blog.toml` 的 `[[articles]]` 下可选 `[articles.table]`，遵循与 `[math]`、`[theme]`、`[bibliography]` 相同的「内置默认 → 根清单 → 作品清单 → 单表覆写」优先级。
   - 非法 `table.style` 值返回 `E0002` 三语错误；`[table]` 内未知键纳入 `diagnostics.rs` 拼写建议表。
3. **单表覆写语法与 IR 契约**：
   - `::: table { ... }` 容器新增可选字符串属性 `style="three-line" | "normal"`（支持引号与裸标识符写法），允许不写 `#id` 或 `caption` 仅用于切换单表样式；非法值返回阻断性诊断 `E0103`（附合法值提示）。
   - Notebook 代码单元新增可选指令 `#| tbl-style: three-line | normal`（及等效 `cell.metadata.texel["tbl-style"]`），未指定时继承项目/作品 `[table].style`，非法值报 `E0103`。
   - `BlockKind::Table` 新增 `#[serde(default, skip_serializing_if = "Option::is_none")] style: Option<TableStyle>`：未在单表显式指定时保持 `None`（序列化省略，避免无故改动既有 IR 快照），渲染期解析为 `style.unwrap_or(config.table.style)`。
4. **HTML 语义输出、明暗主题样式与增量缓存**：
   - 渲染器在 `<table>` 输出 `class="tx-table tx-table-three-line"` 或 `class="tx-table tx-table-normal"`，并附加 `data-table-style="three-line" | "normal"`，保留全部既有编号、表题在表上、列对齐与悬停预览行为。
   - CSS 为 `normal` 表格新增明暗主题自适应的表头底色变量 `--tx-table-head-bg`（同时覆盖 `:root`、`:root[data-theme="dark"]` 与 `@media (prefers-color-scheme: dark)`），确保在浅色与深色模式的书籍页、博客卡片与悬停预览中均层次清晰。
   - 将 `config.table.style` 纳入 `render-html` 全局渲染哈希，确保仅修改 `[table].style` 即可正确触发增量重建。
