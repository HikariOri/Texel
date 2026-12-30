# 编译器与构建管线规范（Texel v2）

> 权威依据：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md)  
> 本规范定义 Texel v2 的两段式编译与 SSG 架构、CLI 命令协议以及 npm 多平台分发机制。

---

## 1. 两段式总管线

Texel v2 将构建明确拆为 **Stage 1（Rust 纯数据编译引擎 `texel-engine`）** 与 **Stage 2（Node.js CLI + React 19 SSG 渲染层 `texel`）**：

```mermaid
flowchart LR
  subgraph S1["Stage 1: Rust 纯数据引擎 (texel-engine)"]
    A["blogs/ · books/ · about/"] --> B["内容发现与 Frontmatter 校验"]
    B --> C["Markdown / ipynb 解析 (AST)"]
    C --> D["语义降级 · 编号 · 引用 · CSL · 图谱"]
    D --> E["JSON IR + Graph + Search + 净化资产"]
  end
  subgraph S2["Stage 2: Node.js CLI & React SSG (texel)"]
    F["texel.config.ts"] --> G["前端 i18n · 主题配置 · Shiki · KaTeX/MathJax"]
    E --> G
    G --> H["React 19 SSG 静态 HTML + Vite 8 交互岛"]
    H --> I["dist/ 静态站点 或 texel dev HMR"]
  end
```

### Stage 1：Rust 纯数据编译引擎（`texel-engine`）

| Phase | 输入 → 输出 | 核心不变量 |
| --- | --- | --- |
| `discover` | `blogs/`、`books/`、`about` → 有序项目树 | 校验 `parts`/`chapters` 互斥、单文件章约束、路径越界与符号链接拒绝 |
| `prepare` | `.md` / `.ipynb` → 预处理源与媒体资产 | 未授权 Notebook 不执行；MIME HTML/SVG 强制净化；资产写入内容哈希 |
| `parse` | 源文本 → AST + YAML Frontmatter | 保留原始 UTF-8 字节 span；校验博客与书/Part/章的 `#` 与 Frontmatter `title` 一致性（`E0105`） |
| `lower` | AST → 语义 IR | 校验自定义块/Callout/图组/视频/表格属性；样式属性作为 `meta.attrs` 纯元数据透传 |
| `collect` | IR → 全局与作品符号表 | 显式 ID 唯一（`E0202`） |
| `number` | IR + 编号配置 → 确定性编号 | 按作品、Part、章、节顺序稳定分配编号 |
| `resolve` | 符号表 + `.bib` → 解析引用、反链与结构化 CSL 文献 | 严格模式下无悬空引用（`E0201`）与缺失文献（`E0401`）；未选中作品可降级为 `preview_only`；支持对比 `.texel/cache/symbol-history.json` 识别改名（`unresolved_reference_renamed` + `symbol_renamed_here`）与删除（`unresolved_reference_removed`）（[ADR 0110](../adr/0110-compiler-history-diff-and-modes.md)） |
| `graph` | 引用 + 显式关系 → `graph.json` | 校验端点有效；检测 `depends_on` 依赖环（`W0601`） |
| `emit` | Resolved 数据 → `.texel/ir/*.json` + 资产 | 编译期校验并展开 `math.macros`（无参与 `#1`..`#9` 带参宏，非法配置报 `E0002`，展开错误报 `E0107`）；支持 `strict` / `loose` 编译模式（宽松模式将可恢复写作错误降级为 `warning` 并输出无断链回退节点，安全/路径/配置/语法/资产硬错误永不降级）；原子替换；零 HTML/CSS/JS；任意 `error` 阻断发布 |

### Stage 2：Node.js CLI 与 React 19 SSG（`texel`）

