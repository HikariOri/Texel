# ADR 0093　GitHub 头像状态和资料图标

采纳。按用户截图和 [GitHub 状态说明](https://docs.github.com/en/enterprise-cloud@latest/account-and-profile/tutorials/personalize-your-profile#setting-a-status)，在 GitHub 主题的 profile.status 中配置公开状态，不提供在线编辑。保留 showStatus、已有 GitHub 链接和窄屏隐藏规则。只有文字时使用 💭，无内容时只显示笑脸。忙碌状态展开时边框为黄色。指针和键盘均可展开。

使用 [GitHub emoji 清单](https://api.github.com/emojis) 和 [gemoji](https://github.com/github/gemoji) 的 Unicode 数据。构建时本地解析，页面不加载远程资源。专用图片短码用本地图标或近似字符替代。静态站无组织身份验证，限定组织的内容不写入页面。公开状态的过期时间由浏览器判断，过期不代表删除公开源码。

统计行使用 Primer `GraphIcon` 并按 14px/21px 行内文字基线排版。`Links` 与 `Site total` 桌面端采用同级的无边框纵向区块与 Primer Octicons（GitHub、邮箱、外链、字数 `TypographyIcon`、阅读时长 `ClockIcon`，字数按千分位分组），移动端 `Links` 收为 32×32 图标按钮。Instagram 采用实心相机图标。

对照 Windows 截图，状态 emoji 以 15px 字号在 20px 方框中居中，保留 38px 徽标外径。Edge 下 🏠 可见区域约为 16×14px。

根据 60fps 录屏，悬停或聚焦时徽标左缘和图标不动，右缘约 200ms 内展开至内容宽度。文字淡入并在空间不足时显示省略号。展开时使用贴近边框的阴影和向下扩散的柔和阴影，明暗主题分别设置颜色。移出后立即收起并恢复原阴影。减少动态效果时跳过动画。

- [x] 校验短码、组合 emoji、状态字段和公开范围。
- [x] 验证悬停、焦点、过期、空状态、图标及明暗色。
- [x] 核对状态 emoji 字号和行高，确认外圈尺寸不变。
- [x] 验证展开中间帧、移出收起和减少动态效果。
- [x] 更新手册与规范，检查构建结果。
