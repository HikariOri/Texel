# 04 Notebook

**简体中文** · [English](en/04-notebooks.md) · [日本語](ja/04-notebooks.md)

在书籍或 Part 的 `index.md` 的 YAML Frontmatter `chapters` 列表中把章文件指向 `.ipynb`（nbformat v4）即可（首个 Markdown cell 以 `# 章标题` 开头）。Markdown cell 与普通笔记语法相同，可写环境、公式、引用；code cell 渲染为 Shiki 高亮代码块加安全净化输出。

## 默认行为：不执行

默认只读取 notebook 里**已有的输出**，不执行代码，也不回写 `.ipynb`。你可以在 Jupyter 里自行运行并保存，再用 Texel 构建。

## 执行

```bash
# 在仓库根先审阅 examples/textbook/books/notes/analysis/ftc.ipynb，再决定是否执行
pnpm exec texel trust books/notes/analysis/ftc.ipynb --project examples/textbook
pnpm exec texel build --project examples/textbook --execute
```

- 信任记录保存在 `.texel/trust.json`，绑定项目根、文件相对路径与代码单元格指纹。移动文件或修改代码、代码单元格 ID、顺序或有效的 `eval` 设置后需重新信任。只改保存的输出不会改变授权。未信任时 `--execute` 报 `E0501`。
- **信任不是沙箱**：被信任的代码拥有你的用户权限，只信任自己审阅过的 notebook。
- 执行需要 Python、worker 依赖及可用的 Jupyter 内核（例如 `ipykernel`）（Texel 不会自动安装）。解释器与 kernel 在 `texel.config.ts` 的 `notebook` 字段配置；worker 位于仓库的 `workers/python`，也可用环境变量 `TEXEL_WORKER_DIR` 指定。
- 执行缓存使用代码指纹、环境指纹、超时设置和已声明输入文件的哈希；`--no-cache` 强制重跑。`notebook.inputs` 声明 notebook 读取的数据文件，否则变化不会使缓存失效。
- 单个 notebook 的 kernel 顺序执行；超时会终止 kernel 及其子进程。

## Cell 指令

cell 开头可用 `#|` 单行指令（也可写在 `cell.metadata.texel`），优先级：`#|` > metadata > `texel.config.ts` 的 `notebook` 默认值。

```python
#| echo: false
print("代码隐藏，输出保留")
```

| 键 | 默认 | 作用 |
|---|---|---|
| `echo` | true | 是否显示代码 |
| `output` | true | 是否显示输出 |
| `eval` | true | `false` 则执行时跳过该 cell（并清空其旧输出） |
| `warning` | true | 是否显示 warning 文本（不影响错误） |
| `cache` | true | `false` 则整个 notebook 不缓存 |
| `label` `fig-cap` `tbl-cap` `tbl-style` | — | 给单个图/表输出编号、标题与表格样式（`three-line` / `normal`） |

重复或未知的指令会报错。

## 输出的渲染

每个输出按优先级选一种 MIME：`text/markdown` → SVG → PNG → JPEG → `text/latex` → `text/html` → `text/plain`。Markdown 输出会再走一遍 Texel 解析；HTML 会被净化，只有安全的表格被保留为表格；图片生成内容寻址的资源文件。交互式 widget / JS 不支持。

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)
