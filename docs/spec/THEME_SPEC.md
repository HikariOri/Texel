# Texel 主题规范 v1

本文适用于旧对象、独立样式包及共用插槽。新主题请使用 [Theme API v2](THEME_API_V2.md)，站点作者参阅[公共配置与 GitHub 选项](../manual/12-configuration.md)。

按 [ADR 0078](../adr/0078-category-colors.md)，GitHub 首页文章卡片依次显示一级分类及色点、日期（如有）、阅读时间。其他布局沿用标签。可选的 `theme.categoryColors` 将分类名映射到 `#RRGGBB`。名称经 NFC 规范化和首尾去空白后不得为空或重复，非法配置报 E0002。未指定的分类按名称稳定取色，未分类使用 `#8b949e`。

GitHub 预设的顶栏图标按钮为 32 × 32 CSS 像素。搜索和预设选择器展开时保持 32px 高。顶栏头像为 32px，外圈向外延伸 1px，不占布局空间。

[ADR 0064](../adr/0064-theme-api.md) · [配置](CONFIG_SPEC.md) · [主题参考](../manual/10-theme-reference.md) · [实现与测试](../design/THEME_IMPLEMENTATION.md)

本规范适用于 Node 构建端的 `texel.config.ts`。输入仍是 [SiteIr v3](IR_SPEC.md)。主题版本与 IR 版本各自独立。公开类型以 [theme.ts](../../packages/texel/src/theme.ts) 和 [types.ts](../../packages/texel/src/types.ts) 为准。

## 1　加载与组合

按 [ADR 0079](../adr/0079-theme-selection.md)，项目根配置只需选择主题。字符串 `theme: 'github'` 与 `theme: { preset: 'github' }` 等价。字符串仅接受内置 ID，区分大小写，未知 ID、路径、包名、数组、null 和布尔值均报 E0002。省略时使用 GitHub。需要独立配置时，从可信本地模块或 npm 包显式导入主题对象。原有对象写法继续兼容。

以下定义可放在 `theme/field-notes.ts`，由站点导入。

```ts
import { defineTheme, h } from 'texel';

export default defineTheme({
  apiVersion: 1,
  id: 'field-notes',
  preset: 'folio',
  tokens: { accent: '#11604b', measure: '46rem' },
  darkTokens: { accent: '#81dfb2' },
  css: '[data-texel-theme="field-notes"] .tx-prose h2 { font-weight: 600 }',
  slots: {
    footer: ({ children, href }) => h('div', null,
      children, h('a', { href: href('index.html') }, '返回首页')),
  },
  components: {
    callout: ({ block, children }) =>
      h('div', { 'data-note': block.callout_kind }, children),
  },
});
```

```ts
// texel.config.ts
import { defineConfig } from 'texel';
import theme from './theme/field-notes';
export default defineConfig({ theme });
```

`defineTheme` 提供类型提示并返回原对象。`defineConfig` 接受整个 `theme` 对象。校验发生在 `validateAndNormalizeConfig`。允许把定义放在本地模块、工作区或显式安装的 npm 包中。没有从文档、Frontmatter 或任意主题名自动加载代码的路径。

| 字段 | 约定 |
| --- | --- |
| `apiVersion`、`id` | 独立定义两者必填，版本为数字 `1`。ID 匹配 `^[a-z0-9]+(?:-[a-z0-9]+)*$`。一旦使用任一身份字段、`css`、`presetCss`、`slots` 或 `components`，必须提供完整身份。 |
| `preset` | 可选，必须是 `themePresets` 的键，区分大小写。省略时统一采用 `github`，包括只开启选择器和自定义主题未声明基础布局的情况。`default` 不是合法 ID。自定义 ID 无需加入预设表。 |
| `switcher` | 默认 `false`。为真时预加载所有内置样式，允许在同一文档内切换，保持站点级插槽、组件与配置。自定义 ID 不会自动加入菜单。 |
| `tokens`、`darkTokens` | 字符串字典。前者适用于两种颜色模式，后者补充或替换深色值。可独立用于原配置。 |
| `css` | 可信 CSS 字符串，写入 `assets/custom-theme.css`，在预设之后引入。建议用 `[data-texel-theme="…"]` 限定站点范围。 |
| `presetCss` | 独立布局包的完整预设 CSS，必须显式指定 `preset`。替换该 ID 的内置样式，选择器模式下其他 ID 仍用内置版。一般定制应使用 `css`。 |
| `slots`、`components` | 以表中公开名称为键的同步 React 函数字典。未知名称和非函数值报错。SSR 无浏览器对象或客户端事件。 |

