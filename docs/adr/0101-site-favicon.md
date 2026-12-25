# ADR 0101: 原生 `site.favicon` 配置与自动 `<link rel="icon">` 生成

- **状态**：已接受（2026-12-25）
- **关联 ADR**：[ADR 0050](0050-v2-rust-engine-and-node-ssg.md)、[ADR 0099](0099-config-v2-cleanup-and-theme-ownership.md)

## 背景与决策

Texel v2 先前将 `<link rel="icon" type="image/svg+xml" href=".../assets/favicon.svg" />` 硬编码指向内置默认图标，用户无法在 `texel.config.ts` 中直接指定站点自定义 favicon，只能通过外部构建后处理替换产物。

为保持纯配置驱动、跨路由路径一致与安全边界可控，新增前端/SSG 层配置项 `site.favicon?: string`（不传给 Rust `texel-engine`）：

1. **配置契约（`SiteConfig.favicon`）**：
   - 接受项目根内安全相对 POSIX 路径，扩展名限定为 `.svg`、`.png` 或 `.ico`（不区分大小写）。
   - 拒绝绝对路径、反斜杠、冒号/协议、`.`/`..` 路径段、Windows 保留设备名与其他扩展名，校验失败报 `E0002`。
2. **构建期安全校验与内容哈希输出**：
   - 逐段校验项目根内路径，拒绝符号链接、缺失文件与非普通文件；错误信息不泄露私有绝对路径。
   - 校验文件实际格式：`.png` 校验 PNG 魔数，`.ico` 校验 ICO 文件头，`.svg` 校验合法 UTF-8 与 `<svg>` 结构并拒绝 `DOCTYPE`/`ENTITY`、`<script>`/`<foreignObject>`/`<iframe>`/`<object>`/`<embed>`/`<applet>`、`on*=` 事件属性、`javascript:`/`vbscript:`、`@import`、外部 `href`/`xlink:href` 与外部 CSS `url(...)`。
   - 写入内容哈希文件名 `assets/<sha256>.<ext>`，并在配置了自定义 `site.favicon` 时跳过复制未使用的默认 `assets/favicon.svg`。
3. **HTML 输出与向后兼容**：
   - `PageShell` 根据扩展名自动生成对应 MIME（`.svg` -> `image/svg+xml`，`.png` -> `image/png`，`.ico` -> `image/x-icon`）及跨目录相对路径的 `<link rel="icon" ... />`。
   - 未配置 `site.favicon` 时保持原有内置 `assets/favicon.svg` 行为，字节级兼容既有站点。
