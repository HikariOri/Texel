# 10　主题参考与自定义实战

[手册目录](README.md) · [输出与离线资源](07-output-themes.md) · [Theme API v2](../spec/THEME_API_V2.md) · [主题规范](../spec/THEME_SPEC.md) · [实现文档](../design/THEME_IMPLEMENTATION.md)

## 先选使用方式

固定布局时，在 `texel.config.ts` 中写 `theme: 'github'` 即可。需要定制时，把选项放在主题模块中。

```ts
// themes/github.config.ts
import github from 'texel/themes/github';

export default github.configure({
  colorScheme: 'system',
  lineNumbers: true,
  cards: { count: 4 },
});
```

```ts
// texel.config.ts
import { defineConfig } from 'texel';
import github from './themes/github.config';

export default defineConfig({ theme: github });
```

- 固定布局只输出所选样式与共享规则。允许读者比较时使用 [defineThemeSet](../../examples/playground/themes/demo.ts)。点击顶栏调色板，按 Tab 移动、Enter 选择、Esc 收起。浏览器仅恢复白名单内的主题。
- [完整配置](12-configuration.md)列出顶层阅读开关和 GitHub 的选项。新主题作者请参阅 [Theme API v2](../spec/THEME_API_V2.md) 和[独立示例](../../examples/theme-paper/README.md)。
- 独立 `@texel/theme-*` 官方包导出 Theme API v2 绑定对象，可在项目中显式导入。当前源码仓库提供本地打包路径，见[打包说明](../design/THEME_IMPLEMENTATION.md)。注册表发布状态需要单独确认。

## 18 套布局怎么选

下表的 ID 可直接粘贴到 `theme`。时长是每套主题的基础值，按钮与文字反馈使用更短的时长。动效指在页首切换到这一布局和打开菜单的主效果。色片使用预设的浅色纸张、强调色和墨色。来源与归属见[实验站参考链接](../../examples/playground/README.md)。前九个同名项目有歧义，表中均为 Texel 独立设计。GitHub 参考 Primer 的信息层级，最后七套按对应 Hexo 项目的阅读方式实现。

| ID | 首页和文章结构 | 章节、学术内容与选用建议 | 动效 |
| --- | --- | --- | --- |
| `folio` | 现代瑞士极简出版风（画廊纯白/黑曜石深底、非对称刊头、发丝线专著画廊、可筛选文章目录与刊记、Books/Posts 离线筛选排序栏），支持 `folio.configure(...)`（强调色/行宽/字族/代码配色/行号/首页选项） | 书籍章节顶眉、博客双栏粘性滚动大纲与元数据栏、无左竖条现代数学环境板、Booktabs 三线表、无圆点代码块与三语 UI，适合数学讲义、科研专著与研究博客 | 180 ms 淡入 |
| `atlas` | 头条突出，次要文章双列，书架在侧 | 绿色节标题竖线与加宽的环境标签，宽屏文章目录在右。适合长篇专题 | 245 ms 横移 |
| `kami` | 圆形缩略图、粉色圆角与交替图文 | 标题有浅色笔画，引用末端圆角。适合图解与轻量笔记 | 275 ms 上浮，悬停略微倾转 |
| `codex` | 居中介绍，窄栏日期与标题索引 | 41rem 目标行宽，环境名斜体。适合连续短文和文本笔记 | 180 ms 淡入 |
| `bloom` | 图片网格，右侧独立文章目录 | 叶形节标与曲线引用边缘。适合图片多、需要持续定位的长文 | 320 ms 上浮 |
| `frost` | 左置书架，浅蓝模块和半透明面板 | 标签组细高光，阅读区轻阴影。适合示例、代码与文字并排 | 340 ms 短暂柔焦后清晰 |
| `riso` | 双色印刷、错位阴影和反排图文 | 标题叠印，标签组硬边错版。适合视觉实验和小刊物 | 145 ms 横向揭示，悬停错位 |
| `gazette` | 报头与双栏文章，黑白头图和衬线标题 | 双线分节，斜体表题，宽屏文章配图靠右。适合期刊和研究简报 | 195 ms 横向揭示 |
| `claude` | 暖纸色窄栏、轻边线、文件树 | 44rem 目标行宽，衬线标题和引文。适合推导与写作 | 265 ms 淡入 |
| `github` | 左侧作者资料、双列文章卡片、贡献动态，以及带离线筛选排序的 Repositories 风格 Books / Posts、Commits 时间轴 Archives、目录树 Categories、有序 Series、同步筛选 Tags 与 `about.md` 文档框 | 双栏 README 文档框 + `About` 资料栏与粘性滚动联动目录、GitHub 文件树章节导航、Primer 正文/Alerts/学术块与图谱卡片排版，窄屏单列，支持明暗切换 | 120 ms 淡入 |
| `source` | 原 GitHub 文件列表、章链接、右侧作者资料 | README 式标题细线与表格隔行底色，选中导航带暖色标识。适合技术文档 | 120 ms 淡入，行背景反馈 |
| `next` | 黑白站名栏，宽屏文章目录在左 | 居中节标题下方短线。适合分节明确的教程 | 220 ms 横向揭示 |
| `butterfly` | 大幅题图，作者侧栏，文章封面交替 | 亮蓝节标与浮层标签，宽屏文章目录在右。适合有丰富封面的博客 | 305 ms 上浮和投影 |
| `3-hexo` | 分类、标题或标签过滤、文章正文联动 | 侧栏式节标，表题左对齐。适合频繁检索与跨文章阅读 | 170 ms 横移 |
| `icarus` | 作者、文章流、书籍组件分栏 | 目录与表格分块，宽屏文章目录在右。适合并行维护多本书和文章 | 235 ms 轻抬卡片 |
| `fluid` | 宽页眉，正文面板上叠 | 流式大标题与轻分隔线。适合有题图的叙事长文 | 350 ms 柔焦淡入 |
| `cactus` | 等宽文本、紧凑索引、日期前置 | 提示符节标和等宽环境标签。适合开发日志 | 115 ms 短横移 |
| `material` | 分块页头、通栏媒体卡片、高对比操作 | 标签面板分层阴影和强调色指示条。适合含交互与媒体的教程 | 260 ms 上浮，阴影随之加深 |