配置格式错误报告 `E0002`。扩展字段不会传给 Rust、写入浏览器设置或成为可执行的搜索索引内容。已有 `theme.preset`、`theme.tokens` 与未选主题的配置不要求补充身份。没有默认合并两个主题对象的过程。用对象展开组合时，嵌套表也要显式合并。

## 2　变量、状态与优先级

| 层 | 例子 | 用途 |
| --- | --- | --- |
| 基础 | `--tx-p-zinc-50`、`--tx-p-blue-600`、`--tx-font-sans`、`--tx-measure` | 原色、字体、版心与尺寸 |
| 语义 | `--tx-bg`、`--tx-fg`、`--tx-prose`、`--tx-card`、`--tx-accent`、`--tx-border` | 表达用途。预设可能直接定义语义色，调整原色时应检查计算值。 |
| 组件 | `--tx-callout-note`、`--tx-env-result-bg`、`--tx-table-head-bg`、`--tx-g-node` | 覆盖局部组件，保留其他语义色 |

短键 `accent` 展开为 `--tx-accent`。以 `--` 开头的完整键保持原样。去掉可选前缀后首字符为 ASCII 字母或数字，其余允许字母、数字、下划线与连字符。值不得含分号、尖括号、花括号、注释起始符或 `url(`。CSS 文件内容拒绝直接写入 `@import`、`url(` 或闭合 style 标签。限制用于防止误配，无法隔离恶意模块。变量仍遵循 CSS 继承和选择器优先级。基础样式、预设、站点 CSS、站点变量依次应用，深色变量仅匹配深色根节点。避免使用 `!important` 或在组件内重复定义全局变量。

根节点 `data-texel-theme` 为站点定义 ID。省略 ID 时使用 `switcher` 或固定布局 ID（缺省为 `github`）。`data-preset` 指当前布局，`data-presets` 是允许切换的 ID 列表。`data-theme` 表示 light/dark，`data-font` 表示 sans/serif。前两者与明暗偏好相互独立。内置布局应只在 `[data-preset=…]` 下生效，数字开头的值须加引号。菜单色片也使用该属性，页面级变量宜使用 `:root[data-preset=…]`。

## 3　渲染契约

`h` 即 React 的 `createElement`。`LayoutProps` 和 `BlockProps<K>` 共享下列值。

| 参数 | 含义 |
| --- | --- |
| `children` | 当前渲染位置的默认 React 节点，可包裹或完整替换。通常输出一次。 |
| `site`、`locale`、`t(key)` | 已解析站点配置、当前语言及内置界面词条函数。主题自有文案应按 locale 提供翻译。 |
| `pagePath`、`href(path, anchor?)` | 当前站点相对 HTML 路径及相对链接助手。传入如 `books/tides/index.html` 的目标路径，锚点单独传，不带井号。 |

页面函数还接收 `slot` 和只读 `siteIr`。按具体页面先选一个插槽，再交给 `layout`，页脚单独执行。站点头部、资源、搜索和客户端入口由 PageShell 持有。

| 插槽 | 作用位置 |
| --- | --- |
| `home` | 根首页 `index.html`，默认子树含主内容 |
| `post` | 博客详情，含正文及文章辅助信息 |
| `chapter` | 普通章节、附录与语法示例章，含侧栏和章节导航 |
| `graph` | `graph.html`。保留原挂载点及控件才能驱动现有图谱 |
| `layout` | 所有 PageShell 页的主内容，包括索引、分部、档案、关于与参考文献 |
| `footer` | 站点页脚，未配置 `site.footer` 时子节点为空，仍可自定义 |

块函数按 `block.kind` 分发，获得对应的判别联合分支及 `renderBlocks(blocks)`、`renderInlines(inlines)`。递归渲染只传入子节点，传回当前块会无限递归。块覆盖适用于进入 RenderBlock 的节点。章节标题、目录、脚注列表、反链与引用预览等组合结构可能由单独的渲染路径生成。

| 分类 | 可用键 |
| --- | --- |
| 正文 | `paragraph`、`heading`、`list`、`quote`、`thematic_break` |
| 学术 | `environment`、`equation`、`footnote`、`bibliography_slot` |
| 交互 | `callout`、`tabs` |
| 图表 | `table`、`figure`、`figure_group` |
| 代码与 Notebook | `code`、`output` |

