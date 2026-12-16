# ADR 0050　Texel v2 架构：纯数据 Rust 编译引擎 + Node.js/React SSG + Markdown 组织 + npm 多平台分发

状态：已采纳（2026-12-16）  
阶段归属：Texel v2（M35 起）

## 背景

在 v1（M0–M34）阶段，Texel 采用“Rust 单二进制直接拼装 HTML + `texel.toml`/`book.toml` 配置 + `crates/render-html` 嵌入静态资源”的架构，虽然验证了数学语义解析、编号、交叉引用、CSL 文献、Notebook 安全执行与知识图谱，但暴露出以下根本性瓶颈：

1. **关注点混杂导致 UI 与主题迭代极慢**：HTML 骨架、CSS class、i18n 文案、表格样式配置和图谱页面壳层分散在 Rust 与前端两处，改一处布局要同时改 `crates/render-html`、缓存 schema 与前端样式，难以发挥现代 React/Tailwind/Vite 生态优势。
2. **配置与目录双重维护负担重**：`texel.toml` + `book.toml` + `blog.toml` 与 Markdown 正文分离，又同时存在 TOML 清单编排与 `\include` 编排两套路线，容易引发心智负担与标题层级歧义。
3. **前端生态受限于单二进制嵌入体积**：此前为控制 Rust 单二进制体积不得不将 KaTeX/MathJax 运行时放回 CDN（ADR 0016），无法像现代 Node.js 文档工具链一样直接用 `pnpm` 引入 `katex`、`mathjax`、`shiki` 与 React 主题组件并支持本地离线构建和 Vite HMR 热更新。

## 架构决策

Texel v2 正式转型为**“纯数据 Rust 编译器内核 + Node.js/React SSG 渲染前端 + npm 多平台分发”**的双层架构：

### 1. Rust 彻底剥离 HTML，转型为纯数据编译引擎（`texel-engine`）
- **移除 `crates/render-html`**，Rust 工作区收敛为纯编译器内核：`texel-core`、`texel-parser`、`texel-compiler`、`texel-engine`（超薄原生可执行文件，供 Node.js 调用）。
- Rust 负责且仅负责文档编译与语义计算：
  - 项目内容发现（扫描 `blogs/`、`books/`、`about`）、YAML Frontmatter 解析与结构校验；
  - Markdown + 数学环境 + Callout + 表格 + 图/图组/视频 + 脚注 + 交叉引用 + 关系属性解析；
  - 跨作品/跨文件编号、符号表、引用解析与反向链接；
  - BibTeX / CSL 文献格式化（`hayagriva`，输出结构化行内片段而非 HTML）；
  - 可选受信任 Jupyter Notebook 执行与强制 HTML/SVG 安全净化；
  - 知识图谱计算（节点、边、反链、分组与依赖环检查）；
  - 增量解析缓存与内容哈希静态资源收集（`assets/<sha256>.<ext>`）。
- Rust **不再包含任何 HTML 模板、CSS 样式、前端 JS 脚本或 UI i18n 文案**，只输出版本化、确定性、稳定排序的 JSON 数据（`site-ir.json`、`graph.json`、`search.json`、`diagnostics.json`、`assets-manifest.json`）。

### 2. Node.js + React 19 SSG 负责全部页面渲染、样式与交互
- 采用 **SSG（静态站点生成）**：构建期由 Node.js CLI 调用 `texel-engine` 获取编译产物，使用 React 19 + Vite 8 + Tailwind CSS v4 将全部页面预渲染为静态 HTML，并按需为交互岛（搜索命令面板、悬停预览、图片灯箱、知识图谱、暗黑/字体切换、回顶进度条）注入客户端脚本。
- 开发模式提供 `texel dev`（基于 Vite Dev Server），监听 Markdown/配置改动并触发 Rust 增量重编与浏览器热更新。
- 代码语法高亮（`shiki`）、公式渲染（通过 `pnpm` 直接引入 `katex` 与 `mathjax`，支持构建期静态预编译或本地打包动态运行时，彻底消除对外部 CDN 的强制依赖）均在 Node/前端管线完成。

