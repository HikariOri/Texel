# 文档导航

**简体中文** · [English](README.en.md) · [日本語](README.ja.md)

| 目录 | 内容 |
|---|---|
| [manual/](manual/README.md) | **使用手册**（用户入口） · [配置与编号](manual/02-project.md) · [命令参考](manual/06-cli.md) · [公式渲染依赖](manual/07-output-themes.md#数学渲染) |
| [spec/](spec) | 权威规范：LANGUAGE、CONFIG、IR、AST、GRAPH、NOTEBOOK、NUMBERING、REFERENCE、PLUGIN、COMPILER |
| [design/](design) | PRD、架构、技术栈、[路线图](design/ROADMAP.md)、测试 |
| [Rust API](design/TESTING.md#m19-rustdoc) | 用 `cargo doc --workspace --no-deps --locked --offline` 生成本地文档，从 `target/doc/texel_compiler/index.html` 开始阅读 |
| [产品待办](design/BACKLOG.md) | 重要性、紧急度、前置依赖与验收目标 |
| [adr/](adr) | 架构决策记录 |
| [milestones/](milestones) | 阶段报告、任务清单与依赖许可审查（原始 `.log` 日志已排除出版本库） |
| [assets/](assets) | Logo 与品牌素材 |

规范之间冲突时，以 LANGUAGE_SPEC、CONFIG_SPEC、IR_SPEC 为权威。