```ts
components: {
  quote: ({ block, renderBlocks }) => h('blockquote', { className: 'pull' }, renderBlocks(block.body)),
  table: ({ children }) => h('div', { className: 'ledger' }, children),
}
```

保留默认子树即可复用锚点、编号、引用、标题、复制、公式、表格横向滚动、折叠、键盘操作及辅助技术语义。完全替换时由作者维护这些行为。不得改写 IR、重新编号、执行 Notebook、拼接未净化 HTML，或将私有路径、密钥注入页面。

## 4　动效与可访问性

预设声明 `--tx-motion-duration`、`--tx-motion-ease` 与 `--tx-motion-in`。后者取已定义关键帧名 `tx-fade`、`tx-slide`、`tx-lift`、`tx-mist`、`tx-print`，也可在自定义 CSS 中声明新名字。时间值应带单位。选择器、目录和组件状态使用这些参数派生的快慢时长。共享组件使用 `--tx-dur-base`、`--tx-dur-fast` 和 `--tx-ease-out`。

交互必须能用键盘完成，焦点可见。不得用动画延迟导航或依赖动画结束事件提交内容。系统减少动态效果时直接应用布局。缺少视图过渡或自动尺寸插值的浏览器使用普通状态切换。主题须验证深浅两种模式、窄屏、长公式、宽表和无外部网络下的阅读。

## 5　分发

主题包默认导出 `ThemeDefinition` 兼容对象。纯布局包可直接提供结构类型和 CSS，无须在浏览器导入 React。`@texel/theme-<id>` 为本仓库的 18 个包，独立作者请使用自己的包名。建议声明兼容的 texel 版本并随包提供许可证、类型、使用示例和 CSS。升级接口主版本前保留 v1 校验与迁移说明。

### GitHub 首页活动

选中年份使用 12px 字号、18px 行高和 400 字重，见 [ADR 0085](../adr/0085-github-year.md)。

按 [ADR 0082](../adr/0082-github-contribution-activity.md)，GitHub 首页以公开文章及书籍的 UTC 日期生成活动记录。作品级 `date` 计创建，`updated` 计最近一次更新，仅有后者时单独计更新。两者同日只计创建。排除草稿，不统计章节、文件修改时间或 Git 历史。没有有效事件时不输出活动区。其他主题不展示该区域。

按 [ADR 0086](../adr/0086-github-calendar-weeks.md)，浏览器进入首页时以 UTC 当天为截止日，默认选中当年，即使当年尚无活动。标题显示 `11 contributions in the last year` 等实际总数。日历从本周周日往前 52 周开始，首尾均计入，共 53 列、365 至 371 天。末列只画到当天，月标签按周日所属月份定位。每格 10px，间隔 3px，图表与下方活动标题间隔 24px。每天 0、1、2、3、4 次及以上分别对应五级色阶。统计说明提供实际起止日期和色阶含义。

按 [ADR 0087](../adr/0087-github-explicit-year.md)，主动选择任意年份后按自然年显示，标题如 `11 contributions in 2026`。点击默认高亮的当年也会切换。日历和统计说明覆盖该年 1 月 1 日至 12 月 31 日，当年只计截至 UTC 当天的贡献，之后的日期格为空。重新进入首页恢复最近一年。构建时只输出有活动的自然年和对应记录，禁用脚本时直接展示自然年归档。滚动窗口由浏览器从这些记录计算，不将系统日期写入静态产物。

日历、总数和时间线共用同一组事件。按月倒序显示非空的 Created posts、Updated posts、Created books、Updated books 分组，包含单复数正确的数量。组内按日倒序列出作品链接和日期，桌面端可显示文章一级分类或书籍首个标签。原生折叠控件默认展开。收起分组时保留标题的视口位置，下方内容向上移动，包括在页底操作时。

按 [ADR 0088](../adr/0088-github-activity-rows.md)，创建组使用 Octicons 的 `repo-push`，更新组使用 `pencil`。桌面单行记录高 30px，标题区占 2/3，分类区占 1/6，日期靠右。长标题允许换行，视口宽度小于 544px 时隐藏分类。月份之间、末月与追加按钮之间、按钮与索引导航之间各留 24px。索引导航和页脚使用 12px 字号、18px 行高。页脚保留 `site.footer` 原文。

