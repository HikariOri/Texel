# 12　公共配置与 GitHub 主题完整参考

[手册](README.md) · [站点配置规范](../spec/CONFIG_SPEC.md) · [主题作者接口](../spec/THEME_API_V2.md) · [实验站](../../examples/playground/texel.config.ts)

## 先跑起来

固定使用默认主题时只写 `export default { theme: 'github' }` 即可。要改卡片数量、分类颜色等，把下面两个文件放在项目里。目录名可改，导入路径随之调整。配置入口为根目录的 `texel.config.ts`，也支持 .mts、.js 或 .mjs，同时只能存在一个。不会自动扫描并加载主题。

```ts
// texel.config.ts
import { defineConfig } from 'texel';
import github from './themes/github.config';

export default defineConfig({
  theme: github,
  site: { title: '我的笔记' },
  previewSource: 'auto',
  previewIds: false,
  showRelations: false,
  // exampleBook: 'syntax', // 有 books/syntax/ 时再打开
  // graph: { enabled: true, maxLocalNodes: 300 },
});
```

```ts
// themes/github.config.ts
import github from 'texel/themes/github';

export default github.configure({
  colorScheme: 'system',
  lineNumbers: false,
  categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' },
  cards: { count: 6, showCategory: true, showReadingTime: true },
  profile: { showStatus: true, showStats: true },
  activity: { enabled: true, showCalendar: true },
  posts: { showReadingTime: true, showWordCount: true },
  books: { showReadingTime: true, showWordCount: true },
  pagination: { enabled: true, pageSize: 30 },
});
```

除了两项示例配色，第二个文件显示的是默认值。可以只写 `github.configure({ cards: { count: 4 } })`，其他字段自动补全。独立声明选项时用 `import type { GitHubOptions } from 'texel/themes/github'` 和 `satisfies GitHubOptions` 获得字段提示。

## 顶层阅读开关

以下字段直接平铺在 `texel.config.ts` 顶层（与 `site`、`theme` 同级）。所有字段可省略，未知字段或类型错误会阻止构建。表格边框样式、代码高亮配色与行号、明暗方案均归各主题自身管理（ADR 0099）。

| 路径 | 默认 | 用法 |
| --- | --- | --- |
| compiler.mode | `'strict'` | 编译器严格程度：`'strict'`（默认，语义/引用/文献/标题/数学宏错误阻断构建）或 `'loose'`（宽松模式，将上述可恢复写作错误降级为警告并渲染无断链回退占位，安全/路径/配置/语法/资产硬错误永不降级）。可用 CLI `--strict` / `--loose` 临时覆盖（[ADR 0110](../adr/0110-compiler-history-diff-and-modes.md)）。 |
| exampleBook | 未设置 | 示例书目录名，例如 syntax。允许英文字母、数字、下划线和短横线。匹配的公开书提供语法目录和源码对照。自动导航会增加入口，手写导航需自行添加。 |
| previewSource | auto | 引用预览来源。auto 同章隐藏、同书跨章显示章名、跨作品显示作品及章节名。always 总是展示完整来源，never 始终隐藏。 |
| previewIds | false | 引用预览显示标识符，适合核对引用。 |
| showRelations | false | 在支持的对象下展示依赖、证明、相关等已有关系，不改变图谱计算。 |

## GitHub 专属选项

路径相对于 `github.configure(...)`。GitHub 使用固定字体、英文界面、Primer 网格表格和固定 Shiki 配色（`github-light` / `github-dark`），正文语言、交叉引用和编号仍遵循作品设置。

