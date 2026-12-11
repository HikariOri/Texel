# ADR 0002 — pulldown-cmark 与原始数学文本

日期：2026-12-10。状态：采纳用于 M1 候选。

pulldown-cmark 0.13.6 的 offset events 配合有栈 fence scanner，通过 22 个 Rust 测试，覆盖 20+ 输入：中文/emoji、CRLF、嵌套、EOF、引号/转义、跨行属性、代码保护区、非法容器、GFM table math。

重要实测：表格 `$\|y\|$` 的 InlineMath payload 是 `|y|`，而对应 source range 保留 `$\|y\|$`。直接采用 payload 会丢失 TeX 范数命令。采纳原始源 span 取 TeX，去除定界符，不以 Markdown 解码结果替换它。`\vert` 保持不变。

不尝试用全局 regex 改写源文件；不把 HTML 当 AST。扫描器仅为位置及保护区可行性原型，完整属性 schema、诊断恢复、AST lowering 在 M1 完成；这些能力不能由当前通过数推断。

无需切换 comrak：候选已满足本阶段位置门禁，且已有明确方案保留原始 TeX。
