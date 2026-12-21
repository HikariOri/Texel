# ADR 0080　Theme API v2 与 GitHub 配置

状态：采纳。延续 ADR 0050、0064、0078、0079。[设计评审](../design/THEME_API_V2_PROPOSAL.md)记录方案，最终接口以[规范](../spec/THEME_API_V2.md)为准。

- 站点显式选择内置 ID、已导入的主题或兼容集合。reader 归站点。v1 对象继续适配，冲突报错。无自动目录执行。
- 内置 GitHub 配置和首页组件在 Node 端独立模块内维护，通过 texel/themes/github 发布。旧独立 CSS 包保留 v1 入口。其他内置布局沿用现有配置。
- 第三方通过 texel/theme 接入，同步 Standard Schema v1 校验，显式声明样式、本地资源及词条。只允许固定 layout、同结构 skin 集合和已有内置集合。所有选项、构建函数和绝对路径留在 Node 侧。
- 对照引擎配置时，真实 check 对 part=none、chapter=part 报 E0301，缺字段计数器也不能反序列化。公共类型与配置参考按现有引擎收窄，不改编号算法或请求结构。
- [x] 类型正反例、非法输入、旧配置、Rust 请求等价
- [x] GitHub 卡片、资料和活动区及主题间隔离
- [x] 独立主题资源、组件、本地化、离线打包及真实浏览器验收
- [x] 手册、示例、配置参考与预览
