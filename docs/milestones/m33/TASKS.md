# M33　表格样式配置（三线表与普通表格）

[ADR 0048](../../adr/0048-table-style.md)

- [x] 先添加 failing 验收测试（[tests/m33/test_table_style.py](../../../tests/m33/test_table_style.py) 与 [tests/m33/browser.spec.js](../../../tests/m33/browser.spec.js)），记录红灯基线（`target/m33-red.log`）。
- [x] 在 `texel-core` 新增 `TableStyle`、`TableConfig`、`Config.table` 与 `BlockKind::Table.style`（缺省省略序列化）。
- [x] 在 `texel-parser` 允许 `::: table` 的 `style` 属性并校验类型。
- [x] 在 `texel-compiler` 实现 `[table]` 校验、v2 作品覆盖（`book.toml` / `blog.toml`）、未知键拼写提示、`::: table {style=...}` 降级校验、Notebook `#| tbl-style:` 指令与全管线适配。
- [x] 在 `texel-render-html` 实现 `tx-table-three-line` / `tx-table-normal` 类名、`data-table-style` 属性、明暗主题 CSS 与全局渲染缓存哈希更新。
- [x] 同步更新 [CONFIG_SPEC.md](../../spec/CONFIG_SPEC.md)、[LANGUAGE_SPEC.md](../../spec/LANGUAGE_SPEC.md)、[IR_SPEC.md](../../spec/IR_SPEC.md)、[NOTEBOOK_SPEC.md](../../spec/NOTEBOOK_SPEC.md)、三语手册、官网指南与示例，完成全量 Rust / Python / Playwright 验收并填写 [REPORT](REPORT.md)。
