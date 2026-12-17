# ADR 0055　按提供方声明第三方交互媒体

状态：提议。关联 [M44-F](../milestones/m44/PLAN.md) 与 [现行本地视频语法](../spec/LANGUAGE_SPEC.md)。现行版本尚未开放第三方框架。

## 输入与边界

旧博客的 sketchfab 标签接收模型 ID，desmos 标签直接使用所给 URL。沿用 Texel 的独立 embed 容器、图编号、caption、width 与引用规则。首版仅支持以下输入，title 必填且非空。Hexo 标签仅供迁移对照，不执行模板或任意 HTML。

| type | src | 目标 |
| --- | --- | --- |
| sketchfab | 32 位十六进制模型 ID | sketchfab.com 的 /models/{id}/embed |
| desmos | https://www.desmos.com 下的 /calculator/{id} 或 /3d/{id}，可带 ?embed | 保留二维或三维类型，按平台验证结果生成嵌入地址 |
| youtube | 11 位 ASCII 字母、数字、下划线或连字符组成的视频 ID | www.youtube.com 的 /embed/{id} |

Rust 用强类型区分本地视频、模型、二维图、三维图和视频 ID。Desmos ID 仅收 ASCII 字母数字。严格解析完整输入，拒绝凭据、端口、片段、路径穿越和非约定参数。仅输出数据及原始字节位置。Node 由枚举与 ID 构造固定 HTTPS 地址。实施前用真实资源核实平台路径、参数与权限，尤其是 Desmos 3D，不支持时明确记录并提供原链接。

## 读者体验与安全

默认显示本地占位、标题、平台名、第三方请求提示、加载按钮及常驻原链接。读者主动激活后只创建对应 iframe，不自动播放，不预取缩略图，不引入第三方 SDK。禁用 JS 时仅显示可用链接，打印显示标题及来源。加载失败不依赖跨域内容检测。

当前 pages.tsx 使用统一 CSP。拟由 Node 按页面实际提供方生成 frame-src 精确来源列表，无外部嵌入时保留原策略。禁止通配符，不放宽父页面脚本、连接、图片或对象策略。逐平台验证最小 iframe 权限、全屏和引用来源要求。Notebook 原始 HTML 与输出净化规则保持不变。

实施参考 [YouTube 嵌入参数](https://developers.google.com/youtube/player_parameters) 和 [MDN frame-src](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/frame-src)。
