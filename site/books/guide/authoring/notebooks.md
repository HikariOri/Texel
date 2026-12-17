---
id: ch-notebooks
---

# Jupyter Notebook 与安全执行

简体中文 · @ref(guide-en::ch-notebooks, text="English") · @ref(guide-ja::ch-notebooks, text="日本語")

将书籍的章节文件或博客文章保存为 `.ipynb`（nbformat v4），并在书籍 `index.md` / Part `index.md` 的 `chapters` 列表中引用该路径（如 `ftc.ipynb`），即可把 Jupyter Notebook 作为一等文档源编译进站点。Markdown 单元格支持与 `.md` 完全一致的数学环境、公式、交叉引用与文献语法（首个 `#` 作为章标题，`##` 作为节标题）；代码单元格则由 Shiki 自动进行语法高亮并渲染对应输出（完整运行效果见 @ref(notes::sec-ftc)）。

## 安全优先：默认绝不自动执行 {#sec-nb-safe-default}

构建默认只读取 `.ipynb` 文件中**已保存的输出**，不会启动 Python 进程，也不会回写修改原始 `.ipynb` 文件。因此你可以放心地在 CI 或本地直接构建他人共享的笔记本。

只有当作者显式信任并传入 `--execute` 时，Texel 才会通过外部 Python worker 执行代码单元格：

```bash
# 第一步：审阅代码后登记信任（绑定项目根、相对路径和代码指纹）
pnpm exec texel trust books/notes/analysis/ftc.ipynb --project site

# 第二步：启用执行模式构建
pnpm exec texel build --project site --execute
```

::: remark
**安全提醒**：信任记录保存在 `.texel/trust.json`，更换路径或修改代码单元格的内容、顺序、ID 或执行开关后需要重新运行 `texel trust`，否则 `--execute` 会以 `E0501` 中止。**信任机制并非沙箱**——被信任的 Notebook 代码拥有当前用户的系统权限，请仅信任自己审阅过的代码。
:::

## 执行环境与缓存机制 {#sec-nb-cache}

- **依赖要求**：执行模式需要本机具备 Python、worker 依赖和可用的 Jupyter 内核（Texel 不会自动联网安装）。解释器路径与内核名可在项目根 `texel.config.ts` 的 `notebook` 字段中配置；worker 位于仓库的 `workers/python/`，也可通过 `TEXEL_WORKER_DIR` 环境变量指定。
- **进程与超时保护**：单个 Notebook 内的单元格按顺序在同一内核中执行，超出 `timeoutSec` 或 `totalTimeoutSec` 时会自动终止内核及其整个进程树。
- **内容寻址缓存**：执行结果按代码指纹、环境指纹、超时设置和 `inputs` 声明的数据文件哈希进行缓存；传入 `--no-cache` 可强制重跑。若 Notebook 读取外部 CSV/JSON 数据，请在 `texel.config.ts` 的 `notebook.inputs` 中声明这些路径以便数据更新时自动失效缓存。

## 单元格指令（`#|`） {#sec-nb-directives}

代码单元格开头支持 `#|` 单行指令（也可写在 `cell.metadata.texel` 中），生效优先级为：`#|` > `cell.metadata.texel` > `texel.config.ts` 的 `notebook` 默认值。重复或未知指令将触发 `E0102` / `E0103`。

```python
#| echo: false
#| label: fig-nb-riemann
#| fig-cap: "复合中点黎曼和近似余弦积分"
# 仅展示输出结果，隐藏源码
```

::: table {#tbl-nb-directives caption="Notebook 单元格常用指令一览"}
| 指令键 | 默认值 | 作用说明 |
|:---|:---:|:---|
| `echo` | `true` | 是否在页面中展示代码源码 |
| `output` | `true` | 是否渲染该单元格的运行输出 |
| `eval` | `true` | 设为 `false` 时在 `--execute` 模式下跳过执行并清空旧输出 |
| `warning` | `true` | 是否显示 stderr 中的警告文本（不影响报错） |
| `cache` | `true` | 设为 `false` 时禁用整个 Notebook 的执行缓存 |
| `label` / `fig-cap` / `tbl-cap` | — | 为单图或单表输出赋予可交叉引用的显式 ID 与标题 |
:::

## 输出 MIME 优先级与净化 {#sec-nb-mime}

每个输出按以下优先级择一渲染，确保确定性与安全性：

1. `text/markdown`（会再次经过 Texel 完整解析）
2. `image/svg+xml`（经 SVG 净化后转为内容寻址资源，支持灯箱放大）
3. `image/png` / `image/jpeg`（转为内容寻址资源，支持灯箱放大）
4. `text/latex`
5. `text/html`（经白名单净化，仅保留安全表格等结构，剥离脚本与危险样式）
6. `text/plain`

交互式 Jupyter widget 与任意前端脚本不会执行，并会在编译时给出 `W0502` 警告。
