# Texel Theme API v2

[ADR 0080](../adr/0080-theme-api-v2.md) · [完整配置](../manual/12-configuration.md) · [可打包的示例](../../examples/theme-paper/README.md) · [公共类型](../../packages/texel/src/theme-api.ts)

## 选择与配置（[ADR 0099](../adr/0099-config-v2-cleanup-and-theme-ownership.md)）

站点的 `theme` 可省略，默认固定为 `'github'`。字符串只查询内置表。允许传入内置短 ID、通过显式导入获得的主题或配置实例（含 `@texel/theme-*` 官方 v2 主题包）以及 `defineThemeSet` 的返回值。不自动执行目录，已彻底移除旧版 v1 主题对象兼容层（传入 `{ preset: ... }` 或 `{ apiVersion: 1, ... }` 等普通对象一律报 `E0002`）。主题在 Node 构建期运行，安装并导入前应审查来源。主题 API 版本独立于 IR 与产品版本。

- `texel/themes/github` 默认导出可直接选择的 GitHub 主题，并导出 `GitHubOptions`、`ResolvedGitHubOptions` 类型；`texel/themes/folio` 默认导出学术旗舰主题 Folio，并导出 `FolioOptions`、`ResolvedFolioOptions` 类型（[ADR 0100](../adr/0100-folio-academic-monograph-theme.md)）。其他内置入口导出对应的短 ID。独立的 `@texel/theme-*` 包导出绑定了 `Symbol.for('texel.theme.v2')` 的 `{ id, stylesheet, css }` 对象。
- `texel/theme` 提供 `defineTheme`、`defineThemeSet` 与全部公共类型；主入口 `texel` 不再导出 `defineTheme`。
- `configure(input)` 为每个实例绑定输入快照，不改动参数。类型由 schema 输入推导。只有接受空对象的主题可直接选择。JS 省略时按空对象校验。选择使用跨模块稳定标记，拒绝普通 `{id, options}`。
- 明暗方案（`colorScheme`）、代码高亮配色与行号（`code.theme`、`code.lineNumbers`）以及表格视觉风格均归各主题自身管理，不再属于公共配置。公共站点级阅读开关（`exampleBook`、`previewSource`、`previewIds`、`showRelations`）平铺在 `texel.config.ts` 顶层。
- `GitHubOptions` 支持顶层 `colorScheme`（`'system' | 'light' | 'dark'`，默认 `'system'`）、`lineNumbers`（`boolean`，默认 `false`）、`pagination`（`boolean | { enabled?: boolean; pageSize?: number }`，默认 `{ enabled: true, pageSize: 30 }`，详见 [ADR 0102](../adr/0102-github-list-pagination.md)）以及 `posts` / `books` 阅读指标显示开关（`{ showReadingTime?: boolean; showWordCount?: boolean }`，均默认 `{ showReadingTime: true, showWordCount: true }`，详见 [ADR 0104](../adr/0104-book-reading-metrics-and-github-toggles.md)）；代码高亮配色固定为 `github-light` / `github-dark`，表格统一采用 Primer 网格边框与隔行底色。分类颜色、卡片、资料和活动选项按[完整配置](../manual/12-configuration.md)逐层补缺并严格校验。非法值、未知字段、缺少能力和重复标识报 `E0002`。配置、选项、插件函数、资源 URL 不进入 Rust 请求。
- 按 [ADR 0092](../adr/0092-github-profile-details.md)，`GitHubOptions.profile` 除布尔开关外还接受可选的 `username`（1–39 个 ASCII 字母、数字或连字符，首尾不能是连字符）、非空文本 `pronouns` 和 `company`、Intl 支持的 `timeZone`、`website` 及至多四项的 `socialAccounts` URL 数组。链接仅允许不含凭据的 HTTP(S) 绝对地址。缺失值不填充模拟资料。
- 按 [ADR 0093](../adr/0093-github-profile-status.md)，`profile.status` 的可选字段为 `preset`（vacation、sick、home、focusing）、`emoji`（单个 RGI 表情或本地 GitHub 短码）、`message`（最多 80 个字素簇）、布尔值 `busy`、`expiresAt`（UTC，格式 `YYYY-MM-DDTHH:mm:ssZ`）及 `visibleTo`（默认 `'everyone'` 或含非空字符串的 `{organization:string}`）。显式文字及表情覆盖预设。限定组织时不输出状态内容。

## 主题作者接口

