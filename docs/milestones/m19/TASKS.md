# M19　公开 Rust 接口文档

[待办 19](../../design/BACKLOG.md) · [ADR 0034](../../adr/0034-public-rustdoc.md)

- [x] 先用严格的 Rustdoc 检查复现公开项缺少文档，保留本地失败输出。
- [x] 核对 core、parser、compiler、render-html 的公开类型、字段、方法与错误条件。
- [x] 添加可执行示例，验证位置、配置、解析、编译、图谱、取消及阅读链接。
- [x] 更新三语文档入口和双平台 CI，在 Windows 与 WSL Linux [本地复验](REPORT.md)。