按 [ADR 0083](../adr/0083-github-activity-filter.md)，选择年份同时切换日历和时间线，清除之前的筛选与翻页状态。最近一年和当年从当前月开始，历史年份从 12 月开始。活动标题下留 16px，首个月份文字行上方再留 4px。Show more activity 每次追加前一个自然月，允许跨年，显示到最早公开活动月为止。空月或空日保留日期标题，居中显示作者名（缺省用站点标题）和无活动提示。关闭日历后仍可逐月展开。

所有日期格都是可按键操作的筛选按钮。点击先显示当天条目，重新计算各组数量，保持日历总数、日期格的屏幕位置和 URL 不变，不跳转或高亮条目。即使在页底，指针不动再次点击也可取消筛选。单日视图中的 Show more activity 保留当天条目与选中态，从所选日期的上一个自然月开始追加，沿用月度视图的结束条件。再次选择同一天、使用 Clear filter 或重新选择年份会清除筛选及追加月份，恢复该年份的初始月度视图。每幅日历只有一个 Tab 停靠点，上下方向键移动一天，左右移动一周。静态 HTML 按自然年保留全部活动，浏览器本地筛选。

按 [ADR 0084](../adr/0084-github-calendar-selection-and-home.md)，选中日期保持原色，其他日期不透明度降至 50%，图例不变。键盘焦点使用蓝色描边，鼠标点击不加描边。GitHub 首页省略 Bookshelf 区块，保留独立书籍页、书籍导航与贡献记录。切换其他布局仍使用各自的书架。

按 [ADR 0081](../adr/0081-github-calendar-tooltips.md)，悬停任意日期或聚焦日期按钮时，在格子上方居中展示英文提示。可视空间不足时翻转或平移。提示使用完整英文月份和日期序数，区分 No contributions、1 contribution 和复数。数字为当天创建与更新的实际总数，不按颜色等级截断。提示不遮挡点击，移出、失焦、按 Esc 或切换页面时关闭。

### GitHub 界面语言

按 [ADR 0071](../adr/0071-github-ui-language.md)，GitHub 预设内置界面固定使用英文。内置首页和文章导航分别显示 Overview、Posts。自定义导航、站点信息、作品内容及正文编号语言不变。启用选择器时按实际选中的布局更新界面文字与辅助标签，其他布局恢复站点或作品语言。此规则不改变 CLI、页面内容 lang 和用户配置格式。

按 [ADR 0089](../adr/0089-github-browser-titles.md)，GitHub 浏览器标签标题按页面类型生成。首页用 `站点名 (显示名)`，未配置个人资料或同名时只用站点名。书架、文章、归档、分类、系列、标签和图谱索引用 `Your` 加内置英文栏目名。语法目录和关于页用 `栏目名 · 站点名`，分类与系列详情保留分类路径。文章和书籍首页用 `站点名/slug: 作品标题`，分部、章节和参考文献用 `当前页标题 · 站点名/slug`。标题随导航、历史和主题切换同步，保持站点图标及分享元数据不变。

### GitHub 个人页布局

参见 [ADR 0072](../adr/0072-github-profile-layout.md)。桌面宽屏的主页主体最大宽度为 1216px。作者头像、首排卡片与活动区按快照几何尺寸验收。导航中的 GitHub 标志仅在配置具有网址的 github 社交项时出现，链接到该网址。日历以星期日为首日，日期按月归档。

按 [ADR 0091](../adr/0091-github-profile-bio.md)，姓名下方的账号行使用 20px 字号、300 字重和次要文字颜色。个人简介独立成段，使用 16px 字号、400 字重和正文颜色。两者行高均为 24px。姓名及账号区下方留 16px，非空简介下方留 16px。窄屏下简介在头像下方占满作者栏宽度。

按 [ADR 0092](../adr/0092-github-profile-details.md)，GitHub 主题在账号行、顶栏与浏览器标签中优先使用 `profile.username`，缺省时使用站点名。与姓名相同的账号不重复显示。代词接在账号后。公司、地点、当地时间、个人网站和社交链接按顺序展示，空项省略。当地时间只在浏览器计算，静态产物仅记录时区。站点统计行（文章、书籍、分类、标签与站点总量）继续受 `showStats` 与 `site.profile.stats` 控制。其他主题继续使用公共资料。