首页根据内容生成。只有书籍时无需补写文章，只有博客时无需建立空书。需要看到封面差异时提供 `site.banner` 和作品封面。作者信息来自 `site.profile`。文章目录需要文章含可索引标题。3-hexo 的筛选基于博客标题、分类及标签。窄屏会收起部分辅助信息。

## 用同一个例子对比

在已构建 Rust 引擎的仓库根目录运行 `pnpm playground`，打开终端给出的本地地址。只需要发布目录时运行 `pnpm playground:build`。

1. 进入“语法对照”，按 Markdown 或扩展类别筛选。进入例子后对照同一节的原文与渲染结果。顶层 `exampleBook` 指向专门的样例书 slug，本仓库使用 `syntax`。
2. 打开 `books/syntax/chapters/ch-callouts.html#fold-open`，切换 GitHub、Gazette、Frost，检查同一条提示的边框、行宽和折叠状态。滚动后换主题会尽量维持当前小节的位置。
3. 在数学环境、引用、表格和图组分类中比较编号、表题、公式溢出和预览。用 Notebook 章节核对代码与已保存输出。表格样式与代码高亮配色由各主题自身决定（如 GitHub 采用 Primer 网格表与 `github-light`/`github-dark` 配色，学术主题默认三线表）。
4. 进入文章 `blog/waves/index.html`，选中第二个标签，再切换 3-hexo 检查筛选栏。开启 `graph: { enabled: true }` 后可切到图谱检查深色下的节点和连线。
5. 用系统的“减少动态效果”重新执行操作。此时不要求动画，所有入口、键盘选择和锚点仍应可用。

## 写一个可复用的自定义主题（Theme API v2）

[潮汐手记](../../examples/custom-theme/README.md) 是完整的 Theme API v2 `layout` 主题项目。先在仓库根目录执行以下命令。

```sh
pnpm --filter texel build
node packages/texel/dist/cli.js build --project examples/custom-theme
node packages/texel/dist/cli.js preview --project examples/custom-theme --port 4174
```

打开首页后查看第一章，核对绿色提示块、观测记录标题、三线表与公式。下面是从该项目抽出的最小写法（需同目录提供 `theme.css`）：

```ts
// theme.ts
import { h } from 'texel';
import { defineTheme } from 'texel/theme';

export default defineTheme({
  apiVersion: 2,
  kind: 'layout',
  id: 'soundings',
  displayName: 'Soundings',
  stylesheet: new URL('./theme.css', import.meta.url),
  schema: { '~standard': { version: 1, vendor: 'soundings', validate: () => ({ value: {} }) } },
  render: () => ({
    colorScheme: 'light',
    tokens: { accent: '#00695c' },
    darkTokens: { accent: '#76e3c1' },
    slots: {
      home: ({ children, site }) => h('div', null,
        h('p', null, site.description), children),
    },
    components: {
      callout: ({ block, children }) =>
        h('div', { 'data-observation': block.callout_kind }, children),
      table: ({ children }) => h('div', null, h('small', null, '观测记录'), children),
    },
  }),
});
```

```ts
// texel.config.ts
import { defineConfig } from 'texel';
import theme from './theme';
export default defineConfig({ theme });
```

`children` 保留原有交互。若自行重写块，请参照[组件契约](../spec/THEME_SPEC.md)检查编号、锚点与可访问性。`theme.ts` 属于构建时代码，只导入可信模块。

## 常见问题

