# M31　Callout 语法与渲染

[待办 28](../../design/BACKLOG.md) · [ADR 0045](../../adr/0045-callout.md)

- [x] 先添加 failing 浏览器测试（[tests/m31/browser.spec.js](../../../tests/m31/browser.spec.js)），验证双语法、折叠交互、未知类型报错 `E0103`、明暗主题样式与内嵌公式/引用。
- [x] 在 `texel-core` 新增 `CalloutKind`、`CalloutFold`、`Block::Callout`、`BlockKind::Callout` 与保留容器 `callout`。
- [x] 在 `texel-parser` 实现引用块 `> [!type][+|-]` 结构化识别、转义保护与 `::: callout` 属性校验，未知类型报 `E0103` 三语错误。
- [x] 在 `texel-compiler` 全管线（lower、number、resolve、bib、graph、math_static、notebook、format）接入 `BlockKind::Callout`。
- [x] 在 `texel-render-html` 实现 `<aside>` / `<details>` 语义渲染、静态 SVG 图标与明暗主题 `--tx-callout-*` 样式。
- [x] 同步更新 [LANGUAGE_SPEC.md](../../spec/LANGUAGE_SPEC.md)、[IR_SPEC.md](../../spec/IR_SPEC.md)、三语写作手册与官网指南，完成 Windows 全量与 WSL Linux Rust 验收并填写 [REPORT](REPORT.md)。
