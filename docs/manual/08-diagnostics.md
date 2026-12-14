# 08 诊断码

**简体中文** · [English](en/08-diagnostics.md) · [日本語](ja/08-diagnostics.md)

诊断以 `E`（错误，构建失败）或 `W`（警告，不阻断构建）开头，能定位的错误附带源文件位置。支持 `--json` 的命令可输出机器可读的诊断。遇到未规定或有歧义的输入时，Texel 明确报错而不静默降级。

## 选择诊断语言

Texel 按顺序读取 `LC_ALL`、`LC_MESSAGES`、`LANG`，采用第一个非空值。三者都为空时，Windows 使用当前用户的界面语言。中文（`zh`）和日文（`ja`）使用对应译文，其他语言、`C`、`POSIX` 和无法识别的设置使用英文。

在 Bash 中用 `LC_ALL=ja_JP.UTF-8 texel check` 可以临时查看日文诊断。PowerShell 中可在新终端执行 `$env:LC_ALL = "ja-JP"`，再运行 `texel check`。切换语言后请重启正在运行的 `watch` 或 `serve`。

诊断语言独立于 `project.language`。脚本应读取 JSON 中的 `code`、`reason` 和位置字段，避免匹配 `message` 或 `hint` 的文字。命令帮助和第三方错误详情可能仍是英文。

## 根据提示修复

运行 `texel check --project examples/textbook --json` 可查看结构化诊断。先看 `primary` 和 `position`，再读 `hint`。行列从 1 开始，中文字符按一个 Unicode 标量计。字节范围从 0 开始，包含起点，不含终点。

- **配置拼写错误**。例如在 `[math]` 写了 `rendrer = "katex"`，会得到 `E0002` 和 `reason = "unknown_field"`。按提示改为 `renderer = "katex"`。若同表已填写 `renderer`，请核对两项并只保留需要的一项。没有唯一的近似候选时，检查该键是否写错了表。
- **标题文字冲突**。例如章文件写了 `# 导数`，清单却写了 `title = "极限"`，会得到 `E0105` 和 `reason = "title_mismatch"`。主位置指向 Markdown，`related` 与 `related_positions` 指向清单的标题值。确认要保留哪一个标题，再修改另一处。保留原有的标题层级和 ID。

修复后重新运行 `texel check`。Texel 不会改写原稿。其他诊断可能省略 `reason` 和 `related_positions`。

## 配置、命令行与文件系统（`E0001`–`E0003`）

| 代码 | 级别 | 触发条件 |
|---|---|---|
| `E0001` | Error | 使用当前版本不支持的功能（例如 `[theme].name` 非内置主题名） |
| `E0002` | Error | 命令行参数、配置文件或输入格式非法：未知子命令/参数、缺少参数值、`init` 目标非空、`serve` 绑定非回环地址、`texel.toml`/`book.toml` 未知键或字段非法、`project.output` 与源文件/配置/`.texel`/CSL/`notebook.inputs` 重叠、路径大小写与磁盘不一致、BibTeX/CSL 解析失败或依赖型 CSL、非 nbformat v4 或 JSON 无效、`graph` 查询参数越界 |
| `E0003` | Error | 文件系统、边界与发布错误：项目根或文件不存在/不可读、非合法 UTF-8、遇到符号链接或 Windows 重解析点、路径越出项目根、`.texel/` 状态文件异常、staging 发布或回滚失败、`serve` 地址绑定失败 |

## Markdown、属性与结构语法（`E0101`–`E0106`）

