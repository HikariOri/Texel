# 06 命令参考

**简体中文** · [English](en/06-cli.md) · [日本語](ja/06-cli.md)

用 `texel --version` 查看版本，`texel --help` 列出子命令。每条命令都支持 `-h`、`--help` 和 `texel help 命令名`。下文方括号表示可选项，尖括号里的参数需要替换，竖线表示选一项。

## 从空目录到第一章

在可写的父目录依次运行。第一次构建会产生 `library/dist/books/algebra/chapters/matrices.html`。最后一条命令构建单篇文章，在 `library/dist/articles/svd/index.html` 生成正文后退出。

```sh
texel create library --project
cd library
texel add book algebra
texel add chapter matrices --book algebra
texel add section spectral --book algebra --chapter matrices
texel add blog svd
texel check
texel build --book algebra
texel watch --blog svd --once
```

后续示例假定已返回父目录。除 `create` 和 `init` 外，`--project PATH` 指定项目根，默认当前目录。只有用法中列出 `--json` 的命令支持机器可读结果。正常完成返回 0，文档或执行错误通常返回 1，参数或配置错误通常返回 2。

## create

```text
texel create <PATH> (--project | --book | --blog) [--collection]
    [--id ID] [--title TITLE] [--language LANG] [--dry-run]
```

创建 v2 根目录。这里的 `--project` 是站点类型开关。三种类型必须且只能选一种。`--book` 生成空书，`--blog` 默认生成单篇 `index.md`，仅 `--blog` 可加 `--collection` 创建空文章集合。`--id` 默认取目录名的 ASCII 小写形式，无法用作 ID 时取 `notes`。标题默认目录名，语言默认 `zh-CN`。

```sh
texel create posts --blog --collection --title 札记 --dry-run
```

`create` 和 `add` 的 `--dry-run` 列出计划新增及更新的文件，不落盘。若将覆盖已有源文件，命令失败。

## add

```text
texel add <KIND> <ID> [--project PATH] [--title TITLE] [--book ID]
    [--part ID] [--chapter ID] [--notebook] [--dry-run]
```

向 v2 清单登记内容。标题默认取 ID。站点中的书内操作必须给 `--book ID`，独立书省略。`book`、`blog` 操作不接收 `--book`。

| KIND | 写入内容与条件 |
|---|---|
| `book` | 在站点注册一本书，生成书籍清单 |
| `blog` | 在站点或博客根添加文章，支持 `--notebook` |
| `part` | 添加分部，须在添加平铺章节之前 |
| `chapter` | 添加章。分部书必须用 `--part ID`，只有此命令接受它 |
| `section` | 在指定章下添加带 H2 的节文件。仅此命令接受且必须提供 `--chapter ID`，支持 `--notebook` |
| `appendix` | 添加附录，支持 `--notebook` |