| 路径 | 默认 | 用法和前提 |
| --- | --- | --- |
| colorScheme | system | `system` 跟随系统，`light` 或 `dark` 指定初始明暗。浏览器保存的读者偏好优先。 |
| lineNumbers | false | 是否在代码块中显示行号。复制时不带行号。 |
| categoryColors | {} | 一级分类名到六位十六进制颜色的映射，必须带 #。不接受短色、透明度或颜色名。 |
| cards.count | 6 | 1–12 的整数。首页最多显示多少篇公开文章。日期降序，同日按 ID 升序，无日期排最后。不影响归档、全文检索或活动区。 |
| cards.showCategory | true | 控制卡片的分类圆点、一级名称及摘要里的分类路径。关闭仍保留日期。 |
| cards.showReadingTime | true | 控制时钟图标和预计分钟数。 |
| profile.showStatus | true | 控制首页头像旁的状态徽标。需要 avatar，窄屏自动隐藏。如果 social 中有 icon 为 github 的 URL，徽标会链接到该地址。 |
| profile.showStats | true | 控制文章、书籍、分类、标签和站点总量统计，沿用 site.profile.stats 前提。 |
| activity.enabled | true | 首页活动区总开关。公开文章和书籍均无有效日期时自动省略。 |
| activity.showCalendar | true | 只控制热力图和图例，关闭后仍有按年、月组织的活动列表。enabled 为 false 时此项无效。 |
| posts.showReadingTime | true | 控制文章列表、正文栏头与侧栏、归档、分类及系列页中的阅读分钟数（`min read` / `min total`）。 |
| posts.showWordCount | true | 控制文章列表、正文栏头与侧栏、分类及系列页中的字数统计（`words`）。 |
| books.showReadingTime | true | 控制书籍列表、书主页 `README.md` 栏头与章节栏头中的阅读分钟数（`min read`）。 |
| books.showWordCount | true | 控制书籍列表、书主页 `README.md` 栏头与章节栏头中的字数统计（`words`）。 |
| pagination | `{ enabled: true, pageSize: 30 }` | 控制 Posts / Books 列表底部 Primer `< Previous` / `Next >` 翻页栏。支持简写布尔值（如 `pagination: false` 关闭分页）或对象 `{ enabled?: boolean, pageSize?: number }`（`pageSize` 为 1–100 整数，默认 30，与 GitHub Repositories 一致）。结果不超过单页时自动隐藏翻页栏；筛选、搜索或排序会跨全部条目执行并重置回第 1 页。 |

分类取 `categories` 的第一项，例 `[数学, 几何]` 对应数学。键先做 Unicode NFC 规范化，再去首尾空白，大小写敏感。空键或规范化后重名会报错。显式颜色优先，未分类为 `#8b949e`。其他名称按 UTF-8 字节计算 32 位 FNV-1a，再对[固定 24 色表](../../packages/texel/src/themes/github/category-color.ts)长度取余。数学自动色为 `#0969da`，本例覆盖为 `#3178c6`。新增文章不会改变已有分类颜色，不同分类可能同色。

### GitHub 个人资料

在 [texel.config.ts](../../examples/playground/texel.config.ts) 的 `site.profile` 中设置 `name`（粗体显示名）、`bio`、`avatar` 和 `location`。这些资料由各主题共用。GitHub 专属字段在 [themes/github.config.ts](../../examples/playground/themes/github.config.ts) 中设置。

```ts
import github from 'texel/themes/github';

export default github.configure({
  profile: {
    username: 'HikariOri',
    status: { preset: 'home', busy: true },
    // pronouns: 'they/them',
    // company: 'Example Studio',
    timeZone: 'Asia/Shanghai',
    website: 'https://hikariori.github.io/',
    socialAccounts: ['https://x.com/lemon20772', 'https://www.instagram.com/yaojie963/'],
  },
});
```

- `username` 显示在姓名下方、顶栏和浏览器标签中，省略时使用 `site.title`。代词 `pronouns` 接在账号后，公司 `company` 单独占一行。不填就隐藏。
- `timeZone` 设为时区名称（如 `Asia/Shanghai`）或固定偏移（如 `+08:00`）。浏览器按分钟更新当地时间，禁用脚本时只显示时区。省略字段即可关闭。
- `website` 是个人网站，`socialAccounts` 按顺序列出最多四个公开 HTTP(S) 链接。X 和 Instagram 自动显示账号名，其他网站显示网址。原有的 `site.profile.social` 链接和二维码仍可使用。

#### 头像状态

在 GitHub 主题的 `profile.status` 中设置。将鼠标移到徽标上或用键盘聚焦，文字会向右展开。离开后立即收起。系统开启减少动态效果时跳过动画。只有文字时显示 💭，没有内容时只显示笑脸。需要完全隐藏徽标时，设置 `profile.showStatus: false`。