| 代码 | 级别 | 触发条件 |
|---|---|---|
| `E0101` | Error | 语法未闭合或定界符不匹配：自定义块 `:::` 未闭合、关闭 fence 长度不匹配、嵌套 fence 未短于外层、属性块或属性字符串未闭合、行内 `$` / 行间 `$$` 数学未闭合、`@ref(...)`/`@refs(...)` 或其参数字符串未闭合 |
| `E0102` | Error | 重复属性或参数：自定义块属性重复、`@ref` 重复指定 `format` 或 `text`、Notebook cell 重复出现同一个 `#|` 指令键 |
| `E0103` | Error | 块内容、属性或扩展约束违规：未知属性/类型错误/缺少自定义环境必填属性、`@ref` 中 `format` 与 `text` 互斥、TeX 中使用 `\label`/`\tag`/`\ref` 或自动编号环境、`::: table` 未恰包含一个 GFM 表格、`::: bibliography` 非空或同作用域出现多个、不支持的 Notebook cell 类型、`cell.metadata.texel` 类型错误、单 cell 多图表输出导致 `#| label` 歧义 |
| `E0104` | Error | 在 Markdown 列表或引用块（blockquote）内使用自定义块 |
| `E0105` | Error | 标题缺失、重复、跳级或与清单不符。v1 的 H1 对应节名。[v2 书籍正文](09-publication.md#一章一页)的章文件以 H1 开始，独立节文件以 H2 开始。检查两处标题和 ID。 |
| `E0106` | Error | [引入指令](09-publication.md#用-markdown-引入章和节)有误。检查指令是否顶格独占一行，目标是否相对当前文件、存在且只引入一次。Part 可引入章，章可引入节，节不能继续引入。同码也用于嵌套深度超过 128 层，按提示减少嵌套。 |

## 符号、引用与图谱（`E0201`–`E0206`、`W0203`、`W0601`）

| 代码 | 级别 | 触发条件 |
|---|---|---|
| `E0201` | Error | 目标 ID 不存在：正文引用或显式关系指向未知 ID（附相近候选提示），或 `texel graph --focus` / `--backlinks` 指定的节点不存在 |
| `E0202` | Error | 重复 ID：跨文件或 `book.toml` 出现重复对象/结构 ID（附两处 span），或同一 Notebook 内出现重复 cell ID |
| `E0204` | Error | `proof` 的 `of` 属性指向的不是定理类对象 |
| `E0205` | Error | 对无编号对象使用 `@ref(id, format="number")` |
| `E0206` | Error | ID 格式非法：非小写 ASCII `^[a-z][a-z0-9_-]*$`、使用保留前缀 `auto-`，或关系属性、`@ref`/`@refs`、Notebook `#| label` / `cell.metadata.texel.label` 中包含非法 ID |
| `W0203` | Warning | 常见 ID 前缀（如 `thm-`/`def-`/`eq-` 等）与对象实际类型不匹配 |
| `W0601` | Warning | 显式 `depends_on` 关系构成有向环（含自环）；普通引用环不触发此警告 |

## 编号与文献（`E0301`、`E0401`–`E0402`）

| 代码 | 级别 | 触发条件 |
|---|---|---|
| `E0301` | Error | 编号与 counter 配置冲突：对象启用了 `numbered=true` 但未在 `[numbering.counters]` 注册、`[numbering.counters]` 成员重复或 `format` 缺少与 `scope` 匹配的上下文占位符、自定义环境 counter 不一致或不存在、多 counter 产生相同的编号标签碰撞 |
| `E0401` | Error | `[@key]` 引用的参考文献 key 在已配置的 BibTeX 源中不存在（区分大小写） |
| `E0402` | Error | BibTeX 文献源中存在重复的文献 key |

## Notebook 执行与输出（`E0501`–`E0502`、`E0505`、`W0501`–`W0502`）

| 代码 | 级别 | 触发条件 |
|---|---|---|
| `E0501` | Error | 在 `--execute` 模式下遇到未信任或代码已变更的 `.ipynb`（需先运行 `texel trust <path>`） |
| `E0502` | Error | Python worker 或内核执行失败：无法启动解释器、无法绑定 Windows Job Object、协议版本/JSON 响应无效、单 cell 或总超时（已终止进程树并保留旧产物）、cell 执行抛出异常 |
| `E0505` | Error | Notebook 输出大小超限：单个输出超过 32 MiB，或单个 Notebook 总输出超过 128 MiB |
| `W0501` | Warning | Notebook 包含 raw cell，未执行并按纯文本显示 |
| `W0502` | Warning | Notebook 包含交互式 Jupyter widget 输出，已跳过 |

## 图片、图组与视频（`E0701`–`E0702`）

视频的宽度和对齐错误为 `E0701`。视频或封面缺失、越界、与输出目录重叠、格式不支持或视频文件头异常为 `E0702`。请核对源文件的相对路径以及 MP4、WebM 文件头。浏览器的解码能力需要另行验证。

| 代码 | 级别 | 触发条件 |
|---|---|---|
| `E0701` | Error | 图片或 `figure-group` 布局属性非法：`width`（需 1–100%）、`align`（仅 `left`/`center`/`right`）、`gap`（0–64px）、`columns` 与 `layout` 同时指定、`area` 用于非图组子图、图组内含非图片内容或为空、`areas` 非矩形/未声明/重复占用/存在未使用区域 |
| `E0702` | Error | 图片与资源文件错误：找不到图片或内置附件、路径非法或越出项目根、包含符号链接、格式不在白名单（`png`/`jpg`/`jpeg`/`webp`/`svg`/`gif`）、读取失败、SVG 非 UTF-8 或包含禁止的 `DOCTYPE`/`ENTITY` 声明 |

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)

内置 CSL 语言数据读取失败时会报告 E0002。请检查 Texel 安装，并用同一份文稿复验。
