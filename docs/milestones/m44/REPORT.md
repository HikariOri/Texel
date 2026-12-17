# M44　博客与公式验收

[个人站点示例](../../../examples/site/texel.config.ts) · [媒体报告](MEDIA-REPORT.md) · [配置决策](../../adr/0054-blog-metadata-and-profile.md)

博客支持分类路径、系列顺序、摘要别名、封面、置顶、目录开关和评论偏好。主页支持位置、头像样式、社交链接、二维码及发布计数。示例二维码指向公开项目地址。评论偏好不会执行脚本。

## Windows 验证

- 旧引擎对示例新增字段报 E0002。更新后 cargo fmt --all --check、cargo clippy --workspace --all-targets --locked -- -D warnings、cargo test --workspace --locked 通过，Rust 共 55 项。
- pnpm --filter texel typecheck、build、test:build 和 test 通过。11 项 Node 测试包括旧链接、摘要冲突、草稿过滤、非法路径与配置、重复序号的相关位置和失败保留旧产物。
- node node_modules/@playwright/test/cli.js test 在 Edge 上通过 15 项。覆盖三语、窄屏个人卡、二维码与键盘焦点、置顶和目录、系列导航、分类聚合。阻断第三方网络后，验证 MathJax 右键 Copy to Clipboard → TeX Commands、KaTeX 选区复制并读取系统剪贴板。自定义公式按钮已移除。
- examples/site 使用 --no-cache 分别以 --jobs 1 和 4 构建为 21 页，37 个文件的路径和 SHA-256 全部一致。官方站默认 site/dist 目录重命名遇到 EPERM，改用独立输出目录成功构建 53 页。
- python -m unittest discover -s tests/m39 通过 5 项，覆盖四个示例和官网独立构建、Notebook、安全与格式化。
- 本机未运行 Linux CI。第三方媒体的在线交互仍需联网复验。