| 字段 | 说明 |
| --- | --- |
| `preset` | 可选 `vacation`（🌴 On vacation）、`sick`（🤒 Out sick）、`home`（🏠 Working from home）或 `focusing`（🎯 Focusing）。 |
| `emoji` | 单个 Unicode 表情或 [GitHub 短码](https://api.github.com/emojis)，如 `:woman_technologist:`。本地解析，23 个专用图片短码采用近似表情。 |
| `message` | 最多 80 个可见字符。文字和表情可以分别覆盖预设。 |
| `busy` | 默认 `false`，设为 `true` 后展开时边框为黄色。 |
| `expiresAt` | UTC 时间，如 `2027-01-01T00:00:00Z`。省略时永不过期。浏览器到期后显示笑脸，静态文件仍包含原文。禁用脚本时有期限的状态只显示笑脸。 |
| `visibleTo` | 默认 `'everyone'`。静态站无法验证组织成员，使用 `{ organization: 'example' }` 时构建会省略该状态内容。 |

### 活动区如何统计

在文章或书籍根目录的 `index.md` 中填写 Frontmatter 日期。例如某本书的首版和最近一次更新分别在九月与十二月。

```yaml
date: 2026-09-01
updated: 2026-12-12
```

九月显示 **Created 1 book**，十二月显示 **Updated 1 book**。文章对应 **Created** 和 **Updated** 的 post 分组。只有 `updated` 时只计更新。同日创建和更新只算创建。只记录最近一次更新，不追溯历史版本，也不将同一本书的各章单独计数。无需 GitHub 账号或 API 密钥。

每次打开首页，日历显示之前 52 个完整周和本周截至今天（UTC）的日期，周日开始。跨年后即使还没有新文章，日历也会随日期更新，无需重新构建。历史年份按自然年统计，禁用 JavaScript 时所有年份都按自然年展示。

热力图按当天 0、1、2、3、4 次及以上活动着色。鼠标悬停或键盘聚焦日期可查看准确数量。空白日期会显示类似 `No contributions on July 15th.` 的提示。按 Esc 关闭提示。点击任意方格查看当天的活动，再次点击同一格或点击 **Clear filter** 恢复初始月度视图。

蓝底白字标出选中的年份。默认高亮当年，标题显示最近一年的贡献。点击该年份后改为统计从 1 月 1 日到今天的贡献，全年日历中未来的日期留空。重新打开首页可回到最近一年。

当年的活动列表从当前月开始，往年从 12 月开始。**Show more activity** 每次追加一个月，可以从一月继续查看上一年十二月，直到最早有记录的月份。选中日期时，第一次追加的是该日期的上一个自然月。空日、空月会显示无活动提示，使用 `site.profile.name`，缺省时使用 `site.title`。

## Folio 专属选项（现代瑞士出版旗舰主题，[ADR 0100](../adr/0100-folio-academic-monograph-theme.md)）

路径相对于 `folio.configure(...)`（自 `texel/themes/folio` 导入，同时导出 `FolioOptions` 与 `ResolvedFolioOptions` 类型）。Folio 提供独立的现代瑞士极简首页、离线筛选工具栏、书籍章节顶眉、双栏博客粘性大纲、Booktabs 三线表与完整中/英/日三语界面。

```ts
// themes/folio.config.ts
import folio from 'texel/themes/folio';

export default folio.configure({
  colorScheme: 'system',
  fontFamily: 'sans',
  accent: 'cobalt', // 'cobalt' | 'vermilion' | 'emerald' | 'carbon' | '#RRGGBB'
  measure: 'standard', // 'compact' (41rem) | 'standard' (46rem) | 'wide' (52rem)
  lineNumbers: false,
  codeTheme: { light: 'github-light', dark: 'github-dark' },
  home: { postCount: 6, showBooks: true, showAuthor: true },
});
```

| 路径 | 默认 | 用法和说明 |
| --- | --- | --- |
| colorScheme | system | `system` 跟随系统，`light`（画廊纯白 `#ffffff`）或 `dark`（黑曜石深底 `#0b0c0f`）。 |
| fontFamily | sans | 默认正文字族（`sans` 或 `serif`），读者仍可在顶栏随时切换。 |
| accent | cobalt | 强调色预设（`cobalt` / `vermilion` / `emerald` / `carbon`）或自定义 6 位十六进制色值 `#RRGGBB`。 |
| darkAccent | 按预设派生 | 可选深色模式 6 位十六进制强调色覆盖。 |
| measure | standard | 正文阅读行宽：`compact`（41rem）、`standard`（46rem）、`wide`（52rem）。 |
| lineNumbers | false | 是否在代码块左侧显示行号（复制时不带行号）。 |
| codeTheme.light / dark | github-light / github-dark | Shiki 构建期浅/深双主题代码配色名。 |
| home.postCount | 6 | 首页文章目录最多展示的文章数（`1`–`12`）。 |
| home.showBooks | true | 首页是否展示专著画廊分区。 |
| home.showAuthor | true | 首页是否展示刊头/刊记作者信息块。 |

## 站点资料与导航

下面的 `site` 可替换第一个示例的 site。请换成真实网址和本地资源，未使用的字段直接省略。

```ts
site: {
  title: '数学札记',
  subtitle: '几何、代数与计算',
  description: '个人学习笔记',
  url: 'https://example.org',
  base: '/notes/',
  output: 'dist',
  logo: 'assets/logo.svg',
  favicon: 'assets/favicon.svg',
  banner: 'assets/banner.svg',
  license: 'CC-BY-4.0',
  nav: 'auto',
  footer: '© 2026 林知',
  profile: {
    name: '林知',
    bio: '用代码画出数学',
    location: '上海',
    avatar: 'assets/profile.jpg',
    avatarShape: 'circle',
    stats: true,
    links: [{ label: '主页', url: 'https://example.org' }],
    social: [
      { name: 'GitHub', icon: 'github', url: 'https://github.com/example' },
      { name: '邮箱', icon: 'mail', url: 'mailto:hello@example.org' },
      { name: '二维码', icon: 'qrcode', qrcode: 'assets/contact.png' },
    ],
  },
},
```

| 字段 | 默认和约束 |
| --- | --- |
| site.title、subtitle、description | 标题默认 Texel Notes。副标题与简介可省略。布局决定展示位置。 |
| site.url、base、output | url 可省略，填写 HTTP(S) 源，不含部署子目录。base 默认 /，子目录写这里。output 默认 dist，项目内相对目录。 |
| site.logo、banner、footer | 可选的本地标志、横幅和页脚文字。GitHub 有文章时收起首页介绍横幅。 |
| site.favicon | 可选的项目内相对路径，支持 `.svg`、`.png`、`.ico`。自动拷贝为内容哈希资产并生成对应 MIME 的 `<link rel="icon">`；省略时使用内置 `assets/favicon.svg`。 |
| site.nav | 默认 auto。可替换成有序的 `[{label:'文章', href:'blog/index.html'}]`。 |
| site.license | 默认无。公开文章末尾可用 CC-BY-4.0、CC-BY-SA-4.0、CC-BY-ND-4.0、CC-BY-NC-4.0、CC-BY-NC-SA-4.0、CC-BY-NC-ND-4.0。 |
| site.profile | 整组可省略。提供时 name 必填且非空。bio、location、avatar 均可选。GitHub 顶栏头像为 32 CSS 像素，外圈向外延伸 1 像素。 |
| profile.avatarShape、stats | 形状由布局决定，允许 circle、rounded、square。统计默认不显示，设为 true 后仍受主题控制。 |
| profile.links | 可选普通链接数组，每项含 label 和 url。 |
| profile.social | 每项必填 name，icon 可选（github、mail、wechat、qrcode 等），url 和 qrcode 二选一。链接用 HTTP(S) 或 mailto。二维码为 assets/ 下的 PNG、JPEG 或 WebP。 |

## 其余公共配置

这些字段与 `site`、`theme` 同级。以下示例只列默认值或空覆盖。具体的内容字段与目录约定见[配置规范](../spec/CONFIG_SPEC.md)。

```ts
i18n: { defaultLocale: 'zh-CN', locales: {} },
math: { renderer: 'mathjax', font: 'newcm', strict: true, macros: {} },
numbering: {},
environments: {},
bibliography: { sources: [], scope: 'book' },
notebook: {
  python: 'python', kernelName: 'python3',
  timeoutSec: 120, totalTimeoutSec: 600,
  echo: true, output: true, eval: true, warning: true, cache: true,
},
graph: { enabled: false, maxLocalNodes: 300 },
includeDrafts: false,
```

| 路径 | 可选值、含义与依赖 |
| --- | --- |
| i18n.defaultLocale | 默认 zh-CN，内置 en、ja，支持自定义。作品 lang 可覆盖。 |
| i18n.locales[语言] | ui、env、kind、callout、diagnostics 均为键到文案的字典。templates 可覆盖 part、chapter、appendix、section 字符串。 |
| math.renderer、font | mathjax 或 katex。MathJax 字体 newcm 或 tex。官网显式选用 katex。 |
| math.strict、macros | 严格检查开关与编译期展开的 TeX 宏字典（支持无参与 `#1`..`#9` 带参宏），例如 `{ RR: '\\mathbb{R}', norm: '\\left\\lVert #1 \\right\\rVert' }`。 |
| numbering.part、chapter | 分部默认 roman，也可用 arabic。章节目前仅支持 global（全书连续编号）。 |
| numbering.counters[计数器名] | 按名称覆盖，三个字段都要填写。scope 可取 book、part、chapter、section。format 为编号模板，例如 `'{chapter}.{section}.{n}'`。members 为非空的共享计数成员数组，跨计数器不可重名。 |
| environments[环境名] | numbered 默认为 true。counter 可指定计数器。attributes[属性名] 提供必填的 type（string、bool、int）和可选的 required 布尔标记。 |
| bibliography.sources、style | 文献文件相对路径数组。可指定内置样式名或项目内 .csl 路径。默认 gb-t-7714-2015-numeric，还支持 apa、ieee。 |
| bibliography.locale、scope | locale 可覆盖显式的 i18n.defaultLocale，二者均省略时由引擎处理。scope 为 book 或 chapter。 |
| notebook.python、kernelName | Python 可执行文件或路径和内核名。 |
| notebook.timeoutSec、totalTimeoutSec | 每个单元和整个 Notebook 的超时秒数。 |
| notebook.echo、output、eval、warning、cache | 分别控制展示源码、展示输出、允许求值、展示警告、复用缓存。只有显式指定 --execute 才会执行 Notebook，请仅执行可信文件。 |
| notebook.maxConcurrency | 可选正整数。默认取 jobs 和 4 的较小值。 |
| graph.enabled | 默认 `false`。设为 `true` 时生成 `graph.html`、`graph.json`、`graph-data.js` 与前端图谱脚本并显示页面导航入口。 |
| graph.maxLocalNodes | 局部知识图谱节点上限，正整数（默认 300）。 |
| includeDrafts | 默认 false。可通过构建参数包含草稿，首页最新文章和活动区仍排除所有草稿。 |

### 内置计数器

| 名称 | 重置范围与默认格式 | 共享成员 |
| --- | --- | --- |
| theorem | section，`{chapter}.{section}.{n}` | definition、theorem、lemma、corollary、proposition、axiom、conjecture、property、identity |
| example | section，`{chapter}.{section}.{n}` | example、counterexample |
| exercise | section，`{chapter}.{section}.{n}` | exercise |
| figure | chapter，`{chapter}.{n}` | figure、figure-group |
| equation、model、video、table、algorithm | chapter，`{chapter}.{n}` | 各自独立，只包含同名成员 |

## 多主题切换与自定义主题

- 固定主题直接填选择（如 `theme: 'github'` 或 `theme: github.configure(...)`）。多个主题使用 `import { defineThemeSet } from 'texel/theme'` 后写 `defineThemeSet({ initial: github, alternatives: ['folio'] })`。参见[实验站集合](../../examples/playground/themes/demo.ts)。同源已保存的有效 ID 优先；固定主题不读取该偏好。
- 已彻底移除旧版 v1 主题对象（`theme: { preset, ... }`）与 `reader` 包装层，详见 [ADR 0099](../adr/0099-config-v2-cleanup-and-theme-ownership.md)。
- 自定义 `tokens`、`darkTokens`、`colorScheme`、`code`、`slots`、`components` 均通过 Theme API v2（`defineTheme` 自 `texel/theme` 导入）实现。自行设计主题时参阅[第三方主题示例](../../examples/theme-paper/README.md)与[自定义布局示例](../../examples/custom-theme/README.md)。
