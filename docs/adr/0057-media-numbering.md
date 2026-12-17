# ADR 0057　媒体分类编号

已采纳。更新 [ADR 0055](0055-provider-embeds.md) 中的共用图编号约定。

保留 figure 块和已有锚点。Rust 按媒体类型选择 figure、model、video 计数器并同步引用、搜索与预览类型。Desmos 沿用图号，Sketchfab 单独计数，本地视频与 YouTube 共用视频序号。默认按章重置，博客按篇计数。关闭编号时不消耗序号。Node 按作品语言生成标题与引用标签。

重新构建含旧视频的作品时，后续图号可能改变。原 fig- 锚点继续有效。验收见 [M44 浏览器测试](../../tests/m44/browser.spec.js)。
