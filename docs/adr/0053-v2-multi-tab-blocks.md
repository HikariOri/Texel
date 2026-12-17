# ADR 0053: 多标签页内容块（`tabs` / `tab`）语法、纯数据 IR 与前端交互规范

- **状态**：Accepted
- **日期**：2026-12-17
- **关联**：[ADR 0050](0050-v2-rust-engine-and-node-ssg.md) · [M43 PLAN](../milestones/m43/PLAN.md) · [LANGUAGE_SPEC](../spec/LANGUAGE_SPEC.md) · [IR_SPEC](../spec/IR_SPEC.md)

## 背景

技术与数学笔记中常需要在同一位置提供多语言代码示例（如 Python / Rust / C++）、多平台命令（Windows / macOS / Linux）或多种推导解法对比。若全部纵向平铺会显著拉长正文篇幅，亟需一种结构化、无障碍且遵守 Texel v2 前后端边界的多标签页容器。

## 决策

1. **Markdown 容器语法**：
   - 外层容器 `:::: tabs`（冒号数量严格多于内层 `::: tab`），支持可选属性 `#id`、`sync="<group>"`（同组联动）与 `default=<1-based-int | key-or-title>`（默认激活第 1 项），以及标准关系属性。
   - 内层子块 `::: tab {title="..." [key="..."]}`：`title` 为必填非空字符串（支持行内 Markdown 与行内公式），`key` 可选（默认取 `title` 纯文本，用于跨组 `sync` 匹配）。
   - 校验规则：空 `tabs`、含非 `tab` 直接子块、孤立出现的 `tab`、缺少/空 `title`、空 `sync`/`key`、或越界/未匹配的 `default` 均在编译期报 `E0103`。
2. **Rust 纯数据 IR v3 边界**：
   - `crates/core` 与 `crates/compiler` 仅产出 `BlockIrV3::Tabs { meta, sync, default_index, items: Vec<TabItemV3> }`，不含任何 HTML/CSS/JS。
   - 嵌套在任意 tab（含非默认激活 tab）内的定理环境、公式、代码块、表格、图组、交叉引用与 BibTeX 文献全部正常参与符号收集、编号、引用解析、反链、CSL 与图谱构建。
3. **Node SSG 与前端交互岛**：
   - 构建期 `prepareMath` 与 `prepareCodeHighlights` 遍历全部 tab 面板预编译公式与 Shiki 双主题高亮。
   - React SSG 输出标准 WAI-ARIA `role="tablist"` / `role="tab"` / `role="tabpanel"`（首屏仅显示默认面板，其余带 `hidden`）。
   - 客户端 `initTabs()` 支持点击与 `ArrowLeft`/`ArrowRight`/`Home`/`End` 键盘导航、`sync` 同组联动与 `localStorage["texel-tabs:<group>"]` 持久化、锚点跳转命中隐藏 tab 时自动切页并高亮，以及 `@media print` 下展开全部面板并显示各自标题。

## 影响

- **向后兼容**：新增 `BlockIrV3::Tabs` 变体不破坏现有文档，未使用的项目产物零变化。
- **确定性与离线可用**：不引入外部脚本或 CDN，严格符合 CSP 与字节级确定性。
