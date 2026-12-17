# ADR 0056　统一浏览器端公式渲染

状态：已采纳（M44-F）

读者需要复制原始 LaTeX。移除 math.mode、静态预编译及其缓存分支。保留 renderer、宏与严格检查配置。旧 JS 配置中多余的 mode 不再生效，TypeScript 项目应删除该字段。

SSG 在文本与 data-tex 中保留转义后的公式。浏览器从站点本地资源加载 KaTeX 或 MathJax，禁止 CDN 回退。MathJax 公式可右键选择 Copy to Clipboard → TeX Commands。KaTeX 使用选中复制，按 Ctrl+C 或 ⌘C。不添加自定义复制按钮。禁用 JS 时显示 TeX 源码。公式错误在浏览器中显示，构建成功不保证所有 TeX 语法都能排版。

外部交互媒体遵循 [ADR 0055](0055-provider-embeds.md)，与公式资源分开验收。
