# M44 计划：博客元数据、个人资料与内容导航

状态：博客与个人资料已实现，详见[本地验收报告](REPORT.md)。外部平台在线验收待完成。参见 [ADR 0054](../../adr/0054-blog-metadata-and-profile.md)、[配置规范](../../spec/CONFIG_SPEC.md)、[语言规范](../../spec/LANGUAGE_SPEC.md) 与 [IR 契约](../../spec/IR_SPEC.md)。

## 1. 作者如何组织一篇文章

以下示例位于 blogs/color-space/index.md。仅扩展博客，书籍、章节与 Notebook 保持原规则。

~~~markdown
---
title: 颜色与色彩空间
date: 2025-06-12
updated: 2025-08-20
author: 示例作者
lang: zh-CN
categories: [计算机图形学, 渲染]
tags: [Graphics, PBR]
series: GAMES 101
seriesOrder: 12
description: 介绍人眼如何感知颜色以及常用色彩空间。
cover: assets/cover.webp
pinned: false
draft: false
toc: true
comments: true
---
# 颜色与色彩空间
~~~

| 字段 | 规则 | 可见效果 |
| --- | --- | --- |
| categories | 字符串表示一级分类，非空字符串数组表示从根到叶的一条路径。拒绝空白项和嵌套数组 | 分类树、文章面包屑，父级包含后代文章并按作品 ID 去重 |
| series / seriesOrder | 非空系列名。序号可省略，提供时须为正整数且必须有系列名。同系列重复序号报错并指向两处 | 有序号在前，升序且允许间隔。未编号按发布日期升序，无日期最后，再按 ID 的 UTF-8 字节序。系列页及上一篇、下一篇共用此顺序 |
| description | 非空字符串，映射到现有 summary。两者去首尾空白后不一致时报错 | 列表摘要和页面描述共用一份文本 |
| cover | 文章 assets/ 下的相对图片路径，缺省不展示 | 列表封面与文章头图，复用安全资源管线 |
| pinned | 布尔值，默认 false | 仅博客列表置顶，组内沿用日期倒序，同日按 ID 升序。归档及系列顺序不变 |
| toc | 布尔值，默认 true | false 隐藏文章目录，保留标题锚点和交叉引用 |
| comments | 可选布尔值，缺省继承站点策略，无提供方时关闭 | 预留给后续评论集成，true 单独出现也不加载脚本 |

原有 id、title、date、updated、author、lang、tags、draft、bibliography、summary 保持原约束。迁移时将时间戳明确转换为 YYYY-MM-DD，补齐同名 H1，去掉空占位字段。layout 先人工核对用途，不直接映射。

## 2. 站点与个人信息

~~~ts
import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: '图形学笔记',
    subtitle: '光与颜色',
    description: '图形学、数学与游戏开发笔记',
    url: 'https://example.org',
    profile: {
      name: '示例作者',
      avatar: 'assets/avatar.webp',
      avatarShape: 'circle',
      bio: 'Graphics Programmer',
      location: 'China',
      links: [{ label: '作品集', url: 'https://example.org/work' }],
      social: [
        { name: 'GitHub', icon: 'github', url: 'https://github.com/example' },
        { name: 'Email', icon: 'mail', url: 'mailto:hello@example.org' },
        { name: 'WeChat', icon: 'wechat', qrcode: 'assets/wechat.webp' },
      ],
      stats: true,
    },
  },
});
~~~

- site.description 用于站点描述，文章描述优先。site.url 为可选 HTTP(S) 站点源，禁止凭据、子路径、查询和片段，部署路径由现有 base 拼接一次。缺省不猜域名。
- profile 沿用 name、avatar、bio、links。location 为公开文本，avatarShape 可选 circle、rounded、square，缺省沿用主题。旧 links 在前，social 按声明顺序追加。
- social 每项需要非空 name，可选内置 icon，未知图标回退通用链接图标和文字。url 与 qrcode 二选一，链接限 HTTP(S) 或 mailto，二维码限站点 assets/。禁止原始 HTML、任意图标脚本和远程二维码。键盘可打开二维码，Esc 关闭并归还焦点。
- stats 默认关闭。开启后显示公开文章数、书籍数、分类路径节点数、唯一标签数，分类与标签仅统计博客。草稿不进入正式站点的统计、导航、封面复制或索引。字数与阅读时间另行规划。

## 3. NexT 功能取舍

