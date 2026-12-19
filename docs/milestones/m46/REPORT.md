# M46 博客阅读与公开发布验收

范围见 [任务清单](TODO.md) 与 [ADR 0060](../../adr/0060-blog-publication.md)。改动集中在 Node SSG 与阅读器。沿用现有引擎 IR 与严格 CSP，无新增运行依赖。

## 验证结果

- Windows 和 WSL Arch Linux 均通过 pnpm --filter texel typecheck、build、test:build、test。Node 集成测试各 22/22。Linux 独立副本采用 Node 22.22.0、pnpm 10.34.10、冻结锁文件、cargo build --locked -p texel-engine 及 create-texel 构建。
- Windows 执行 node node_modules/@playwright/test/cli.js test，Edge 16/16。真实站点验证首页合计 663 字、375px 窄屏、时间导航、相关文章、OG 封面及系统剪贴板。按侧栏链接获取两份订阅，浏览器 DOMParser 成功解析并验证顺序。
- 临时项目分别以 jobs 1 开启草稿、jobs 3 关闭草稿构建，两份 XML 分别逐字节相等。覆盖无日期排除、部署子路径、转义、无 URL 时移除订阅和无效许可报错。
- git diff --check 通过。远端 CI 未核实，本轮未执行 Rust 全套和 Linux 浏览器测试。

## 失败记录与修正

最初发布测试报 ENOENT（rss.xml 不存在），随后缺少 og:url。补齐生成及页面集成后通过。沙盒内 Edge 启动失败，在本机重跑。页面 fetch 受 CSP 限制，验收改用 Playwright 请求实际订阅地址，保留浏览器 XML 解析。全站统计测试初次漏计 19 字附录，核对真实 IR 后补齐分卷与附录，完整回归通过。

## 范围

订阅只提供公开摘要。无日期文章仍出现在站内列表。阅读时长逐篇求和。草稿预览输出含草稿页面，不应作为公开站点部署。下一候选为 M47 主题扩展。
