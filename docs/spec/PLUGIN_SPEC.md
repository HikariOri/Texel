# 扩展与声明式自定义规范（Texel v2）

> 权威依据：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [配置规范](CONFIG_SPEC.md)

## 1. 声明式自定义环境（语义与样式分离）

在 Texel v2 中，自定义环境的**语义定义**（是否编号、归属计数器、类型化自定义属性）与**展示配置**（多语言标题、前端配色/图标/组件样式）在 `texel.config.ts` 中清晰分离：

```ts
import { defineConfig } from 'texel';

export default defineConfig({
  // 1. 语义声明（传给 Rust 编译引擎做解析、校验、编号与入图）
  environments: {
    identity: {
      numbered: true,
      counter: 'theorem',
      attributes: {
        domain: { type: 'string', required: false },
      },
    },
  },
  // 2. 前端 i18n 标签（由前端渲染，不进 Rust）
  i18n: {
    defaultLocale: 'zh-CN',
    locales: {
      'zh-CN': { env: { identity: '恒等式' } },
      en: { env: { identity: 'Identity' } },
    },
  },
  // 3. 前端视觉样式（由前端主题/CSS 变量控制，不进 Rust）
  theme: {
    tokens: {
      // 可自定义环境强调色或覆盖主题样式
    },
  },
});
```

### 校验约束
- 自定义环境名与属性名限 ASCII 标识符；属性类型支持 `string` / `boolean` / `number`（可选 `required`）；未知环境或非法属性报 `E0103`。
- 若指定了 `counter`，该计数器必须已注册；扩展声明不得注入任意 HTML/JS 到 Rust 引擎。
- 编译器将通过校验的自定义属性原样写入 `BlockIr::Environment.meta.attrs`，供前端 React 组件渲染。

## 2. 主题与前端组件扩展（Node / React 层）

因为所有页面渲染都在 Node.js + React 19 SSG 层完成，未来扩展（M41+）可直接利用标准 TypeScript / React 生态：
- **Token 覆盖**：在 `texel.config.ts` 的 `theme.tokens` 覆写三层 CSS 变量；
- **组件覆写**：支持通过配置提供自定义 React 块渲染组件（如自定义 `<TableBlock>`、`<CalloutBlock>`、`<KnowledgeGraph>`）；
- **独立主题包**：遵循同一 `SiteIr` v3 契约发布 `@texel/theme-*` npm 包。

## 3. 安全边界

- 所有扩展配置与属性均经严格 schema 与路径/URL 协议校验，不得绕过 Rust 符号收集、引用校验或安全净化；
- 未来若引入外部编译器插件（WASM 或受限子进程），默认零文件/网络权限，版本不兼容即拒绝加载。
