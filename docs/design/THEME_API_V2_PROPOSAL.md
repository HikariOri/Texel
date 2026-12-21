# Texel Theme API v2 评审稿

**已评审，按 [ADR 0080](../adr/0080-theme-api-v2.md) 采纳。** 本文保留讨论时的示意接口。已实现的能力、限制与示例以[正式规范](../spec/THEME_API_V2.md)及[配置手册](../manual/12-configuration.md)为准。

**建议采用的接口**：内置主题用短名称，定制主题用 `主题.configure(选项)`，第三方作者用 `defineTheme(定义)`。站点作者只需阅读第 1、2 节，主题作者从第 3 节开始。第 7 节列出待确认的决策。

## 1. 希望用户看到什么

普通项目只选择内置主题。省略时使用 GitHub。

```ts
// texel.config.ts
import { defineConfig } from 'texel';

export default defineConfig({
  site: { title: '数学笔记' },
  theme: 'github',
});
```

需要定制时，根配置只选择已配置的主题。主题可以来自内置包、第三方包或本地源码。下面三个例子分别展示这三种来源。

### 定制内置主题

```ts
// themes/github.config.ts
import github from 'texel/themes/github';

export default github.configure({
  categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' },
  cards: { count: 6, showReadingTime: true },
  activity: { showCalendar: true },
});
```

```ts
// texel.config.ts
import { defineConfig } from 'texel';
import github from './themes/github.config';

export default defineConfig({
  site: { title: '数学笔记' },
  theme: github,
});
```

`github.configure` 只补全 GitHub 声明的字段。主题自身提供默认值，项目只写差异。内置子路径跟随主包发布，无需再次安装同名主题包。

### 安装和使用第三方主题

假设作者发布了 `@studio/texel-theme-paper`。站点作者主动安装并锁定版本，如 `pnpm add -E @studio/texel-theme-paper@1.2.0`。示例包名和版本仅作说明。

```ts
// themes/paper.config.ts
import paper from '@studio/texel-theme-paper';

export default paper.configure({
  measure: 68,
  dropCap: true,
});
```

根配置导入这个文件并选择 `theme: paper`。直接使用默认值时，也可以在根配置里直接导入包的默认导出并写 `theme: paper`。如果主题有必填项，必须先调用 `configure`。将上例的导入路径改为 `'./paper/index'` 即可开发本地主题，协议相同。

以下输入在类型检查和真实构建中均应失败：

```ts
paper.configure({ activity: { showCalendar: true } }); // Paper 没有 activity
github.configure({ cards: { count: '6' } });            // 数量要求整数
```

### 是否需要自动发现

建议首版使用显式导入。字符串永远只查内置 ID 表，`'github'` 与 `github` 的区别是前者使用内置默认值，后者使用导入的对象。文件放在 `themes/` 不会自动执行，不扫描 node_modules，也不会根据字符串拼接包名或路径。

如果希望定制后仍然只改一个名字，可使用普通 TypeScript 目录入口。键名由编辑器补全，接入新主题无需修改 Texel。

```ts
// themes/index.ts
export { default as github } from './github.config';
export { default as paper } from './paper.config';

// texel.config.ts
import { defineConfig } from 'texel';
import * as themes from './themes/index';
export default defineConfig({ theme: themes.paper });
```

这种入口会执行所有被静态导入的模块。只希望加载选中主题时，直接导入单个文件。自动发现会改变现有项目的可执行代码边界，若以后引入，应单独设计显式启用与迁移规则。

## 2. 谁负责哪些配置

| 所有者 | 提议字段 | 取舍 |
| --- | --- | --- |
| 站点 | `theme` | 选一个主题或一组可切换主题 |
| 站点阅读器 | `reader.exampleBook`、`previewSource`、`previewIds`、`showRelations` | 语法目录、引用和阅读行为跨主题保持一致 |
| 共享渲染器 | `reader.code`、`reader.table`、`reader.colorScheme` | 高亮、行号、表格结构与首屏明暗模式统一生成 |
| 主题包 | `schema`、`render`、样式、资源、文案 | 声明自己的公开选项，决定排版、数据如何呈现、可定制的组件 |
| GitHub | `categoryColors`、`cards`、`activity`、`profile` | 解释分类色、展示上限和活动日历，固定字体，不提供字体选项 |
| Paper 等第三方主题 | 例如 `measure`、`dropCap`、`fontFamily` | 由作者决定支持范围，不进入全局字段集合 |

