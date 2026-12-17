# M43 规划：多标签页内容块（Multi-Tab / `tabs`）

- **状态**：Completed（已完成，详见 [M43 报告](REPORT.md)）
- **关联 ADR**：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md) · [ADR 0053](../../adr/0053-v2-multi-tab-blocks.md)
- **关联规范**：[LANGUAGE_SPEC](../../spec/LANGUAGE_SPEC.md) · [IR_SPEC](../../spec/IR_SPEC.md)

---

## 1. 目标与架构边界

在 Markdown 与 Jupyter Notebook Markdown 单元格中原生支持**多标签页切换容器**（例如多语言代码示例 Python / Rust / TypeScript、多平台命令 Windows / macOS / Linux、多种解法对比），并严格遵守 Texel v2 边界：

- **Rust 引擎（`texel-parser` + `texel-compiler`）**：只负责语法解析、嵌套与属性校验、内部块（代码、数学公式、表格、图片、交叉引用、Callout 等）的语义降维与编号，以及输出纯数据 `BlockIrV3::Tabs`；**零 HTML/CSS/JS**。
- **Node SSG + React 客户端岛（`packages/texel`）**：负责无障碍渲染（WAI-ARIA `tablist` / `tab` / `tabpanel`）、键盘切换、同页/跨页分组同步（`sync`）、三语无障碍文案，以及无 JS / 打印模式下的优雅降级。

---

## 2. 语法与 IR 设计（草案）

### 2.1 Markdown 容器语法
沿用 Texel 既有「外层冒号严格多于内层」的围栏约定：

```markdown
:::: tabs {#tabs-install sync="pkg-manager"}
::: tab {title="pnpm"}
```bash
pnpm add -D texel
```
:::

::: tab {title="npm"}
```bash
npm install -D texel
```
:::
::::
```

- **外层容器 `tabs`**：
  - 可选属性：`#id`、`sync="<group-key>"`（同组名标签页自动联动切换，如全站统一记住用户偏好的 `pnpm` 或 `Python`）、`default="<index-or-title>"`（默认激活项，默认为第 1 项）。
  - 约束：直接子块必须全部为 `::: tab` 且至少包含 1 个 `tab`；非法子块或空 `tabs` 报 `E0103`。
- **内层标签 `tab`**：
  - 必填属性：`title="..."`（非空显示名；缺失报 `E0103`）；可选 `key="..."`（用于跨组 `sync` 精确匹配，省略时回退为 `title`）。
  - 内部支持任意合法块级内容：代码块、行内/行间公式、三线表/普通表、图片、定理环境与交叉引用。
  - 不可脱离 `tabs` 独立使用（独立出现报 `E0103`）。

### 2.2 纯数据 IR v3 扩展
- `BlockIrV3::Tabs { meta: BlockMetaV3, sync: Option<String>, default_index: usize, items: Vec<TabItemV3> }`
- `TabItemV3 { key: String, title: InlineIrV3[], blocks: Vec<BlockIrV3> }`
- 所有嵌套在非默认 tab 内的数学公式、Shiki 代码块、图片资产、符号与交叉引用均正常参与构建期预编译与符号检查。

### 2.3 前端交互与无障碍设计
- **SSG 首屏零闪烁**：默认激活项首屏可见，其余项带 `hidden`；静态 HTML 内嵌所有 tab 面板内容，无 JS 时提供纯 CSS 兜底或打印全展开。
- **客户端交互岛**：
  - 完整 WAI-ARIA `role="tablist"` / `role="tab"` / `role="tabpanel"`、`aria-selected`、`aria-controls`；
  - 支持 `ArrowLeft` / `ArrowRight` / `Home` / `End` 键盘导航；
  - 带 `sync` 属性的标签组切换时同步更新同页所有同组 `tabs` 并持久化至 `localStorage["texel-tabs:<group>"]`；
  - 锚点跳转目标位于非激活 tab 内时（例如点击 `@eq-alt`），自动切换到该 tab 再滚动高亮目标元素。
  - 打印视图（`@media print`）下自动展开所有 tab 并显示各自标题，不丢失任何内容。

---

## 3. 验收门禁（Exit Gate）
1. Rust 解析与编译器测试：覆盖正常嵌套（含公式/代码/表格/引用）、缺少 `title` / 孤立 `tab` / 空 `tabs` 报 `E0103`、以及 IR 字节级确定性。
2. Playwright 真实浏览器 E2E 测试：点击切换、键盘左右键切换、`sync` 多组联动 + 刷新保持、跨 tab 锚点跳转自动切 tab 并高亮、离线 KaTeX/Shiki 在非默认 tab 中完整渲染。