| 阶段 | 功能与处理方式 |
| --- | --- |
| 复用并回归 | 现有首页资料卡、时间归档、标签聚合、摘要、发布时间与更新时间、文章目录、阅读进度条。核对 [页面实现](../../../packages/texel/src/ssg/pages.tsx)，保留现有链接 |
| M44 | 扩展资料卡、社交图标和二维码、站点计数、分类树、系列页和系列内前后篇、封面、置顶、目录开关、摘要与阅读全文入口 |
| 后续阅读与布局 | 资料侧栏、全博客前后篇、相关文章、单篇与全站字数和阅读时间。先定义中英日混排、代码、公式的统计口径 |
| 后续发布 | Creative Commons 声明、Open Graph 分享卡、RSS / Atom。先核对现有 head 输出，再补缺项 |
| 低优先级 | 评论提供方、打赏、访问统计。逐项评审隐私、外部请求和 CSP，默认不接入 |

## 4. 实施与验收清单

每项先提交可复现失败的 fixture 并保留诊断，再实现并核对 golden。分项结果见验收报告。

- [x] A. 元数据。先确认 ADR，更新 CONFIG_SPEC、LANGUAGE_SPEC、IR_SPEC、COMPILER_SPEC 与缓存策略。用匿名合成样例覆盖标量及数组分类、摘要冲突、多字节 span、孤立或重复序号、旧文章兼容与不同 jobs 输出一致性。
- [x] B. 博客浏览。生成分类和系列索引，实施前固定路由、转义与冲突规则。用同名子分类、中文、日文、特殊字符、无日期、首尾篇和中间草稿验证无错链、无泄漏。验证置顶仅影响列表，关闭目录后锚点仍工作。
- [x] C. 个人资料。验证旧 links、无资料、混合社交项、计数和部署子路径。覆盖危险协议、越界、符号链接、缺失图片及不安全 SVG。失败保留旧站点。
- [x] D. 真实浏览器验收。覆盖中英日、窄屏、明暗模式、键盘焦点及严格 CSP。检查无评论请求、无草稿资源。两次干净构建比较产物字节。
- [x] E. 更新手册、示例站、迁移说明与验收报告。在 Windows 本地运行 cargo fmt --all --check、cargo clippy --workspace --all-targets --locked -- -D warnings、cargo test --workspace --locked、pnpm typecheck、pnpm build、pnpm test 和仓库浏览器测试。旧博客仅作只读对照，CI 不依赖个人目录。

- [ ] 在 Linux CI 复验。

## 5. 交互媒体扩展（M44-F）

- [x] 按 [ADR 0055](../../adr/0055-provider-embeds.md) 扩展现有 embed 容器。覆盖博客与 Markdown 书章。先做失败样例，再同步语言、AST、IR、编译器规范和三语手册。
- [x] 以用户提供的 The Graphics Rendering Pipeline 为迁移样例。保留媒体顺序，将占位文字改为实验说明，验证一个 Sketchfab 模型、四个 Desmos 二维图、一个三维图，再追加一个允许嵌入的 YouTube 视频。旧标签逐项转换如下，省略重复的二维示例。

~~~markdown
::: embed {#fig-model type="sketchfab" src="25c098543a2d4f579bee56ba7d82b70d" title="三维模型"}
:::

::: embed {type="desmos" src="https://www.desmos.com/calculator/4ssj1lzhvp?embed" title="二维函数图"}
:::

::: embed {type="desmos" src="https://www.desmos.com/3d/23cep9amn9" title="三维函数图"}
:::

::: embed {type="youtube" src="M7lc1UVf-VE" title="YouTube 示例视频"}
:::
~~~

- [ ] 另外三个二维图 ID 为 yj9pdz1cws、h4ung9cru1、tpsuk871fg。验证七个实例独立加载，点击一个不触发其余六个，图号、引用与本地视频共存。迁移时补同名 H1、日期取 2026-05-04、删除空 tags 和 categories。远程头像需另备本地资源，保持现有本地图片约束。
- [ ] 解析失败用例覆盖伪造主机、用户信息、非 HTTPS、额外参数、非法 ID 和属性注入。对照无嵌入页面、仅一种提供方页面与混合页面的 CSP。检查无第三方构建请求、点击前零外联、无 JS 可访问原链接、打印回退、窄屏、键盘与三语提示。
- [ ] 在可联网的真实浏览器中分别验证模型可旋转、二维和三维图可交互、视频可播放。另测离线、拒绝嵌入与资源失效时原链接仍可访问。记录平台限制，不能仅以 iframe 创建成功判定通过。

## 6. 公式渲染简化

- [x] [ADR 0056](../../adr/0056-local-dynamic-math.md) 统一浏览器端本地排版，移除模式开关和静态预编译分支。使用真实剪贴板回读两种引擎的原始 TeX。
