---
id: ch-cli-diagnostics
---

# 命令行参考与诊断码速查

简体中文 · @ref(guide-en::ch-cli-diagnostics, text="English") · @ref(guide-ja::ch-cli-diagnostics, text="日本語")

用 `texel --version` 查看版本，用 `texel <command> --help` 核对选项。主要查询与检查命令均支持 `--json`。构建错误返回非零退出码（`0` 成功，`1` 文档或执行错误，`2` CLI 或配置错误）。

## 子命令一览 {#sec-cli-commands}

```bash
pnpm create texel <dir>      # 创建新的 Texel v2 项目
pnpm exec texel <command> [options]
pnpm exec texel --help
pnpm exec texel --version
```

除脚手架 `pnpm create texel` 外，其余子命令默认在当前目录工作，可通过 `--project PATH` 指定项目根目录。

::: table {#tbl-cli-commands caption="Texel v2 全部 CLI 子命令汇总"}
| 命令 | 主要用途 | 常用选项 |
|:---|:---|:---|
| `pnpm create texel <DIR>` | 在空目录或新目录创建 Texel v2 项目模板 | 交互式或默认模板（生成 `texel.config.ts`、`books/`、`blogs/`） |
| `texel new <KIND> <SLUG>` | 生成书籍、Part、章节或博客文章骨架 | `book` / `part` / `chapter` / `blog`，支持 `--book`、`--part`、`--title`、`--notebook` |
| `texel check` | 运行 Rust 引擎完成解析、编号、引用与安全校验，不写入静态页面 | `--project` `--book` `--blog` `--all-blogs` `--execute` `--no-cache` `--json` |
| `texel build` | 编译生成完整静态 HTML 站点与确定性 JSON 产物 | 同 `check`，另支持 `--output` `--renderer` |
| `texel dev` | 启动仅绑定回环地址的本地预览服务器，监听源文件变更并热重建 | `--project` `--host` `--port` `--renderer` |
| `texel graph` | 在终端查询知识图谱子图或对象反向链接 | `--project` `--focus` `--depth` `--max-nodes` `--kind` `--relation` `--include-contains` `--backlinks` `--json` |
| `texel format <FILE>` | 预览或写回单个 Markdown 文件的中英文混排空格调整 | `--project` `--check` `--write` |
| `texel trust <NOTEBOOK>` | 登记或更新指定 `.ipynb` 的内容信任哈希 | `--project` `--json` |
:::

`check` 与 `build` 支持用 `--book ID`、`--blog ID`（可重复）或 `--all-blogs` 选择局部导出范围（三者互斥），并可用 `--output DIR` 指定项目根内的输出目录。单独导出仍校验跨作品引用。

```bash
pnpm create texel library
cd library && pnpm install
pnpm exec texel new book algebra --title "线性代数"
pnpm exec texel new chapter matrices --book algebra --title "矩阵"
pnpm exec texel check
pnpm exec texel build --book algebra
```

### 环境变量 {#sec-env-vars}

::: table {#tbl-env-vars caption="Texel 支持的环境变量"}
| 环境变量 | 默认行为与用途 |
|:---|:---|
| `TEXEL_ENGINE_BIN` | 显式覆盖 Rust 编译引擎 `texel-engine` 可执行文件路径（默认自动解析平台子包或本地构建产物） |
| `TEXEL_WORKER_DIR` | 指定包含 `texel_worker/` 的目录（用于 `--execute` 执行可信 Notebook） |
:::

## 自动排版 {#sec-cli-format}

用 `texel format books/notes/intro.md` 预览排版后的全文。文件路径相对于项目根，使用 `/` 分隔。命令补充中文与英文、数字、行内公式等之间的空格，保留标题、块引用、公式内部、代码内容与链接。请核对专名后再用 `--write` 写回，不要将标准输出重定向到输入文件。

`--check` 与 `--write` 互斥：无需改动返回 `0`，需要排版或存在语法错误返回 `1`，路径或读写错误返回 `2`。Notebook 不参与排版；跨文件引用需另用 `texel check` 验证。

## 诊断码速查 {#sec-diagnostics}

诊断语言依次取 `LC_ALL`、`LC_MESSAGES`、`LANG` 中第一个非空值（Windows 均为空时回退到系统用户界面语言），支持中文（`zh`）、日文（`ja`）与英文。脚本请读取 `--json` 输出中的 `code`、`reason` 和位置字段。

诊断在可定位时附带源文件、行列（从 1 开始）或 Notebook 单元格信息，部分诊断附带 `related` 与修复建议 `hint`。`E` 开头为阻断构建的错误，`W` 开头为不阻断构建的警告。

### 配置、边界与语法（`E0001`–`E0106`） {#sec-diag-syntax}

::: table {#tbl-diag-syntax caption="配置、文件系统与语法诊断码"}
| 代码 | 级别 | 常见触发原因 |
|:---|:---:|:---|
| `E0001` | Error | 使用了未支持的功能或未知主题名 |
| `E0002` | Error | CLI 参数非法、`texel.config.ts` / YAML Frontmatter 未知键或字段错误（如同时声明 `parts` 与 `chapters`）、输出目录与源路径重叠、BibTeX / CSL 或 `.ipynb` 格式错误 |
| `E0003` | Error | 路径越出项目根、遇到符号链接或重解析点、文件非合法 UTF-8、staging 发布失败或 `dev` 端口绑定失败 |
| `E0101` | Error | 定界符未闭合（`:::` 围栏、属性块、`$...$` / `$$...$$` 公式、`@ref(...)`）或嵌套 fence 长度未递减 |
| `E0102` | Error | 同一自定义块、引用参数或 Notebook `#\|` 指令键重复出现 |
| `E0103` | Error | 未知属性或类型不匹配、公式内使用 `\label`/`\tag`/`\ref`、`::: table` 未恰含单个表格、必填自定义属性缺失 |
| `E0104` | Error | 在 Markdown 列表或引用块（`>`）内嵌套自定义块 |
| `E0105` | Error | 标题缺失、跳级或与 Frontmatter `title` 不一致（博客必须一致；章 Frontmatter 写 `title` 时也必须与 `#` 一致） |
| `E0106` | Error | 嵌套深度超过上限（128），或在 v2 文档中使用了已废除的 `\include` 指令 |
:::

### 符号、编号、文献、Notebook 与图片（`E0201`–`E0702`） {#sec-diag-semantic}

::: table {#tbl-diag-semantic caption="符号解析、编号、文献、Notebook 与图片诊断码"}
| 代码 | 级别 | 常见触发原因 |
|:---|:---:|:---|
| `E0201` | Error | 引用的目标 ID 不存在（附相近候选 ID 提示） |
| `E0202` | Error | 同一作品内存在重复对象 ID（附首次定义位置及重命名建议） |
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
