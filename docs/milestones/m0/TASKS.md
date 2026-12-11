# M0 技术预研任务清单

- [x] 完整阅读总览及详细规范；确认不进入 M1、不开发完整 GUI。
- [x] 用户授权本次联网、下载必要项目依赖（2026-12-10）。
- [x] 先运行 Rust failing fixture，保存 red.log。
- [x] parser：22 tests，原始 UTF-8/CRLF spans、保护区、嵌套、GFM math。
- [x] nbclient：Windows/Linux 真实 kernel，共享变量、PNG/Markdown MIME、进程终止。
- [x] CSL：真实 BibTeX 导入、两种样式 golden、重复引用、locator、XML 安全补丁。
- [x] render：20 公式、KaTeX/MathJax 离线浏览器、相同锚点编号。
- [x] graph：1000 nodes/3000 edges、局部筛选、点击。
- [x] 固定版本、锁文件、许可证/安全公告检查、Windows/Linux CI 配置。
- [x] ADR、真实测试报告、限制和下一阶段计划。
- [ ] 提交后运行远端 CI（当前无运行证据，不计为通过）。

仅全部必需门禁满足才能宣布 M0 完成。缺少环境不是通过；CI 配置不是 CI 运行证据。
