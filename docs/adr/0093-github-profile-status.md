# ADR 0093　GitHub 头像状态和资料图标

采纳。按用户截图和 [GitHub 状态说明](https://docs.github.com/en/enterprise-cloud@latest/account-and-profile/tutorials/personalize-your-profile#setting-a-status)，在 GitHub 主题的 profile.status 中配置公开状态，不提供在线编辑。保留 showStatus、已有 GitHub 链接和窄屏隐藏规则。只有文字时使用 💭，无内容时只显示笑脸。忙碌状态展开时边框为黄色。指针和键盘均可展开。

使用 [GitHub emoji 清单](https://api.github.com/emojis) 和 [gemoji](https://github.com/github/gemoji) 的 Unicode 数据。构建时本地解析，页面不加载远程资源。专用图片短码用本地图标或近似字符替代。静态站无组织身份验证，限定组织的内容不写入页面。公开状态的过期时间由浏览器判断，过期不代表删除公开源码。

关注行按文字基线排版，Instagram 采用实心相机图标。

- [x] 校验短码、组合 emoji、状态字段和公开范围。
- [x] 验证悬停、焦点、过期、空状态、图标及明暗色。
- [x] 更新手册与规范，检查构建结果。