### 3. 样式配置全部归前端，取消 `texel.toml` / `texel.json`
- **废除 `texel.toml`、`book.toml`、`blog.toml` 与 `texel.json`**。
- 项目根统一使用 **`texel.config.ts`**（支持 `.mts` / `.js` / `.mjs`）作为唯一配置文件，提供强类型 `defineConfig(...)`：
  - **样式与展示层配置**（主题、配色 token、字体、默认表格样式 `three-line | normal`、导航栏、页脚、个人资料、默认语言与多语言开关、代码高亮主题、图谱默认参数等）完全由前端消费，不进入 Rust。
  - **编译相关配置**（数学宏、编号规则、自定义环境、CSL 文献样式/地区、Notebook 执行策略、输出目录等）由 Node CLI 提取并序列化为 JSON 传给 `texel-engine`。
- **单块局部覆写（如 `::: table {style="normal"}`）**：Rust 解析器不理解样式语义，仅按白名单/类型校验后将属性作为纯元数据（`attrs`）原样写入 IR JSON，由前端对应组件决定视觉表现。

### 4. Markdown + YAML Frontmatter 组织博客与书籍（取消 `\include`）
- **通用标题层级铁律**：章（Chapter）是最小单文件拆分单位，不再把一章拆成多个 section 子文件，**正式移除 `\include{...}` 语法**。无论一本书是否有 Part，每章文件内永远遵守：
  - `#`（一级标题）= **章标题**
  - `##`（二级标题）= **节（Section）标题**
  - `###` 及以下 = 子节标题
- **博客文章（Hexo 风格）**：
  - 固定路径：`blogs/<slug>/index.md`（文章配图与资源放同目录）。
  - 顶部 YAML Frontmatter 声明 `title`（必填）、`date`、`updated`、`tags`、`summary`、`author`、`draft` 等。
  - **标题一致性校验**：正文中的 `#` 一级标题必须与 YAML Frontmatter 的 `title` 完全一致，否则报错（`E0105`）。
- **书籍（有 Part / 无 Part 两种形态）**：
  - 固定根路径：`books/<slug>/index.md`（Frontmatter 声明书名、作者、标签、日期、`bibliography`、`appendices` 等，正文可写书序/简介）。
  - **有 Part 的书**：`books/<slug>/index.md` 的 Frontmatter 中通过 `parts: [...]` 声明有序 Part 目录名；每个 Part 为 `books/<slug>/<part>/index.md`（Frontmatter 声明 `title` 与有序 `chapters: [...]`，正文可写 Part 导读）。
  - **无 Part 的书**：直接去掉 Part 层，在 `books/<slug>/index.md` 的 Frontmatter 中直接通过 `chapters: [...]` 声明有序章文件名。
  - 一本书的 `index.md` 必须且只能声明 `parts` 或 `chapters` 之一（互斥），否则报错。
  - **单章形态（单文件方案）**：每章直接为一个文件（`<chapter>.md` 或 `<chapter>.ipynb`，配图放于同级或书级 `assets/` 目录），不再为单章建子文件夹。章文件 Frontmatter 的 `title` **可选**；若省略则直接取正文 `#` 一级标题作为章标题；若同时填写则必须与 `#` 一级标题一致，否则报错（`E0105`）。
- **其他页面**：关于页放 `about/index.md`（或 `about.md`）；书的参考文献（`.bib`）与附录在书的 `index.md` Frontmatter 中声明。

### 5. Graph 纯数据输出
- Rust 仅产出 `graph.json`（含节点、有向/无向边、度数、反链索引、逻辑定位 ID 与摘要数据，不含 `.html` 路径、不内嵌 Canvas 脚本）。
- 前端 React `<KnowledgeGraph />` 组件负责渲染、力导向布局、主题同步与交互。

### 6. i18n 全部收口到前端 / Node CLI
- 全部读者界面文案（导航、搜索、目录、上下章、暗黑/字体按钮、图谱控件）以及数学排版标签（定理/定义/表/图/参考文献/证明等）全部移至前端 i18n 字典，支持用户按需扩展语言。
- Rust 编译器诊断输出结构化载荷（`code`、`key`、`params`、`severity`、`primary`、`related` 与英文兜底 `fallback_message`），由 Node CLI 按用户语言渲染本地化报错与修复建议。
- Rust 侧仅保留一个由配置传入的 `csl_locale`（如 `zh-CN` / `en-US`）供 `hayagriva` 按 CSL 规范排版参考文献（如“等”/“et al.”）。

