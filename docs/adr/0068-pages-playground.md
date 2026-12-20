# ADR 0068　官网与 Playground 共用一次 Pages 部署

状态　采纳。

官网只加载 GitHub 主题，Playground 需要全部预设和语法样例。两个项目分别校验和编译，保留独立的资源、索引与站点配置。先构建官网，再把实验站输出到其 `playground/` 子目录，避免官网构建时的目录替换覆盖实验站。

[Pages 工作流](../../.github/workflows/pages.yml)以同一提交生成并上传一份产物。通过 `TEXEL_PAGES_URL` 传递 Pages 实际基址，在项目配置中分开设置源和路径。联合构建才在官网导航中加入相对链接，单独构建官网时不生成无目标的入口。普通项目、Rust 引擎与 npm 发布条件保持不变。

[浏览器验收](../../tests/m39/pages.spec.js)覆盖首页和章节入口、目录访问、主题切换、语法目录及公开链接。操作步骤见[发布手册](../manual/11-release.md)。
