# ADR 0054　博客元数据与个人站点配置

状态：已采纳。当前行为仍以 [CONFIG_SPEC](../spec/CONFIG_SPEC.md) 和 [IR_SPEC](../spec/IR_SPEC.md) 为准。

## 背景

旧 Hexo 博客 41 篇 Markdown 中，40 篇声明 categories 和 description，3 篇声明 layout，1 篇声明 series。按字段出现次数统计，不代表值均有效。现有 Texel 已提供 tags、summary 和 site.profile。目标是减少迁移时的信息损失，同时保持 [ADR 0050](0050-v2-rust-engine-and-node-ssg.md) 的分层。

## 决策

- Rust 仅解析博客 Frontmatter、校验关系、保留 UTF-8 字节诊断位置，输出强类型作品数据。description 在输入端归一为 summary，避免两个摘要来源。仅对可发布集合检查系列序号冲突。
- 分类表示一条有序路径，标签表示无序关联，系列表示阅读次序。三者独立。多路径分类与任意 layout 名称留待另议，避免将主题模板名固化进 IR。
- Node 读取全站与个人资料配置，从可见作品构造索引、统计和导航，负责资源发布、React 页面、三语文案和无障碍交互。个人联系方式不进入 Rust。仅显式配置的公开字段出现在页面。
- 保留 links 与旧目录结构。新增字段可选。升级后执行完整构建重新生成带 options 的 IR，再进行样式热更新。新增页面和 UI 不改变已有文章 URL。
- 不自动导入 Hexo 配置、插件或脚本。comments 仅表达展示意愿，不能授权加载第三方资源。若暂未提供评论集成，应在手册明确说明。

## 代价与替代方案

单路径无法表达 Hexo 的多分类树，迁移时需作者选择主路径。直接复制 NexT 的 YAML 配置会引入第二个全站配置入口，故沿用 texel.config.ts。后续主题通过统一数据读取资料，展示位置由布局决定。

索引使用 categories/ 和 series/，详情路径取完整名称路径 JSON 数组的 SHA-256 前 24 位十六进制。这样同名子分类可以位于不同父分类下，标签文本不会参与文件系统路径解析。二维码仅允许本地 PNG、JPEG、WebP，避免引入可执行的 SVG 内容。