### 7. 发布为 npm 包 + 跨平台 Rust 可执行文件子包（对外完全暴露 npm/pnpm 命令）
- 最终交付形态为标准 npm 生态工具链，**对外暴露给用户的全部命令均为 npm/pnpm 命令**（`texel-engine` 仅作为内部底层引擎，不对终端用户直接暴露）：
  - **初始化项目**：`pnpm create texel [dir]` / `npm create texel [dir]`（配套脚手架包 `create-texel`，生成含 `package.json` 脚本、`texel.config.ts` 与示例结构的项目）；
  - **内容创作与构建命令**（通过 `pnpm texel <cmd>`、`npx texel <cmd>` 或 `package.json` scripts `npm run ...` / `pnpm ...` 调用）：
    - `texel new book <slug>` / `texel new part <book>/<part>` / `texel new chapter <book>[/<part>]/<name>` / `texel new blog <slug>`（创建书籍、Part、单章与博客文章，并自动生成合规的 YAML Frontmatter 与 `#` 标题）；
    - `texel dev` / `texel build` / `texel preview` / `texel check` / `texel graph` / `texel format` / `texel trust`。
- 采用业界标准的 **`optionalDependencies` 平台二进制子包模式**：
  - 脚手架包 `create-texel`：供 `npm create texel` / `pnpm create texel` 一键建站；
  - 主包 `texel`：包含 Node CLI（暴露 `texel` 可执行命令）、React SSG 渲染器、默认主题、前端依赖与构建管线；
  - 平台二进制子包（由包管理器按 `os`/`cpu` 自动安装匹配平台的唯一子包，零 `postinstall` 联网下载）：
    - `@texel/engine-win32-x64`（`texel-engine.exe`）
    - `@texel/engine-darwin-arm64` / `@texel/engine-darwin-x64`
    - `@texel/engine-linux-x64-gnu` / `@texel/engine-linux-arm64-gnu`
- Node CLI 通过子进程调用当前平台子包中的 `texel-engine` 可执行文件（stdin 传入编译请求 JSON，输出结构化 IR 目录与诊断 JSON）。后续如需更低热更新延迟，可在不改上层契约的前提下平滑升级为常驻 JSON-RPC 或 `napi-rs`。

## 替代与废止的历史决策

历史 ADR 文件保留归档以供追溯，但以下决策在 Texel v2 中正式被本 ADR 替代：

| 历史 ADR | 原决策 | v2 替代方案 |
| --- | --- | --- |
| ADR 0001 / 0004 / 0033 | 纯 Rust 单二进制无 Node 依赖、ZIP/tar.gz 发行包 | npm 主包 `texel` + `optionalDependencies` 跨平台 Rust 引擎二进制 |
| ADR 0016 | 动态数学与静态 KaTeX 依赖外网 jsDelivr CDN | 前端通过 `pnpm` 引入 `katex` / `mathjax`，本地 SSG 预编译或本地打包 |
| ADR 0019 / 0020 / 0025 / 0026 / 0031 | `texel.toml`/`book.toml`/`blog.toml` 与 `\include` 分层引入 | `texel.config.ts` + Markdown/YAML Frontmatter 书博目录 + 单文件原子章 |
| ADR 0036 | Rust 内部维护三语诊断字符串表 | Rust 输出结构化诊断 `key + params`，Node/前端统一 i18n |
| ADR 0046 / 0047 / 0048 / 0049 | Rust `crates/render-html` 拼装 HTML 并 `include_bytes!` 嵌入前端产物 | 删除 `crates/render-html`，改为 Node/React 19 SSG 直接消费 Rust IR JSON |

## 保留不变的核心不变量

1. **源文件严格只读**：任何命令（除显式 `texel format --write`）不得修改用户 Markdown / Notebook / 资源源文件。
2. **安全边界不变**：严格限制项目根内相对 POSIX 路径，拒绝符号链接/重解析点与路径越界；默认禁止执行未信任 Notebook（`--execute` 需显式 `trust`）；Notebook MIME HTML/SVG 必须经过净化；静态输出遵守严格 CSP。
3. **字节级确定性**：相同输入下 Rust 输出的 JSON IR/Graph/Search 与 Node SSG 生成的静态站点须保持稳定排序与确定性构建。
4. **失败不破坏旧产物**：编译或渲染出错时保留上次成功的发布目录。
