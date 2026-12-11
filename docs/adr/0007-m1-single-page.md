# ADR 0007 — M1 单页编译器的阶段边界

状态：采纳；日期：2026-12-10。

ROADMAP 将完整 book tree/编号/引用放在 M2，而 CONFIG/IR 已定义全书合同。M1 不发明第二套配置：读取相同 texel.toml/book.toml，仅接受恰好一个 Part、一个 Chapter、一个 Markdown Section。多页 E0001，保留扩展空间；输出 pages/<section-id>.html，index.html 仅链接到该页，完整 TOC 留到 M2。

M1 编译器生成 owned AST → schema_version=1 BookIr，保留 numbered 意图，不生成假编号、引用或图谱。遇引用/文献/图片/图组/Notebook/注册扩展/自定义计数器等未实现功能，报 E0001 并阻断发布。普通 GFM 表格属于 M1 Markdown 兼容，具名三线表属于 M3。数学环境及 equation 的属性按现有权威规范验证，关系仅记录为 IR 关系，不在 M1 伪造 resolved graph。

在 LANGUAGE/CONFIG/COMPILER/IR 中补充明确的阶段合同：E0001 未支持阶段功能、E0002 配置错误、E0003 IO/发布失败、E0103 属性或数学语法非法、E0106 超出解析深度限制（128）；前述错误都不 panic。M1 不接受原始路径中的 ..、Windows 设备名/冒号/反斜杠，输出和输入路径逐段拒绝 symlink/reparse；这些限制用于跨平台一致和安全发布。

初始实质 crates：core（模型/配置/诊断）、parser（扩展扫描和 Markdown 树）、compiler（lowering/校验/安全发布）、render-html（结构化转义输出和本地 KaTeX）、cli。不创建 Python/GUI 空模块。CLI 暂用标准库参数解析，HTML 使用固定结构化 writer，不引入尚无必要的 clap/Minijinja。此选择减少依赖，并非把 HTML 当 AST。

构建使用本地已缓存的精确 Rust 依赖；KaTeX 0.19.1 JS/CSS/fonts/license 随 Rust 二进制嵌入，运行时不要求 Node、安装依赖或联网。check 不写构建产物，build 成功后才用 staging/backup 发布；未知/被修改的旧输出拒绝覆盖。init 只写新建或空目录，不改已有项目源。

完整 LaTeX 检查仍在浏览器；Rust 拒绝 TeX label/tag/ref 与自动 numbering 环境，浏览器渲染错误显式显示源码和位置。不将静态 check 成功称为所有 TeX 已可排版。
