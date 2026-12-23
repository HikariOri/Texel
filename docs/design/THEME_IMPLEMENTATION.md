# Texel 主题系统实现与维护

[ADR 0064](../adr/0064-theme-api.md) · [规范](../spec/THEME_SPEC.md) · [主题参考](../manual/10-theme-reference.md) · [验收记录](../milestones/m37/PRESETS.md)

GitHub 主题的参考源码、首页实测尺寸和文章排版验收方法见 [GitHub 与 Primer 设计对照](GITHUB_THEME.md)。

## Theme API v2

[规范](../spec/THEME_API_V2.md) · [使用手册](../manual/12-configuration.md) · [第三方 npm 示例](../../examples/theme-paper/README.md)

Node 端的 theme-api.ts 提供类型和工厂，theme-binding.ts 绑定跨模块选择，theme-resolver.ts 按实例校验。themes/github.ts 导出 GitHub 选项，themes/github/options.ts 维护校验和缺省值，themes/github/ 包含卡片、配色、活动区、抽屉导航、仓库风格作品列表（works-list.tsx）与阅读界面框架（reading-chrome.tsx），浏览器端 github-list.ts 驱动列表页离线筛选与排序。ssg/theme-runtime.ts 在复制资源时用 PostCSS 校验并重写相对 URL，在每条路由渲染前生成页面上下文。共享阅读配置从 config.reader 获取。旧版入口、独立样式包和插槽沿用下文的 v1 契约。

## 构建数据流

```text
packages/theme-*/theme.css → index.js → build-client.mjs → texel/dist/themes
texel.config.ts → loadConfig → validateAndNormalizeConfig
    ├─ extractEngineConfig → texel-engine compile → SiteIr v3 + 净化资源
    └─ renderSiteFromIr
        ├─ 共享 CSS + 已选布局 → assets/presets.css
        ├─ 站点 CSS → assets/custom-theme.css
        └─ PageShell → 插槽和块组件 → 静态 HTML + 根节点变量
浏览器 theme.js → 读取偏好 → 选择 CSS → tx-theme-change
```

主题在构建机器上执行。Rust 只处理内容、解析规则和净化，站点读取离线资产即可运行。选中布局后不发起动态导入，不重新请求 HTML，不重新挂载正文。保持 IR、模块顺序、资源内容和配置不变时，产物应可按字节比较。

## 代码地图

| 路径 | 修改时检查 |
| --- | --- |
| [types.ts](../../packages/texel/src/types.ts) | `themePresets` 同时决定合法 ID、菜单顺序和打包次序。`ThemeConfig` 是用户输入，`ResolvedTexelConfig` 是规范化结果。 |
| [theme.ts](../../packages/texel/src/theme.ts) · [index.ts](../../packages/texel/src/index.ts) | 版本、类型、校验、React `h` 与 npm 导出。`Record<BlockIrV3['kind'],true>` 使新增块时必须同步校验键。 |
| [config.ts](../../packages/texel/src/config.ts) | jiti 读取可信配置，禁用配置模块缓存。`texel` 别名解析到 CLI 自身入口。提取引擎参数时按字段选择。 |
| [build-client.mjs](../../packages/texel/scripts/build-client.mjs) | tsc 完成后构建 Vite 浏览器包，复制共享资源，校验主题包版本和身份，将 18 份 CSS 带入主包。 |
| [build.ts](../../packages/texel/src/ssg/build.ts) | 按模式生成 CSS，使用函数形式替换共享样式标记，避免 CSS 中的美元符号被解释为替换模式。资源与页面一起在暂存目录原子提交。 |
| [pages.tsx](../../packages/texel/src/ssg/pages.tsx) · [presets.tsx](../../packages/texel/src/ssg/presets.tsx) | PageShell 分派插槽，Journal 生成首页，PostBrowser 提供 3-hexo 的分类和文章栏，选择器采用原生 dialog。 |
| [blocks.tsx](../../packages/texel/src/ssg/blocks.tsx) | RenderBlock 依据 kind 查找组件，DefaultBlock 渲染原子树。父级 RenderBlocks 负责折叠分组和语义关系。 |
| [tokens.css](../../packages/texel/client/src/styles/tokens.css) · [presets.css](../../packages/texel/client/static/presets.css) | 基础三层变量、共享布局、响应式和动效。每个包的 theme.css 负责专有规则。 |
| [theme-init.ts](../../packages/texel/client/src/theme-init.ts) | 首屏偏好、选择器键盘焦点、阅读位置和用户触发的视图过渡。 |
| [dev.ts](../../packages/texel/src/server/dev.ts) | 根配置、`theme.ts` 及 `theme/` 中的 TS、JS、CSS 变更可走样式重建。引擎配置变化或 IR 缺失时回退完整构建。 |
| [package-npm.mjs](../../scripts/package-npm.mjs) | 打包主包、脚手架和独立主题，输出 tarball 与 SHA-256 文件。 |

## 样式组合

| 站点配置 | 加载方式 |
| --- | --- |
| 省略主题或仅设置变量 | 解析为 `github`。`theme.css` 提供所有布局共用的组件样式，`presets.css` 提供共享布局和 GitHub 规则。 |
| `preset: 'github'` | `presets.css` 包含共享规则和 GitHub 包。根节点没有可切换列表。 |
| `switcher: true` | `presets.css` 按注册顺序合并 18 个布局。无保存偏好时使用显式 `preset` 或 GitHub。 |
| `theme: importedTheme` | `presetCss` 替换对应的内置文件。需要扩展时通过 `css` 和 `tokens` 叠加，避免复制基础规则。 |