**边界判据**：更换主题后仍须保留的内容关系与行为属于站点。只有特定布局才理解的字段归该主题。共享渲染器保证正文和核心交互，主题可以包装其输出。CSS 变量是主题内部的实现细节，只有作者主动声明为选项才能成为稳定的用户接口。

以实验站为例，迁移后的全部主题私有选项在 `themes/github.config.ts` 中。下例只展示根配置中与阅读和选择相关的部分。

```ts
import { defineConfig } from 'texel';
import demo from './themes/demo';

export default defineConfig({
  theme: demo,
  reader: {
    exampleBook: 'syntax',
    showRelations: true,
    code: { lineNumbers: true },
  },
});
```

默认的 `previewSource: 'auto'`、`previewIds: false` 和三线表无需重复声明。`reader` 不接收任何主题 ID、分类配色或私有选项。

## 3. 第三方作者契约

### 类型与校验

建议从 `texel/theme` 导出构建期 API。沿用已有 React 19 静态渲染、页面插槽和按块类型收窄的组件接口。以下为规范性签名摘要，省略内部标记实现。

```ts
import type { StandardSchemaV1 } from '@standard-schema/spec';
import type { ThemeExtension } from 'texel';

type Schema = StandardSchemaV1<object, object>;
type Input<S extends Schema> = StandardSchemaV1.InferInput<S>;
type Output<S extends Schema> = StandardSchemaV1.InferOutput<S>;
type Messages = Readonly<Record<string, Readonly<Record<string, string>>>>;

interface PostSummary {
  readonly id: string;
  readonly href: string;
  readonly title: string;
  readonly lang: string;
  readonly date: string | null;
  readonly summary: string | null;
  readonly categories: readonly string[];
  readonly tags: readonly string[];
  readonly readingMinutes: number;
}

interface ThemeContent {
  readonly posts: readonly PostSummary[];
  readonly books: readonly {
    readonly id: string;
    readonly title: string;
    readonly href: string;
  }[];
  categoryHref(path: readonly string[]): string | null;
}

interface ThemeContext<O> {
  readonly options: Readonly<O>;
  readonly content: ThemeContent;
  readonly locale: string;
  readonly t: (key: string) => string;
  readonly asset: (name: string) => string;
}

interface StylePlan {
  tokens?: Record<string, string>;
  darkTokens?: Record<string, string>;
}

type LayoutPlan = StylePlan & Pick<ThemeExtension, 'slots' | 'components'>;

interface Manifest<Id extends string, S extends Schema> {
  readonly apiVersion: 2;
  readonly id: Id;
  readonly displayName: string;
  readonly schema: S;
  readonly stylesheet: URL;
  readonly assets?: Readonly<Record<string, URL>>;
  readonly messages?: Messages;
  readonly fallbackLocale?: string;
}

type Definition<Id extends string, S extends Schema> = Manifest<Id, S> & (
  | { kind: 'skin'; render(ctx: ThemeContext<Output<S>>): StylePlan }
  | { kind: 'layout'; render(ctx: ThemeContext<Output<S>>): LayoutPlan }
);

declare const binding: unique symbol;
interface Selection<Id extends string> {
  readonly id: Id;
  readonly [binding]: true;
}

type Theme<Id extends string, S extends Schema> = {
  readonly id: Id;
  configure(input: Input<S>): Selection<Id>;
} & ({} extends Input<S> ? Selection<Id> : unknown);

declare function defineTheme<const Id extends string, S extends Schema>(
  definition: Definition<Id, S>,
): Theme<Id, S>;

interface ThemeSet {
  readonly initial: Selection<string>;
  readonly alternatives: readonly Selection<string>[];
}

declare function defineThemeSet(set: ThemeSet): ThemeSet;
```