按 [ADR 0093](../adr/0093-github-profile-status.md)，桌面头像状态徽标收起时为 38×38px，内部 emoji 使用 15px 字号和 20px 行高。悬停或键盘聚焦时图标位置固定，徽标显示双层阴影并在 200ms 内向右展开，单行文字淡入并按可用宽度显示省略号。离开后立即收起并恢复原阴影，偏好减少动态效果时直接切换。忙碌时展开边框呈黄色。纯文字状态使用 💭，空状态或已过期状态只显示笑脸。浏览器检查到期时间，构建不读取当前时间。统计行使用 16px `GraphIcon` 并与 14px/21px 文本按行内基线对齐。`Links` 与 `Site total` 区块桌面端均采用与资料行一致的无边框纵向列表、16px 标题和 Primer 图标（字数按千分位分组），窄屏 `Links` 收为 32×32 图标按钮。Instagram 使用 16px 实心相机图标。

按 [ADR 0090](../adr/0090-github-profile-scroll.md)，GitHub 个人页的两行顶栏、作者栏和文章卡片随文档一起滚动。桌面和窄屏均不吸顶。此规则不改变阅读页及其他主题的顶栏定位。

按 [ADR 0074](../adr/0074-github-responsive.md)，有作者资料和文章时，视口宽度从 1012px 起使用 296px 作者栏和 24px 栏距，768–1011px 使用 256px 作者栏和 16px 栏距。两档均为双列卡片。低于 768px 时，资料与文章上下排列，卡片改为单列。导航可横向滚动，加载和调整视口时应露出当前页入口。日历日期网格在自身容器内滚动。

GitHub 顶栏隐藏阅读进度条，保留当前导航项的选中线，并以隐藏粗体伪元素预留标签宽度避免切换标签时顶栏横向抖动。点击左上角菜单按钮时展开全高左侧导航抽屉（`320px`、右圆角 `12px`、使用 Primer `--overlay-bgColor` / `--overlay-backdrop-bgColor` / `--shadow-floating-small`），同时锁定主页面滚动、隐藏滚动条并以当前滚动条宽度补偿右侧内边距，保持顶栏标签可见；抽屉依次包含主导航、站点工具（Knowledge Graph 与可用时的 RSS/Atom）及公开作品列表（`Top works`，默认展示 5 项，支持按 5 项渐进 `Show more` / `Show even more` 展开直至全部显示后隐藏，以及带前置搜索图标与 `ChevronUpIcon` 收起切换的内联筛选框，展开筛选时隐藏追加按钮）。GitHub 的 `Posts` 索引页隐藏冗余的右侧作者与统计侧栏（`.tx-reading-side`），其他主题保留该侧栏。首页文章标题悬停或卡片链接获得键盘焦点时，在标题上方显示完整标题。仅悬停标题文字时显示蓝色下划线和手型指针，卡片留白、徽标与元信息使用默认指针，不触发下划线。以上行为仅在 GitHub 布局下生效。

按 [ADR 0094](../adr/0094-github-works-lists.md)，GitHub 预设的 `Books`（`books/index.html`）与 `Posts`（`blog/index.html`）索引页采用 GitHub Repositories 风格列表：有作者资料时在 `>= 1012px` / `768–1011px` 沿用 1216px 双栏布局（左侧 296px / 256px 作者资料栏，右侧流体列表栏），顶栏随文档滚动，低于 768px 隐藏重复作者栏；无作者资料的站点采用单栏无外框列表。列表顶部提供离线关键词搜索、分类/主题筛选、排序与清除筛选条（无 JS 保留完整静态列表）；每行采用 24px 纵间距与细底边分隔，显示 20px 标题、`Book`/`Post`/`Pinned` 徽标、Primer 蓝色 topic 胶囊、一级分类色点、章数或阅读量与日期，以及右侧 Primer 次级操作按钮。

按 [ADR 0097](../adr/0097-github-archives-categories-series.md)，GitHub 预设的 `Archives`（`blog/archives/index.html`）、`Categories`（索引与详情页）及 `Series`（索引与详情页）沿用相同的 1216px 双栏个人页与随文档滚动顶栏：`Archives` 采用 GitHub Commits 竖线年份时间轴与离线关键词/年份/分类筛选，条目展示分类色点、系列、阅读时长与等宽日期徽章；`Categories` 索引页采用带最新文章预览与数量胶囊的 GitHub 目录树列表，详情页提供可点击父级面包屑与子分类快捷入口；`Series` 索引页展示有序篇目预览与总阅读量，详情页按 `01`/`02` 序号徽章排列阅读顺序。所有页面在 `< 768px` 隐藏重复作者栏并保持零横向溢出，切换其他预设恢复各自原样式。