1. **读取配置**：加载项目根 `texel.config.ts`（支持 TS/ESM，经 `jiti` / Vite 原生加载），校验全部字段。
2. **调用引擎**：按当前平台定位 `@texel/engine-<os>-<arch>` 中的 `texel-engine` 可执行文件，通过 `stdin` 传递编译配置 JSON，接收退出码与 `.texel/ir/` 产物。
3. **诊断本地化**：读取 `diagnostics.json`，按前端 i18n 字典格式化并输出带行列源码片段的彩色终端报错（或 `--json` 机器可读输出）。
4. **代码高亮与公式处理**：
   - 使用 `shiki` 在构建期完成代码块语法高亮（零客户端高亮 JS，自动输出亮/暗双主题 token）。
   - 使用通过 `pnpm` 引入的本地 `katex` 或 `mathjax`：
     - 通过 math.renderer 选择 KaTeX 或 MathJax。项目 `math.macros` 已在 Stage 1 由 `texel-engine` 编译期展开为标准 TeX（[ADR 0109](../adr/0109-compile-time-math-macros.md)），前端不再注入全局宏字典。浏览器从站点本地加载脚本和字体，无需 CDN。MathJax 公式可右键选择 Copy to Clipboard → TeX Commands。KaTeX 使用选中复制，按 Ctrl+C 或 ⌘C。禁用 JavaScript 时显示 TeX 源码。
     - 交互媒体只在读者激活后创建 iframe。SSG 按页面声明精确的 frame-src 来源，不预取第三方资源。
5. **React 19 SSG 与交互岛打包**：
   - 将逻辑页 ID 映射为最终静态路由（首页、书架、书首页、Part 页、章页、博客列表、文章页、归档、标签、关于、知识图谱），用 React 19 预渲染静态 HTML。
   - 使用 Vite 8 打包交互岛（搜索命令面板、悬停预览、灯箱、知识图谱 Canvas、主题/字体切换、回顶进度条）与 Tailwind CSS v4 样式。
6. **原子发布与链接自检**：写入临时 staging 目录，校验全部站内相对链接、锚点与资产存在后原子切换至 `site.output`；失败时保留上次成功输出。

---

## 2. Rust ↔ Node 引擎调用协议

`texel-engine` 是一个无状态、纯 CLI 的底层二进制，不对终端用户直接暴露，仅由 Node 主包调用：

```bash
texel-engine compile --project <PATH> --out-ir <DIR> --config-stdin [--strict | --loose]
texel-engine check   --project <PATH> --config-stdin [--strict | --loose]
texel-engine format  --project <PATH> --file <REL_PATH> [--check | --write]
texel-engine trust   --project <PATH> <REL_NOTEBOOK_PATH>
```

- **退出码**：`0` 成功（可含 warning）；`1` 文档/语义/执行错误；`2` CLI 参数/配置/系统错误；`130` 取消。
- **确定性与并发**：支持并行解析各章文件，编号与输出按固定顺序归并；缓存（含符号历史快照 `.texel/cache/symbol-history.json`）存放在 `.texel/cache/`，可随时删除重建且全量/增量输出逐字节一致；历史快照仅丰富诊断提示，绝不改变 IR 产物。

---

## 3. 面向用户的 npm / pnpm 命令（对外唯一入口）

对外暴露给用户的全部操作统一通过 **npm / pnpm 命令** 完成（支持 `pnpm create texel` / `npm create texel`、`pnpm texel ...` / `npx texel ...` 以及项目 `package.json` 中的 `scripts`）；`texel-engine` 仅作为内部子进程由 Node CLI 调用，不向外部用户直接暴露。

### 3.1 项目初始化与脚手架

```bash
# 使用 pnpm / npm 官方 create 命令一键创建项目
pnpm create texel my-site
# 或
npm create texel my-site
```

生成的项目自带标准 `package.json` 脚本，日常开发可直接运行 `pnpm dev` / `npm run dev`、`pnpm build` / `npm run build` 等：

```json
{
  "scripts": {
    "dev": "texel dev",
    "build": "texel build",
    "preview": "texel preview",
    "check": "texel check",
    "new:book": "texel new book",
    "new:blog": "texel new blog"
  }
}
```

### 3.2 全部 `texel` 子命令（经 `pnpm texel <cmd>` / `npx texel <cmd>` 调用）