`--notebook` 生成空的 `.ipynb`。新部和新章需补齐子项才能通过检查。由 Markdown 管理顺序的父项请直接编辑[引入指令](09-publication.md#用-markdown-引入章和节)。

```sh
texel add appendix glossary --project library --book algebra --dry-run
```

## format

```text
texel format <FILE> [--project PATH] [--check | --write]
```

默认把排版后的完整 Markdown 打印到标准输出，保留原文件。每次指定一个相对于项目根的 `.md` 文件，子目录用 `/` 分隔。先预览并确认专名，再选择是否写回。

```sh
texel format algebra/linear/matrices.md --project examples/textbook
texel format algebra/linear/matrices.md --project examples/textbook --check
```

`--check` 只检查，符合规则时返回 0，有改动或解析失败时返回 1。确认预览后可运行 `texel format notes.md --write` 替换自己的文件。两种选项互斥。路径越界、符号链接、文件类型错误或读写失败返回 2。请勿用重定向把预览写到同一个输入文件。

命令按中文写作规则为汉字与英文、数字、部分常见单位及行内公式、代码、引用的边界补空格。保留标题、块引用、代码内容、公式内部和链接。已有空格、标点和其他专名仍需人工核对。只解析所选文件，使用项目根的 `texel.toml` 中的自定义环境（如有）。不处理 Notebook。完整引用检查请运行 `texel check`。

## init

```text
texel init [PATH] [--json]
```

`texel init my-notes` 在新目录或空目录生成 v1 的 `texel.toml`、`book.toml` 和 `notes/intro.md`。省略路径使用当前目录。

## check 与 build

```text
texel check [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--renderer ENGINE] [--math-mode MODE] [--theme NAME] [--execute] [--no-cache] [--json]
texel build [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--renderer ENGINE] [--math-mode MODE] [--theme NAME] [--execute] [--no-cache] [--json]
```

`check` 校验结构、编号和引用，不发布站点，也不预编译静态公式。验证最终排版需要运行 `build` 并打开页面。`build` 成功后替换目标目录，失败保留上次成功产物。

| 选项 | 适用范围与结果 |
|---|---|
| `--book ID`、`--blog ID`、`--all-blogs` | v2 的检查、构建、监听、预览共用。三类互斥，省略则选择整个项目。可重复 `--blog` 选择不同文章。仍检查所有作品的引用 |
| `--output DIR` | 上述四条命令仅 v2 可用。项目根内相对路径，覆盖[所选目标的输出目录](09-publication.md#交叉引用与导出) |
| `--renderer ENGINE` | `mathjax` 或 `katex`，覆盖作品与项目设置 |
| `--math-mode MODE` | `dynamic` 在浏览器从 CDN 加载引擎。`static` 在构建时用本地 Node 预排版。离线阅读选[静态 MathJax](07-output-themes.md) |
| `--theme NAME` | `default`、`academic`、`github`、`newsprint`、`night`、`pixyll`、`whitey` |
| `--execute` | 仅 `check`、`build`。执行所选作品中已信任的 Notebook。默认读保存的输出 |
| `--no-cache` | `check`、`build`、`watch` 跳过增量复用，需要执行时跳过执行缓存 |

```sh
texel check --project library --json
texel build --project library --blog svd --output dist/selected
```

第二条命令生成 `library/dist/selected/index.html`。未收录作品的被引内容可能进入预览，发布前请检查。

## graph

```text
texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N]
    [--kind KIND] [--relation REL] [--include-contains] [--backlinks ID] [--json]
```

先编译检查，再查询图谱。`--focus` 指定局部图中心，`--depth` 默认 2，`--max-nodes` 为正整数，默认取 `graph.max_local_nodes`。`--kind` 与 `--relation` 可重复或用逗号分隔。深度、节点上限和过滤条件作用于局部图，省略中心时返回完整图。`--backlinks` 独立查询指向目标的来源。`--include-contains` 在局部图或反链中计入包含关系。

```sh
texel graph --project my-notes --focus thm-sample --depth 2 --json
texel graph --project my-notes --backlinks thm-sample
```

使用上面 `init` 生成的示例。第一条返回含定理的局部图，第二条返回反链。v2 站点的汇总图使用 `作品ID::对象ID`。独立书内使用本地 ID。

## watch

```text
texel watch [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--debounce-ms MS] [--renderer ENGINE] [--math-mode MODE] [--theme NAME]
    [--no-cache] [--once] [--max-cycles N] [--json]
```

先构建一次，然后监听变更。`--debounce-ms` 合并短时间内的改动，默认 300 毫秒。`--max-cycles` 为正整数，包含首次构建。`--once` 优先，只构建一次。`--json` 每行输出一个 JSON 对象。`texel watch --project my-notes --once` 可用于单次构建验证。

## serve

```text
texel serve [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--host HOST] [--port PORT] [--watch] [--renderer ENGINE] [--math-mode MODE]
    [--theme NAME] [--json]
```

`texel serve --project my-notes --watch --port 0` 先构建，再打印本机预览地址，文件变化后重建。默认绑定 `127.0.0.1:8765`，主机只接受 `127.0.0.1`、`localhost`、`::1`。端口范围 0–65535，0 由系统分配。按 Ctrl+C 停止。`watch` 和 `serve` 均不执行 Notebook。

## trust

```text
texel trust <NOTEBOOK_REL_PATH> [--project PATH] [--json]
```

在仓库根审阅示例代码后，`texel trust analysis/ftc.ipynb --project examples/textbook` 将授权记录写入该项目的 `.texel/trust.json`。路径相对项目根。命令本身不执行代码。[Notebook 执行条件](04-notebooks.md)

## 环境变量

| 变量 | 用途 |
|---|---|
| `TEXEL_WORKER_DIR` | 指定含 `texel_worker/` 的目录，通常为 `workers/python` |
| `TEXEL_MATH_WORKER` | 指定静态数学脚本，通常为 `workers/math/render_math.mjs` |
| `TEXEL_NODE_BIN` | 指定静态数学使用的 Node.js 可执行文件，默认 `node` |
