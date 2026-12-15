# ADR 0043　内置 CSL 语言与样式归档处理

Hayagriva 0.10.1 的 `archive::locales` 对每项解码结果调用 `unwrap`。直接按相同顺序解码公开的 `LOCALES`，复用已锁定的 `ciborium 0.2.2`（Apache-2.0），任一项失败即返回 `E0002`，避免部分语言数据改变引用结果。依赖清单只新增直接依赖关系。

内置样式（`gb-t-7714-2015-numeric`、`apa`、`ieee`）通过 `bundled_csl_style` 显式映射到对应的 `ArchivedStyle` 枚举变体（不再通过 `by_name("ieee")` 运行时检索并静默回退到国标样式），并单独验证三种内置样式归档均可解码为 `Style::Independent` 且产出各异。由于 `ArchivedStyle` 的原始字节接口在 Hayagriva 0.10.1 中仍为私有，样式读取保持调用 `ArchivedStyle::get()`，不引入无法构造失败用例验证的假性降级分支。
