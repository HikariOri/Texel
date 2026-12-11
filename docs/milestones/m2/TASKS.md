# M2 任务与验收

- [x] 阅读 NUMBERING_SPEC、REFERENCE_SPEC、CONFIG_SPEC、IR_SPEC、TESTING，记录 ADR 0008。
- [x] 先编写 T04–T07、T22、T23 失败 fixture 与 CLI 测试，保留红灯输出。
- [x] 扩展 core：多页 book.toml、`[numbering]` 配置校验、大小写碰撞检测与 ResolvedBook/Symbol/ResolvedRef 模型。
- [x] 扩展 parser：结构化解析 `@id`、`@ref(...)`、`@refs(...)`（校验 `format`/`text` 互斥与合法 ID）。
- [x] 实现 compiler：多文件解析、确定性编号（E0301）、全局符号表（E0202/W0203）、前向/跨 Part 引用与关系解析（E0201/E0204/E0205）、输出 `resolved.json`/`symbols.json`。
- [x] 扩展 render-html：生成 `index.html`（全局 TOC）、`parts/<id>.html`、`chapters/<id>.html`、`pages/<id>.html`（H2–H6 outline、独立编号元素、相对链接、上下页导航）。
- [x] Rust unit/integration/golden 测试（含 T04–T07、T22、T23）与真实离线浏览器 E2E 测试。
- [x] Windows/Linux 本机全套验证与 CI 工作流更新。
- [x] 锁文件/许可核查、M2 阶段报告、已知限制与 M3 计划。