| 现象 | 检查方法 |
| --- | --- |
| 刷新后显示上次选的布局 | 使用 `defineThemeSet` 时会读取同源 `texel-preset`。固定模式忽略此值，明暗与字体仍有独立偏好。 |
| 自定义主题没有出现在选择器里 | 仅 `kind: 'skin'` 主题支持放进 `defineThemeSet` 切换器；`kind: 'layout'` 主题固定整站使用。 |
| 改了布局包 CSS 没变化 | 使用短 ID 时重新构建 `texel`，再构建站点。若项目直接导入 `@texel/theme-*` 或本地 v2 主题，核对 `stylesheet` 指向的实际文件。 |
| 深色对比不足 | 检查根节点 `data-theme`、`darkTokens`、组件自有色以及浏览器计算样式。 |
| 没有整页动画 | 滚动后只过渡局部颜色。系统减少动态效果、隐藏页面、浏览器不支持视图过渡时直接切换。 |
| 配置报 E0002 | 核对是否误用了已移除的旧版 `reader` 包装层或 v1 `theme: { preset, ... }` 普通对象，或检查 `defineTheme` 的 schema/stylesheet 校验错误。 |

### GitHub 贡献动态

首页按公开文章和书籍的 `date`、`updated` 统计创建和最近一次更新，同一作品同一天只计一次。默认显示之前 52 个完整周和本周截至今天（UTC）的活动，标题为 **… contributions in the last year**。选择往年可查看完整自然年。手机上可横向滚动日历。点击 **Learn how we count contributions** 查看日期范围和色阶含义。

热力图下方的 **Contribution activity** 按月列出创建和更新的文章与书籍数量。向上箭头表示创建，铅笔表示更新。点击分组标题可收起或展开明细。每条记录可直达作品。桌面端的色点旁显示文章一级分类或书籍首个标签，窄屏上只保留作品和日期。详见[统计规则](12-configuration.md)。

- 点击右侧年份，包括已高亮的当年，标题会变成 **… contributions in 2026** 这样的年度统计，热力图覆盖整个自然年。活动列表从当年当前月或往年 12 月开始。点击 **Show more activity** 逐月向前查看，包括没有活动的月份。
- 点击任意日期，列表先显示当天的活动。选中格保留原色，其他格子变淡。键盘可用上下键移动一天、左右键移动一周，按 Enter 或空格选择。
- 选中 5 月 2 日后，点击 **Show more activity** 会在当天记录下方追加 4 月，再点一次追加 3 月。再次点击同一格即可取消筛选，回到该年份的初始月度列表。也可以点击 **Clear filter** 或重选年份。

### GitHub 界面语言

首页作者栏依次显示姓名（`site.profile.name`）、账号（GitHub 主题的 `profile.username`）和个人简介（`site.profile.bio`）。未配置账号时使用站点名，和姓名相同时只显示一次。简介使用正文颜色和 16px 字号，手机上显示在头像下方。公司、时区、网站和社交账号的设置见[个人资料配置](12-configuration.md#github-个人资料)。

GitHub 主题的内置导航、搜索、主题菜单、贡献动态和图谱控件使用英文。首页入口叫 Overview，文章入口叫 Posts。你填写的个人信息、自定义导航和文章继续显示原文，无需修改站点语言。页脚单独读取 `site.footer`。切回 Source 等主题后，界面恢复站点或作品语言。

在首页向下滚动时，顶栏、头像和文章列表一起移出屏幕，滚回页首就能看到导航。浏览器标签页会标出当前页面。例如，Playground 首页显示 `HikariOri (Yao J.)`，书架显示 `Your Books`，打开书籍后显示 `HikariOri/algebra: 线性代数`，打开章节后显示 `矩阵 · HikariOri/algebra`。

左上角的菜单可展开导航，按 Esc 关闭。顶栏下划线标记当前标签，滚动时不显示阅读进度条。窄屏上也能左右滑动标签栏，进入页面后会自动显示当前标签。如果在 `site.profile.social` 中设置了带网址的 `github` 图标链接，桌面顶栏会显示通往该主页的 GitHub 标志。

首页前两篇文章只展示标题和元数据，其余卡片保留摘要。将鼠标移到标题上，或按 Tab 聚焦文章链接，可在上方查看完整标题。平板和桌面使用双列卡片。手机上，作者资料移到单列文章上方，社交链接和二维码收为图标，省略站点总字数和总阅读时长。发文日期按月分组。文献定位中的页码和章号保留作品语言。

GitHub 主题采用 Primer 的正文排版与明暗配色，导航使用 Octicons。顶栏没有字体切换按钮。界面、正文和图谱标签使用 GitHub 的无衬线字体栈，代码使用等宽字体栈。切回其他主题时，之前保存的字体偏好仍然有效。开发者可查看[依赖版本和样式生成方法](../design/GITHUB_THEME.md)。

简体中文页面会在通用无衬线字体之前尝试本机的 Noto Sans SC。没有安装时，浏览器自动选择可用字体，不同设备上的字形可能略有差异。