预设共用 `.tx-journal` 的 `lead`、`posts`、`shelf`、`author`、`topics` 网格区。3-hexo 还使用 `browser`。书籍站可能没有文章、作者或横幅，列表也可能没有封面。为缺失区域保留合理的单列布局。宽屏独立目录设置在文章级，书籍保留章树和小节目录。嵌套 CSS 的作用域包含菜单色片，因此布局规则需要约束后代，根级配置须限定 `:root`。

变量以 `:root[data-font][data-texel-theme]` 输出。深色追加 `[data-theme=dark]`，用源码次序和选择器精度覆盖预设。`--ink`、`--paper`、`--dye`、`--night`、`--light` 属于包内部调色值，面向站点的稳定入口为 `--tx-*`。深色值要检查表头、标签、公式、图谱、提示和代码背景。

## 扩展渲染

PageShell 先构造正文子树，再用 home、post、chapter 或 graph 中的一个包装。layout 拿到组装结果。footer 单独接收站点页脚。3-hexo 的文章浏览栏、顶栏、资源与客户端入口保留在外壳。自定义正文布局应保留唯一 main，避免嵌套 main，避免用带 transform 的包装层改变 fixed 或 sticky 元素定位。

块组件得到当前分支的 IR。保留 `children` 可以同时保留二次渲染时所需的数学标记、引用预览目标、折叠方式、表格滚动容器和代码复制按钮。重写含子块的元素时用 `renderBlocks(block.body)` 复用下游分派，行内节点用 `renderInlines`。不要把当前块重新传给自己的渲染器。脚注定义默认输出空节点，页末脚注列表另行汇总。章节小节标题来自章节结构，不一定经过 heading 分支。

UI 语言由当前渲染上下文传入。不要假设站点只有默认语言。站内 URL 使用 `href`，不要从磁盘路径拼接。构建期间不能访问 DOM、设置随机数、读当前时间生成可见 ID 或对 IR 原地排序。

## 动效与状态

- `theme.js` 先读 `texel-preset` 并核对 `data-presets`。`texel-theme`、`texel-font`、侧栏状态独立保存。存储不可用时继续使用当前页面状态。
- 选择器打开时定位已选项，使用 `preventScroll` 将滚动限制在对话框。选择后关闭对话框，更新属性、持久化值、同步按钮并广播 `tx-theme-change`。
- 页首优先调用 `startViewTransition`，新视图读取目标预设的动画名。连续选择会跳过上一次过渡。正文滚动后保留第一个可见小节或文章内容的纵坐标，对重新排版的差量即时补偿。此时仅对局部颜色做过渡，避免快照改变粘性顶栏的焦点位置。
- 基础时长由各包设置，快速反馈取基础值的 70%，上限 170 ms。只在支持悬停的设备上启用抬升、倾转。折叠动画通过 `::details-content` 与 `interpolate-size` 渐进增强。系统减少动态效果时跳过快照，保留原生状态变化。
- 主题包只提供 CSS。自定义交互岛、远程脚本、运行时插件加载与自动执行 Notebook 均不在接口范围内。配置与包具备 Node 进程权限。CSS 检查仅用于发现明显误用，仍需审阅作者代码并遵守现有 CSP。

## 增加一套布局

1. 在 [浏览器验收](../../tests/m37/themes.spec.js) 写下新布局的预期，补充 [预设覆盖](../../tests/m37/presets.spec.js) 的 ID、数量和比较用例。先观察失败。
2. 参照 [GitHub 包](../../packages/theme-github) 建立新目录。同步包名、版本、类型字面量、默认导出、许可证与使用说明。读取同目录 CSS，避免依赖工作目录。导出 `./theme.css` 便于审阅。
3. 在 `themePresets` 注册 ID。选择器以 `next` 作为 Hexo 分组起点，新增时检查分组。不要把未验证的 ID 直接拼成文件路径。
4. 配齐明暗调色、阅读组件、桌面与窄屏规则、动效参数和减少动态效果下的行为。独有规则使用 `[data-preset=…]` 作用域。共享样式只能放在预设公共文件。
5. 更新锁文件、参考表、规范与验收记录。重新构建 texel，让主包收录新 CSS。使用固定项目和切换模式各验一次。

## 本地验证与打包

先按根目录 README 设置 pnpm、Rust 引擎和工作区依赖。测试读取编译后入口，源码修改后先构建。

```sh
pnpm --filter texel typecheck
pnpm playground:build
node packages/texel/dist/cli.js build --project examples/custom-theme
pnpm --filter texel test:build
pnpm --filter texel test
pnpm test --reporter=list
pnpm --filter create-texel build
node scripts/package-npm.mjs --js-only --out-dir target/theme-packs
```

`--js-only` 生成主包、脚手架和布局包，不生成平台引擎。安装本地产物时指定实际文件名。以下以当前版本为例，在已有 Texel 站点中运行，调整相对路径指向仓库。

```sh
pnpm add ./target/theme-packs/texel-theme-github-0.2.0-alpha.0.tgz
```

```ts
import { defineConfig } from 'texel';
import github from '@texel/theme-github';

export default defineConfig({
  theme: { ...github, tokens: { accent: '#075bb0' }, darkTokens: { accent: '#7abaff' } },
});
```

本地打包不发布。检查 tarball 包含 `index.js`、`index.d.ts`、`theme.css`、`package.json`、README、LICENSE。主包必须包含 `dist/themes` 和 `dist/assets/presets.css`。固定构建的 `assets/presets.css` 中只能查到一个具体 ID。切换构建必须能在离线环境选择所有 ID。重建后比较输出目录内相对路径、文件数和文件摘要。

完整包集的版本校验、工作流演练、发布和重试见[发布手册](../manual/11-release.md)。

开发前可参阅[前端主题技能迁移指南](THEME_SKILLS.md)，其中包含安装版本、可复用的 AGENTS.md 约定和浏览器验收清单。