按 [ADR 0098](../adr/0098-github-tags-about-graph.md)，GitHub 预设的 `Tags`（`tags/index.html`）与 `About`（`about/index.html`）同样沿用 1216px 双栏个人页与随文档滚动顶栏：`Tags` 提供离线关键词筛选并同步更新顶部 Primer topic 胶囊云与下方带 `TagIcon` / 计数徽标的标签分组卡片（保留各标签锚点与目标的书籍/文章图标）；`About` 采用带 `account / about.md` 标题栏与字数/时长统计的 Primer 文档框并保留 `#sec-texel-post` 与 16px/24px 排版。`Graph`（`graph.html`）保持全部现有图谱控件 ID 与多语言文案，共享样式修复所有主题的 `.tx-graph-panel` 卡片边框与 `.tx-graph-list` 去圆点列表，GitHub 预设补充 Primer 顶栏、工具栏、侧栏卡片与高对比主按钮（深色模式白字 `--fgColor-onEmphasis` 配 `--bgColor-accent-emphasis`）。

按 [ADR 0077](../adr/0077-github-tab-navigation.md)，GitHub 布局通过 HTTP(S) 切换同站索引标签时保留顶栏，显示 3px 蓝色加载条，完成后同步正文、标题、元数据、当前标签和浏览器历史。加载条独立于阅读进度，减少动态效果时静态显示。连续选择以最后一次为准。仅兼容的内置索引页（含语法目录和关于页）标记为可切换，包含 GitHub 的布局选择器也支持该能力。这些页面采用 `connect-src 'self'`，其他生产页面沿用 `connect-src 'none'`。保留独立 HTML、组合键点击和新标签页。自定义布局、首页或页脚插槽、不同嵌入媒体策略、加载失败时使用文档导航。

### GitHub 正文排版与阅读界面

按 [ADR 0073](../adr/0073-primer.md)、[ADR 0095](../adr/0095-github-reading-views.md) 与 [ADR 0096](../adr/0096-github-reading-polish.md)，Primer 规则限于 `github` 预设，并同时覆盖博客正文、书籍章节 `<section>`、引言容器以及表格、数学环境、Callout 与脚注内的行内代码和定义列表。普通正文采用 16px/24px；表格边框与隔行底色只作用于 `normal` 表格，学术三线表不附加隔行底色。代码块移除装饰圆点与行号竖线并采用 Primer 浅底标题栏；Callout 对齐 GitHub Alerts 左竖线与语义色；数学环境、Notebook 输出、标签页、脚注、悬浮预览卡片与返回顶部控件均映射到 Primer 语义色，宽内容仅在自身容器内横向滚动。博客详情页在 `>= 1012px` 采用 1216px 双栏仓库阅读布局（顶部 `account / slug` 面包屑、左栏去重后的文档框、右栏 296px `About` 资料栏与粘性 `On this page` 滚动联动目录），窄屏自动隐藏右侧栏并恢复行内元信息与折叠目录；书籍阅读页采用等宽 960px 文档框、GitHub 文件树样式（含目录/文件/Notebook 图标与当前章左侧蓝色指示条）、文件列表式书目与双列对称翻页卡片。文献定位中的页码和章号标签沿用作品语言。样式随主题包离线分发。

按 [ADR 0075](../adr/0075-github-fonts.md)，GitHub 的界面、正文和图谱标签采用 Primer 的 `--fontStack-sansSerif`，代码采用 `--fontStack-monospace`。固定 GitHub 的站点不生成字体按钮。切换器在 GitHub 下隐藏该按钮，字体渲染不受 `data-font` 影响，保留其他布局的配置和读者偏好。

简体中文页面（`zh-CN`、`zh-Hans`、`zh-SG`）在通用 `sans-serif` 之前尝试本地 Noto Sans SC。保留文档语言，不引入远程字体。
GitHub 首页文章卡片与列表标题按作品 `lang` 选择字重，未指定时继承页面语言。简体中文使用 500，其他语言使用 600。
