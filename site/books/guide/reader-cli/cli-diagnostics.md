---
id: ch-cli-diagnostics
---

# 命令行参考与诊断码速查

简体中文 · @ref(guide-en::ch-cli-diagnostics, text="English") · @ref(guide-ja::ch-cli-diagnostics, text="日本語")

用 `texel --version` 查看版本，用 `texel 命令名 --help` 核对选项。除 `create`、`add` 和 `format` 外，下表命令均支持 `--json`。构建错误返回非零退出码。

## 子命令一览 {#sec-cli-commands}

```bash
texel <command> [options]
texel --help
texel --version
```

`create` 后的 `--project` 表示创建站点。`init` 接受位置参数。其余命令默认在当前项目工作，可用 `--project PATH` 指定项目根。

::: table {#tbl-cli-commands caption="Texel 全部 CLI 子命令汇总"}
| 命令 | 主要用途 | 常用选项 |
|:---|:---|:---|
| `texel create PATH` | 创建 v2 项目，三种根类型必须选一项 | `--project`、`--book` 或 `--blog`，仅博客可用 `--collection`。另有 `--id`、`--title`、`--language`、`--dry-run` |
| `texel add KIND ID` | 添加书、文章、部、章、节或附录 | `--book`、`--part`、`--chapter`、`--title`、`--notebook`、`--dry-run` |
| `texel init [PATH]` | 在空目录或新目录创建 v1 笔记 | `--json` |
| `texel format FILE` | 预览单个 Markdown 文件的中文间距调整 | `--project PATH`、`--check` 或 `--write` |
| `texel check` | 完整解析、编号、引用与安全检查，不写入产物 | `--project` `--renderer` `--math-mode` `--theme` `--execute` `--no-cache` `--json` |
| `texel build` | 编译生成静态 HTML 站点与 JSON 产物 | 同 `check` |
| `texel graph` | 在终端查询知识图谱子图或对象反向链接 | `--focus` `--depth` `--max-nodes` `--kind` `--relation` `--include-contains` `--backlinks` `--json` |
| `texel watch` | 监听项目文件变更并自动增量重建 | `--debounce-ms` `--once` `--max-cycles` `--renderer` `--math-mode` `--theme` `--no-cache` `--json` |
| `texel serve` | 启动仅绑定回环地址的本地预览服务器 | `--host` `--port` `--watch` `--renderer` `--math-mode` `--theme` `--json` |
| `texel trust <NOTEBOOK>` | 登记或更新指定 `.ipynb` 的内容信任哈希 | `--project` `--json` |
:::

v2 的 `check`、`build`、`watch`、`serve` 可用 `--book ID`、`--blog ID` 或 `--all-blogs` 选择范围。三者互斥，`--blog` 可重复。`--output DIR` 指定根内目录。单独导出仍检查跨作品引用，未收录作品的被引摘要可能进入预览。

```bash
texel create library --project
texel add book algebra --project library
texel add chapter matrices --project library --book algebra
texel add section spectral --project library --book algebra --chapter matrices
texel build --project library --book algebra
```

打开 `library/dist/books/algebra/index.html`，从目录进入第一章。

### 环境变量 {#sec-env-vars}

::: table {#tbl-env-vars caption="Texel 支持的环境变量"}
| 环境变量 | 默认行为与用途 |
|:---|:---|
| `TEXEL_WORKER_DIR` | 指定包含 `texel_worker/` 的目录（默认自动查找当前目录及可执行文件上级的 `workers/python`） |
| `TEXEL_MATH_WORKER` | 指定静态数学预编译脚本路径（默认查找 `workers/math/render_math.mjs`） |
| `TEXEL_NODE_BIN` | 指定 `--math-mode static` 使用的 Node.js 可执行文件（默认 `node`） |
:::

## 自动排版 {#sec-cli-format}

用 `texel format notes.md` 预览排版后的全文。文件路径相对于项目根，目录用 `/` 分隔。命令补充中文与英文、数字、行内公式等之间的空格，保留标题、块引用、公式内部、代码内容与链接。请核对专名后再用 `texel format notes.md --write` 写回。不要将预览重定向到输入文件。

`--check` 与 `--write` 互斥。检查通过返回 0，需要排版或文件有语法错误返回 1，路径和读写错误返回 2。Notebook 不参与排版。跨文件引用需另用 `texel check` 验证。

## 诊断码速查 {#sec-diagnostics}

诊断语言依次取 `LC_ALL`、`LC_MESSAGES`、`LANG` 中第一个非空值。三者均为空时，Windows 读取当前用户的界面语言。中文（`zh`）和日文（`ja`）使用对应译文，其他情况使用英文。Bash 中运行 `LC_ALL=ja_JP.UTF-8 texel check` 可临时查看日文诊断。切换语言后重启 `watch` 或 `serve`。无需修改 `project.language`。

脚本请读取 JSON 的 `code`、`reason` 和位置字段。`message` 与 `hint` 会随语言变化，命令帮助和第三方错误详情可能仍是英文。

诊断在可定位时附带源文件、行列或单元格信息，部分诊断另有相关位置（`related`）与修复建议（`hint`）。以 `E` 开头表示阻断构建的错误，以 `W` 开头表示不阻断构建的警告。

运行 `texel check --json` 时，先看 `primary` 和 `position`，再按 `hint` 修正。行、列从 1 开始，字节范围从 0 开始且不含终点。

- `E0002` 的 `unknown_field` 表示未知配置键。例如把 `[math]` 的 `rendrer` 改为 `renderer`。若该键已经存在，请核对原值，避免重复填写。
- `E0105` 的 `title_mismatch` 表示标题文字冲突。主位置指向 Markdown，`related` 和 `related_positions` 指向清单中的 `title`。确认要保留的标题，修改另一处，保留标题层级和 ID。

这两类原因通过 `reason` 区分。其他诊断可能省略该字段。

### 配置、边界与语法（`E0001`–`E0106`） {#sec-diag-syntax}

::: table {#tbl-diag-syntax caption="配置、文件系统与语法诊断码"}
| 代码 | 级别 | 常见触发原因 |
|:---|:---:|:---|
| `E0001` | Error | 使用了未支持的功能或未知内置主题名 |
| `E0002` | Error | CLI 参数非法、`texel.toml` / `book.toml` 未知键或字段错误、输出目录与源路径重叠、BibTeX / CSL 或 `.ipynb` 格式错误 |
| `E0003` | Error | 路径越出项目根、遇到符号链接或重解析点、文件非合法 UTF-8、staging 发布失败或 `serve` 端口绑定失败 |
| `E0101` | Error | 定界符未闭合（`:::` 围栏、属性块、`$...$` / `$$...$$` 公式、`@ref(...)`）或嵌套 fence 长度未递减 |
| `E0102` | Error | 同一自定义块、引用参数或 Notebook `#\|` 指令键重复出现 |
| `E0103` | Error | 未知属性或类型不匹配、公式内使用 `\label`/`\tag`/`\ref`、`::: table` 未恰含单个表格、必填自定义属性缺失 |
| `E0104` | Error | 在 Markdown 列表或引用块（`>`）内嵌套自定义块 |
| `E0105` | Error | 标题缺失、冲突或跳级。v1 的 H1 对应节名，v2 书籍章用 H1、节用 H2 |
| `E0106` | Error | 按消息检查嵌套深度，或检查分层引入的路径、重复引用和层级 |
:::

### 符号、编号、文献、Notebook 与图片（`E0201`–`E0702`） {#sec-diag-semantic}

::: table {#tbl-diag-semantic caption="符号解析、编号、文献、Notebook 与图片诊断码"}
| 代码 | 级别 | 常见触发原因 |
|:---|:---:|:---|
| `E0201` | Error | 引用的目标 ID 不存在（附相近候选 ID 提示） |
| `E0202` | Error | 跨文件或 `book.toml` 存在重复对象 ID（附首次定义位置及按小节重命名建议） |
| `E0204` | Error | `proof` 的 `of` 属性未指向定理类对象 |
| `E0205` | Error | 对未编号对象使用了 `@ref(id, format="number")` |
| `E0206` | Error | ID 不符合小写 ASCII 规范 `^[a-z][a-z0-9_-]*$` 或使用了保留前缀 `auto-` |
| `W0203` | Warning | 常见 ID 前缀（如 `thm-`、`def-`、`eq-`）与对象实际类型不一致 |
| `W0601` | Warning | 显式 `depends_on` 关系构成有向环 |
| `E0301` | Error | 编号计数器配置冲突、未注册对象开启编号或不同 counter 产生编号碰撞 |
| `E0401` / `E0402` | Error | 文献引用键不存在（区分大小写）或 BibTeX 中存在重复文献键 |
| `E0501` / `E0502` / `E0505` | Error | `--execute` 遇到未信任或已修改的 `.ipynb`、内核执行超时/异常、或输出体积超限 |
| `W0501` / `W0502` | Warning | Notebook 包含未执行的 raw cell 或已跳过的交互式 widget 输出 |
| `E0701` / `E0702` | Error | 检查图组布局、图片和视频尺寸、视频与封面路径、MP4 或 WebM 文件头。SVG 禁止 `DOCTYPE` 和 `ENTITY` 声明 |
:::
