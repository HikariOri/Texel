# 04 Notebook

在 `book.toml` 中把 `source` 指向 `.ipynb`（nbformat v4）即可。Markdown cell 与普通笔记语法相同，可写环境、公式、引用；code cell 渲染为代码块加输出。

## 默认行为：不执行

默认只读取 notebook 里**已有的输出**，不执行代码，也不回写 `.ipynb`。你可以在 Jupyter 里自行运行并保存，再用 Texel 构建。

## 执行

```
texel trust notes/ftc.ipynb --project my-notes     # 记录信任（基于项目根 + 文件内容 hash）
texel build --project my-notes --execute           # 通过外部 Python worker 执行
```

- 信任记录保存在 `.texel/trust.json`；notebook 内容一改就需要重新信任。未信任时 `--execute` 报 `E0501`。
- **信任不是沙箱**：被信任的代码拥有你的用户权限，只信任自己审阅过的 notebook。
- 执行需要可用的 Python 与 `ipykernel`（Texel 不会自动安装）。解释器与 kernel 在 `[notebook]` 配置；worker 位于发行包的 `workers/python`，也可用环境变量 `TEXEL_WORKER_DIR` 指定。
- 执行结果按「notebook 内容 + 解释器 + kernelspec + 声明的输入文件 hash + 选项」缓存；`--no-cache` 强制重跑。`inputs = [...]` 声明 notebook 读取的数据文件，否则变化不会使缓存失效。
- 单个 notebook 的 kernel 顺序执行；超时会终止 kernel 及其子进程。

## Cell 指令

cell 开头可用 `#|` 单行指令（也可写在 `cell.metadata.texel`），优先级：`#|` > metadata > `[notebook]` 默认值。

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
| `label` `fig-cap` `tbl-cap` | — | 给单个图/表输出编号与标题 |

重复或未知的指令会报错。

## 输出的渲染

每个输出按优先级选一种 MIME：`text/markdown` → SVG → PNG → JPEG → `text/latex` → `text/html` → `text/plain`。Markdown 输出会再走一遍 Texel 解析；HTML 会被净化，只有安全的表格被保留为表格；图片生成内容寻址的资源文件。交互式 widget / JS 不支持。

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)