- `configure` 返回不可变选择对象，绑定定义和输入，支持多个站点独立实例。不能用普通 `{id, options}` 绕过定义。实际实现应以跨包稳定标记及运行时结构校验识别，不能依赖两个 npm 副本共享类实例。
- 主包的 `theme` 在 v2 路径接受 `ThemePreset | Selection<string> | ThemeSet`，保留 v1 对象适配器。第三方 ID 不加入 `ThemePreset`，也无需模块声明合并。包自带具体的 `.d.ts`，不得把导出类型抹成 `any` 或宽泛字符串字典。
- 采用 [Standard Schema v1](https://standardschema.dev/schema) 表达输入、输出与错误路径。用户填写输入类型，渲染函数读取完成校验和补缺后的输出类型。主题自行选用兼容库或手写适配器。Texel 不要求所有主题安装同一校验库。
- 首版仅支持同步、确定性校验。缺省输入为 `{}`。每个选中实例只解析一次，返回 Promise 时报告不兼容。输入、输出仅允许有限数值、布尔、字符串、null、数组和普通数据对象，不接收函数、循环引用或类实例。传给作者的配置与内容视图均为只读。
- 默认值只在 schema 中定义一次。主题负责嵌套默认值、数组行为与显式 null 的语义。核心不做通用深合并，不将默认值写回源文件。每一层固定字段对象都要拒绝未知键，动态字典由主题声明键值约束。Standard Schema 本身不保证拒绝未知键，主题契约测试必须覆盖这一点。

### 一个完整的第三方主题入口

示例选择 [Zod 的严格对象与默认值](https://zod.dev/api)。这里的 `paper` 为示例主题，原生使用 Texel 的正文、引用和目录，不需要继承 GitHub。仅在构建端运行。

```ts
// @studio/texel-theme-paper/src/index.ts
import { defineTheme } from 'texel/theme';
import { h } from 'texel';
import { z } from 'zod';

const schema = z.strictObject({
  measure: z.number().int().min(45).max(90).default(68),
  dropCap: z.boolean().default(false),
});

export default defineTheme({
  apiVersion: 2,
  id: 'studio-paper',
  displayName: 'Paper',
  kind: 'layout',
  schema,
  stylesheet: new URL('./theme.css', import.meta.url),
  render({ options }) {
    return {
      tokens: { measure: options.measure + 'ch' },
      slots: {
        post: ({ children }) => h('div', {
          className: options.dropCap ? 'paper-drop-cap' : 'paper-post',
        }, children),
      },
    };
  },
});
```

```css
/* theme.css */
:root[data-texel-theme="studio-paper"] .tx-prose {
  max-inline-size: var(--tx-measure);
}
:root[data-texel-theme="studio-paper"] .paper-drop-cap .tx-prose > p:first-of-type::first-letter {
  float: inline-start;
  font-size: 2.6em;
  line-height: 1;
  margin-inline-end: .12em;
}
```

约定 `render` 在每个页面的语言与相对资源路径确定后调用。返回方式继承 v1 的插槽和块组件上下文。组件通过闭包读取本主题的强类型 `options`，无需把对象塞进所有组件的公共参数。保留子树以复用默认锚点和交互。未提供的插槽使用基础页面壳，未提供的块回退到内置渲染。

首页通过 `content.posts.slice(0, options.cards.count)` 取得公开文章。文章按发布日期降序、ID 升序排列，无日期的放在最后，不包含草稿。书籍按站点顺序。所有 `href` 从当前页面起算，包含部署子目录所需的层级信息。`categoryHref` 用完整分类路径查询，找不到返回 null。主题不拼接路由、不读取私有源路径，也不依赖 `texel/dist/ssg/*`。数据投影按访问惰性生成，避免长书在每一页复制完整索引。

### GitHub 选项示意

```ts
const githubOptions = z.strictObject({
  categoryColors: z.record(z.string(), z.string().regex(/^#[0-9a-f]{6}$/i)).default({}),
  cards: z.strictObject({
    count: z.number().int().min(1).max(12).default(6),
    showReadingTime: z.boolean().default(true),
  }).prefault({}),
  activity: z.strictObject({
    showCalendar: z.boolean().default(true),
  }).prefault({}),
});
```

这里展示类型形状。正式 GitHub 包还需按 [ADR 0078](../adr/0078-category-colors.md) 规范化分类名、拒绝空键和规范化重名，维护 24 色表、取色算法和未分类文案。示例中的 1–12 是拟议范围。限制由 GitHub 包决定，核心不预先截断成六篇。输入 `{ cards: { count: 4 } }` 后，渲染器仍得到 `cards.showReadingTime === true`。

## 4. 第三方主题可以扩展到哪一层

| 能力 | `skin` 外观主题 | `layout` 布局主题 |
| --- | --- | --- |
| 私有 schema、CSS、变量、本地资源 | 支持 | 支持 |
| 公共内容与交互 | 复用标准结构 | 复用未覆盖的默认实现 |
| 页面插槽、块组件 | 禁止 | 支持 v1 公共插槽和块类型 |
| 同页切换 | 同一标准结构内支持 | 首版仅固定构建 |
| 任意客户端入口、改 IR、改路由 | 不开放 | 不开放 |

CSS 主题使用公开的样式变量和稳定的 `data-tx-part` 标记。第一批标记建议为 `header`、`navigation`、`main`、`prose`、`card`、`toc` 和 `footer`。现有 `.tx-*` 类仅作为迁移期兼容，示例中的 `.tx-prose` 在标记落地后改用 `[data-tx-part="prose"]`。覆盖布局的作者负责语义结构、键盘可达性、焦点和窄屏表现。核心提供 SSR 测试工具，检查重复 ID、链接目标和必要挂载点。

### 切换器

单独的主题集合表达切换策略，不能把整个主题对象写入 localStorage。

```ts
// themes/demo.ts
import { defineThemeSet } from 'texel/theme';
import github from './github.config';
import folio from 'texel/themes/folio';

export default defineThemeSet({
  initial: github,
  alternatives: [folio],
});
```

构建器对每项调用其 schema 分别校验。初始项自动加入列表，重复 ID 报错。浏览器只记录所选 ID，并按当前集合白名单恢复。固定模式只输出所选主题的资源。集合中 `data-texel-theme` 标识集合，`data-preset` 标识当前项。可切换样式必须以 `:root[data-preset="主题ID"]` 限定作用域，包括覆盖的变量。固定布局的 `data-texel-theme` 则使用自己的 ID。

**两种可即时切换的集合**：

1. 使用同一标准 DOM 的 `skin` 集合。切换时更新根属性、作用域样式和变量。无额外 SSG 结构。
2. 已有 18 个内置主题沿用现有共享结构的兼容路径。上面的 GitHub 与 Folio 属于这条路径。每个包可为自己的区域输出配置，文章列表等共享节点需要通过预渲染的显隐标记表达差异。比如 GitHub 只显示四篇、Folio 显示六篇时，公共列表至少生成六篇，切换到 Folio 后仍须看见六篇。主题特有区域不能重复输出同一正文或锚点。无法以共享结构表达的选项在集合构建时明确报错。

首版不允许将任意第三方布局与内置集合混用，不能靠自报兼容绕过检查。第三方布局可作为固定主题独立使用。后续若要支持完整布局间切换，应单独评审多套静态输出、URL、缓存和状态恢复成本。内置兼容路径是迁移措施，应逐步演进为可公开实现的稳定结构协议。

## 5. 发现、渲染与发布

1. **选择**。加载受信任的项目配置及其显式导入。短 ID 只查询内置注册表。扩展包可用任意 npm 名，主题 ID 是与包名分离的稳定小写标识，匹配 `^[a-z0-9]+(?:-[a-z0-9]+)*$`。内置 ID 保留。官方独立包与同版内置导出需验证一致性，禁止静默覆盖。第三方推荐带作者前缀，如 `studio-paper`。
2. **验证**。先校验 API 主版本、ID 和能力，再校验各主题输入。检查出错时在构建前停止，列出主题 ID、相对文件、字段路径和约束，不输出配置全文或私有绝对路径。示例：`E0002 themes/github.config.ts · github.cards.count · 需要 1–12 的整数`。来源不能可靠定位时只报告配置入口及字段，不猜行号。
3. **构建**。Rust 继续输出确定性 SiteIR。主题仅消费公开的只读渲染上下文。核心保留路由、编号、引用、脚注、公式、Notebook 净化和资源发布职责。主题专属选项不进入 Rust 请求、搜索数据或客户端全局配置。所有资源及主题 ID 稳定排序，用户给出的切换顺序除外。
4. **样式与资源**。核心提供基础样式，主题定义作用域样式和变量，深色变量仅在深色生效。按主题 ID 隔离变量、字体和动画名称。相对主题资源声明为静态文件 URL，只允许主题包或项目根内的普通文件。拒绝越界、符号链接、远程导入和未声明资源。资源走现有净化、内容哈希和相对链接管线。CSS 中的相对引用需要在构建时解析、校验并重写；未支持的写法报错。保持当前 CSP。主题包的构建代码拥有构建者权限，这些检查只约束 Texel 管理的输入输出。
5. **本地化**。主题词条仅在本主题作用域内解析，按精确语言、基础语言、主题后备语言依次查找，缺失时给出诊断。公共 UI 和正文语义标签遵循既有规则。GitHub 的英文界面属于其自有策略。首版 `skin` 不可切换公共界面语言。
6. **热更新**。监听配置入口及其项目内主题依赖，包括已有 `theme/` 和示例的 `themes/`。变更后刷新导入缓存、重新校验并比较 Rust 输入。输入相同则复用 IR，验证失败保留上一份有效输出。更换已安装 npm 包后重启开发服务。
7. **发布**。第三方包以 ESM 公共入口默认导出主题，随包发布类型、CSS、声明的资源、许可证与示例。用 `peerDependencies` 声明实际测试支持的 Texel 版本；使用 JSX 时声明兼容的 React 19 peer，避免私带 React。作者的校验库属于该主题的构建依赖，发布后必须能解析，不能只留在开发依赖中。禁止依赖仓库别名或未导出的内部路径。内置主题应由同一份包源码生成随主包发行的 JS、类型和样式，固定站点不要求安装全套主题。

## 6. 兼容、迁移和验收

- **旧配置保持可用**。短名称与 v1 `{ preset, ... }`、已有 `defineTheme({apiVersion:1,...})`、主题包默认对象继续由原适配器处理。v2 工厂用独立子路径导出。旧 `switcher: true` 保留全部内置主题的行为。已有内联 `categoryColors` 由迁移层转给 GitHub，不要求用户重写源文件。
- **冲突显式处理**。同一阅读字段同时出现在 v1 对象和新 `reader` 内时报告冲突，列出两条路径。v2 的私有字段不再增补到 v1 的 `ThemeConfig`。新增可选字段应保持原默认行为，删键、改类型和改变缺省语义须按主题包的破坏性升级发布。
- **第一阶段**。先做固定主题、`configure`、公共读取接口和真实 npm 第三方样例。保留现有内置切换器。验收需覆盖 TypeScript 正反例、JS 配置拒绝未知键、嵌套默认值、错误范围、无效路径与重复 ID、两个站点复用包不串配置、v1 输出兼容和 Rust 请求不变。
- **第二阶段**。把 GitHub 私有设置、颜色算法、活动区和首页卡片迁出公共渲染分支。迁移实验站，验证固定与切换模式、稀疏内容、无分类、英文界面、三语正文和窄屏，覆盖第三方样式集合。
- **发布门槛**。在 Windows 和 Linux 上使用真实打包产物创建全新项目，安装示例主题，校验类型、离线构建、两次产物逐字节一致、静态链接、CSP 和真实浏览器交互。验证热重载成功、失败与恢复。发布支持矩阵和迁移手册。

## 7. 本轮请评审的决定

1. 默认只写内置名字，定制或第三方主题显式导入。是否接受这个文件加载边界？
2. 公共阅读行为移到 `reader`，主题只声明私有视觉和布局选项。是否认同这条拆分线？
3. 首版支持第三方完整静态布局和同结构外观切换。跨结构无刷新切换、任意客户端插件和多层主题继承留待后续。是否符合首版目标？