```ts
import { defineTheme } from 'texel/theme';

export default defineTheme({
  apiVersion: 2, kind: 'skin', id: 'studio-ink', displayName: 'Ink',
  stylesheet: new URL('./theme.css', import.meta.url),
  schema: {
    '~standard': {
      version: 1, vendor: 'studio-ink',
      types: undefined as { input: { accent?: string }, output: { accent: string } } | undefined,
      validate(input) {
        const { accent = '#155cc5' } = input as { accent?: unknown };
        if (Object.keys(input as object).some(k => k !== 'accent') ||
            typeof accent !== 'string' || !/^#[0-9a-f]{6}$/i.test(accent)) {
          return { issues: [{ message: 'Expected a hex color', path: ['accent'] }] };
        }
        return { value: { accent } };
      },
    },
  },
  render({ options }) {
    return {
      colorScheme: 'system',
      code: { lineNumbers: false },
      tokens: { accent: options.accent },
      darkTokens: { accent: '#83bcff' },
    };
  },
});
```

1. 必填字段如上。ID 匹配 `^[a-z0-9]+(?:-[a-z0-9]+)*$`，保留内置 ID。建议加作者前缀。可选字段为 `assets`、`messages` 和 `fallbackLocale`。
2. 实现同步 [Standard Schema v1](https://standardschema.dev/schema)。每个选中实例在加载配置时校验一次。输入和输出均为普通对象，递归只含有限数字、字符串、布尔、null、数组、普通对象。拒绝循环、函数、类实例与异步校验。主题负责严格校验固定字段、动态键、默认值、数组与 null 语义。核心只传递校验后的冻结输出，不做深合并。校验失败应返回 issues 和字段路径，诊断不回显私有值。
3. 每个 HTML 路由按页面语言独立调用同步 `render({options,content,locale,t,asset})`。公开只读视图惰性生成，`content.posts` 只含公开文章，日期降序、ID 升序，无日期在后。字段为 id、href、title、lang、date、summary、categories、tags、readingMinutes。公开书籍 `content.books` 按站点顺序提供 id、title、href。`content.categoryHref(['数学','几何'])` 查询完整路径，缺失返回 null。所有链接相对于当前页。
4. `messages` 结构为语言到键值字典的映射。`t(key)` 按精确语言、基础语言、fallbackLocale 查找本主题文案，缺失报错。公共 UI 由站点维护，GitHub 自带英文界面。
5. skin 返回 `StylePlan`（支持 `tokens`、`darkTokens`、`colorScheme`、`code: { theme?: { light?, dark? }, lineNumbers? }`）。普通 token 键补 `--tx-`，以 `--` 起始的键原样使用。深色值覆盖普通值。layout 还可返回[主题规范规定的插槽与块组件](THEME_SPEC.md)，包括 `layout`、`home`、`post`、`chapter`、`graph`、`footer`。未覆盖时保留默认输出。覆盖方应保留 `children` 中的锚点、交互和可访问性。未开放客户端脚本、路由或 IR 修改接口。
6. 标准页面提供 `data-tx-part`，取值为 `header`、`navigation`、`main`、`prose`、`card`、`toc`、`footer`，按页面内容出现，允许重复。优先对这些标记编写样式。

## 集合与样式

`defineThemeSet({initial, alternatives})` 需要至少一个备选项，初始项自动加入，ID 不能重复。支持纯内置集合或纯 skin 集合。layout 只允许固定使用。固定站点仅输出选中的主题样式。集合根节点为 `data-texel-theme="switcher"`，当前主题为 `data-preset`，读者选择仅在白名单内恢复。切换不重建正文。兼容集合按需预渲染共享卡片，GitHub 的数量及元信息开关仅作用于当前主题。

```css
:root[data-preset="studio-ink"] [data-tx-part="prose"] {
  max-inline-size: var(--tx-measure);
}
```

- skin 的每个选择器须以上例的根限定符开头，使用自己的 ID 及双引号，使用展开的选择器。固定 layout 可使用 `data-texel-theme`。支持 media、supports、container、font-face 规则。字体族以主题 ID 和短横线开头。
- `stylesheet` 指向 .css，`assets` 将资源名映射到文件 URL。仅支持项目根内普通文件，包括项目内已安装的实际包目录。拒绝越界、符号链接和远程导入。支持 PNG、JPEG、WebP、GIF、WOFF、WOFF2。CSS 使用静态相对 `url("./photo.jpg")` 并在 assets 声明同一文件。构建时校验后按 SHA-256 指纹重写，组件通过 `asset('photo')` 取相对路径。暂不支持 CSS 转义、image-set、动画规则或 SVG 主题资源。
- `texel dev` 监听配置文件和项目 `theme/`、`themes/` 内的主题文件。引擎输入相同时复用 IR，失败保留上次有效输出。升级 npm 包后重启服务。
- npm 包以 ESM 默认导出，携带类型、样式、许可、资源和使用示例。peerDependencies 声明支持的 texel，直接依赖 React 时声明 React 19 peer。使用的校验库须为发布后可解析的依赖。禁止依赖 Texel 内部 dist 路径。
