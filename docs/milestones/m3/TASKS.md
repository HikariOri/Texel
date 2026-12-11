# M3 任务与验收

- [x] 阅读 M3 权威规范（三线表、图组、CSL、双数学引擎）与 M0 原型，记录 ADR 0009。
- [x] 先编写 T08–T12 失败 fixture 与 CLI 测试，保留红灯输出。
- [x] 扩展 core：启用 `[bibliography]` 与 `math.renderer = "mathjax"`、新增 Figure/FigureGroup/Table/Bibliography/Citation IR 与 ResolvedBook 文献结构。
- [x] 扩展 parser：解析 `::: table`、`::: figure-group`、`::: bibliography`、独立图片尾随属性与 `[@key, locator]` 引用组。
- [x] 实现 compiler：资源安全读取/哈希/SVG 净化、图组矩形布局校验（E0701/E0702）、图表/子图编号、Hayagriva/CSL 文献解析（E0401/E0402）与 `book`/`chapter` scope。
- [x] 扩展 render-html：内置 MathJax 4.1.3 离线 SVG 资源与 `HAYAGRIVA-NOTICE`，渲染三线表、响应式图组网格、参考文献页/块与 KaTeX/MathJax 双引擎。
- [x] Rust unit/integration/golden 测试（含中英文 CSL golden、SVG 净化、图组校验）与真实离线浏览器 T08–T12 E2E 验证。
- [x] Windows/Linux 本机全套验证与 CI 更新。
- [x] 许可证/锁文件核查、M3 阶段报告、已知限制与 M4 计划。
