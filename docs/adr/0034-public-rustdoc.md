# ADR 0034　公开 Rust 接口文档

2026-12-13 · 采纳 · [待办 19](../design/BACKLOG.md)

四个库的 API 文档和示例与对应 Rust 声明放在一起。沿用现有英文注释，说明参数、返回结果、错误和副作用。三语文档导航提供本地生成命令。CLI 参数仍以命令帮助和使用手册为准，语法、配置和 IR 格式仍以各自规范为准。

Windows 与 Linux CI 使用 `cargo doc --workspace --no-deps --locked --offline`，仅在生成工作区文档时设置 `RUSTDOCFLAGS="-D warnings -D missing_docs"`。这会阻止新增公开项缺少说明、文档链接无法解析等问题。沿用 `cargo test --workspace` 执行文档示例。

编译器示例通过现有开发依赖调用 HTML 后端，在独立的临时目录创建项目。示例检查实际输出和诊断，不授权 Notebook，不启动服务，不下载依赖。命令与验证方法见[测试指南](../design/TESTING.md#m19-rustdoc)。
