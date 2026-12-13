# M19　公开 Rust 接口文档验收

2026-12-13 · [待办 19](../../design/BACKLOG.md) · [ADR 0034](../../adr/0034-public-rustdoc.md)

首次启用 `-D missing_docs` 时，仅 texel-core 就有 522 条缺失文档诊断。原始输出保留在本地忽略文件 `target/m19-red.log`。补齐字段、枚举成员、方法及接口约定后，五个工作区成员均通过严格文档生成。Rust 源文件只修改了注释和空行。

| 库 | 可运行示例 | 验证内容 |
|---|---:|---|
| texel-core | 4 | v1 配置默认值与错误码、UTF-8 和 CRLF 位置、限定 ID、相对路径 |
| texel-parser | 5 | 段落与标题、片段字节偏移、跨作品引用与错误位置、文献定位、TeX 命令限制 |
| texel-compiler | 5 | 路径重叠、v2 选书输出目录、预先取消、项目检查与发布、局部图和反链 |
| texel-render-html | 1 | 同页片段与跨目录书目链接 |

编译示例使用真实的 `init_project` 和 `HtmlBackend`。检查时断言目录未发布，构建后验证首页存在。图谱示例从编译结果查询节的父章，并验证未知节点诊断。示例不使用私有接口。

## 本地验证

- Windows 运行 `cargo fmt --all --check` 和 `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`，均通过。
- Windows 与 WSL Arch Linux 按[测试指南](../../design/TESTING.md#m19-rustdoc)生成文档，均无警告。两端 `cargo test --workspace --locked --offline` 各通过 59 项原有测试与 15 项文档示例。WSL 使用已有离线源和独立构建目录。
- 远端 CI 待运行。未改变 CLI 行为、清单格式、依赖或分发流程。下一阶段建议先做待办 16a，完善标题冲突和配置拼写错误的修复提示。