| 命令 | 说明 |
| --- | --- |
| `pnpm create texel [dir]` / `texel init [dir]` | 初始化新项目模板（`package.json`、`texel.config.ts`、示例书/博客与 `about/index.md`） |
| `texel new book <slug> [--parts] [--title "..."]` | 创建书籍 `books/<slug>/index.md`（默认无 Part 声明 `chapters`；带 `--parts` 时初始化首个 Part 目录）与 `assets/` |
| `texel new part <book>/<part> [--title "..."]` | 在指定书籍下创建 `books/<book>/<part>/index.md` 并追加到书入口 `parts` 列表 |
| `texel new chapter <book>[/<part>]/<name> [--notebook] [--title "..."]` | 创建原子单章（`*.md` 或 `--notebook` 生成 `*.ipynb`，自动写 `#` 章标题）并追加到对应 `chapters` 列表 |
| `texel new blog <slug> [--title "..."]` | 创建博客 `blogs/<slug>/index.md`（自动生成一致的 YAML Frontmatter `title` 与正文 `#` 一级标题） |
| `texel dev` | 启动本地 Vite HMR 开发服务器，监听 Markdown 与配置变更并实时增量预览 |
| `texel build` | 执行 Rust 编译 + React SSG 构建，产出纯静态站点到 `site.output` |
| `texel preview` | 本地回环静态预览 `site.output`（支持视频 Range 分段读取） |
| `texel check` | 仅校验结构、语法、引用与文献，不写入发布目录 |
| `texel graph` | 查询或导出知识图谱与反链 JSON |
| `texel format <file>` | 中英文与数学排版自动格式化（预览 / `--check` / `--write`） |
| `texel trust <notebook>` | 显式授权受信任的 `.ipynb` 文件用于 `--execute` |

常用选项：`--project <PATH>`、`--strict` / `--loose`（`build`/`check`/`dev` 互斥覆盖 `compiler.mode`）、`-j, --jobs <N>`（`build`/`check` 并发工作线程数，`1` 为强制串行，默认自动封顶）、`--execute`、`--no-cache`、`--json`、`--locale <LOCALE>`、`--dry-run`（用于 `new` 系列创作命令）。

> **确定性并发不变量（ADR 0052）**：Rust 引擎对所有 `.md` 单章/博客及 `.ipynb` 采用「串行发现 → 受限并发编译 → 按原声明顺序确定性归并」模式；同一 `.ipynb` 内所有单元格保持单内核顺序执行，不同 `.ipynb` 在 `--execute` 下受 `notebook.maxConcurrency` 并发限流。任意 `--jobs` 值产出字节级一致的 IR v3 与 `dist/`。

---

## 4. npm 多平台分发规范

Texel v2 采用 **`optionalDependencies` 平台原生二进制包** 方案（与 esbuild、Biome、Tailwind CSS v4 一致），确保 `pnpm create texel`、`pnpm add -D texel` 或 `npx texel build` 开箱即用、无需 `postinstall` 脚本联网下载：

| npm 包名 | `os` / `cpu` | 包含内容 |
| --- | --- | --- |
| `create-texel` | 跨平台 | 轻量项目初始化脚手架，支持 `pnpm create texel` / `npm create texel` |
| `@texel/theme-<id>` | 跨平台 | 独立布局、类型声明和 CSS。主包内置同一份样式，默认采用 GitHub。 |
| `texel` | 跨平台 | 主 CLI 包（暴露 `texel` 命令）、React 19 SSG 引擎、默认主题、前端依赖（`vite`、`react`、`tailwindcss`、`katex`、`mathjax`、`shiki` 等） |
| `@texel/engine-win32-x64` | `win32` / `x64` | `bin/texel-engine.exe` + 许可与第三方声明 |
| `@texel/engine-darwin-arm64` | `darwin` / `arm64` | `bin/texel-engine` |
| `@texel/engine-darwin-x64` | `darwin` / `x64` | `bin/texel-engine` |
| `@texel/engine-linux-x64-gnu` | `linux` / `x64` (`glibc`) | `bin/texel-engine` |
| `@texel/engine-linux-arm64-gnu` | `linux` / `arm64` (`glibc`) | `bin/texel-engine` |

统一发布遵循 [ADR 0066](../adr/0066-npm-theme-release.md)。引擎、CLI、脚手架和官方主题包的 npm 版本必须一致。发布流程校验完整包集、SHA-256、包内元数据和标签。详见[发布手册](../manual/11-release.md)。

引擎解析优先级如下。
1. 环境变量 `TEXEL_ENGINE_BIN`（本地开发或自定义源码构建时覆盖）；
2. 已安装的对应平台 `@texel/engine-<platform>-<arch>` 包内二进制；
3. 找不到时输出清晰的跨平台安装诊断（含当前 `process.platform` / `process.arch`）。

## 官网部署

按 [ADR 0068](../adr/0068-pages-playground.md)，官网和 Playground 独立编译。Pages 产物根目录为官网，`playground/` 为实验站。公开链接使用各自的站点源与部署子路径。联合构建仅用于本仓库的 Pages 发布，不改变普通项目的编译输出。

## 博客索引与发布

索引按可见作品生成。博客列表先置顶，再按发布日期降序、ID 升序，归档不置顶。分类父节点包含每篇后代文章一次。系列先按显式序号升序，未编号文章随后按发布日期升序，无日期最后，以 ID 升序破同序。分类与系列分别输出 categories/index.html、series/index.html，仅非空时发布。详情路由见 [ADR 0054](../adr/0054-blog-metadata-and-profile.md)。

## 交互式命令选择（ADR 0058）

`texel tui` 仅当 stdin 和 stderr 均为 TTY 时显示菜单，否则向 stderr 提示并返回 2。菜单语言由 --locale 或环境决定。会话使用 --project 指定的目录，初始化成功后切换至目标目录。首页只统计含 index.md 的书籍和博客目录，按 slug 排序列出书籍，读取清单确定章节创建目标，不执行配置或跟随符号链接。分卷候选按书籍清单顺序排列，仍可手动输入。每次操作结束（包括失败）后刷新首页，服务启动后 Enter 或 Esc 关闭服务并返回。首页 q 或 Esc 返回 0，交互读键时 Ctrl+C 返回 130。退出时恢复终端。脚本需要逐命令退出码时使用独立子命令。

构建时仅 TUI 向 stderr 报告编译、准备资源、渲染和切换输出四个阶段的开始时间（相对耗时）。初始化、建书、建章复用脚手架，初始化语言取菜单语言（不支持时用英语）。目录名和章节名使用 slug，分卷章节的父级为 book/part。向导先预演并显示文件计划，输入 y 确认才写入，回车默认取消，/q 随时取消。不启用 force 或 Notebook 执行。

首页 1–9 依次为 check、dev、build、preview、init、book、chapter、part、blog。↑ ↓ 或 k j 循环选择，? 切换帮助。/ 进入搜索，按原编号、命令名和译名过滤，Enter 执行对应操作，Esc 清空并退出搜索。宽屏分栏，窄屏使用可滚动单列。分卷候选限声明 parts 的书籍。分卷与博客沿用 new part 和 new blog 的校验与预演，拒绝覆盖已存在的创建目标。

## M45 交互终端

`texel tui` 仅在 stdin 和 stderr 都是终端时挂载 Ink，退出恢复输入模式。保留数字 1–9。第十项 tree 可用方向键或 /tree 选择。书与博客按 slug 排序，分卷、章节、附录依清单排序。缺失或链接目标不可用于创建，未注册分卷不进入候选。

检查结果支持全部、错误、警告三种视图，显示已有相对位置、字节范围或行列和关联诊断。构建以单调时钟计算各阶段耗时，成功后显示页面和清单资源数。Ctrl+C 在阶段边界取消，已开始的发布完成切换或回滚。普通命令与 JSON 协议不变。
