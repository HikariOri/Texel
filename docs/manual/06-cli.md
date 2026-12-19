# 06 命令行参考（Texel v2）

**简体中文** · [English](en/06-cli.md) · [日本語](ja/06-cli.md)

Texel v2 对外暴露标准 npm / pnpm 命令（`pnpm create texel`、`pnpm texel <cmd>` / `npx texel <cmd>`），底层自动调用当前平台的原生 `texel-engine` 二进制（支持 `TEXEL_ENGINE_BIN` 覆盖）。

| 命令 | 说明 |
|---|---|
| `texel tui [--project <path>] [--locale <locale>]` | ↑ ↓ 或 1–9 选择，Enter 运行，q 退出。3 显示实时构建阶段和累计时间。5 初始化项目，6 新建书籍，7 新建章节。向导内输入 /q 取消，核对文件清单后输入 y 写入，直接回车取消。初始化沿用菜单语言，目录留空使用 --project。 |
| `pnpm create texel [dir]` | 零依赖脚手架初始化新项目（生成 `package.json`、`texel.config.ts` 与示例内容） |
| `texel init [dir]` | 在目标目录初始化 Texel v2 项目（支持 `--title`、`--locale`、`--parts`、`--force`、`--dry-run`） |
| `texel new book <slug>` | 创建书籍 `books/<slug>/index.md`（`--parts` 创建带 Part 模板） |
| `texel new part <book>/<part>` | 创建 Part 并追加至书入口 `parts` 列表 |
| `texel new chapter <book>[/<part>]/<name>` | 创建单文件原子章（`--notebook` 创建 `.ipynb`）并追加至 `chapters` |
| `texel new blog <slug>` | 创建 `blogs/<slug>/index.md`（自动保持 Frontmatter `title` 与 `#` 一致） |
| `texel dev` | 启动热更新开发服务器；改前端样式配置直接跳过 Rust 引擎，编译失败保留上次 `dist/` 并显示浮层 |
| `texel build` | 执行两阶段编译与 React 19 SSG 静态渲染，原子发布至 `site.output`（支持 `-j, --jobs <N>` 确定性并行编译、`--execute`、`--no-cache`、`--json`） |
| `texel preview` | 本地回环静态预览（支持 RFC 9110 HTTP Byte Range 视频分段读取） |
| `texel check` | 仅校验结构、Frontmatter、语法、引用与文献（支持 `-j, --jobs <N>`、`--json`、`--locale`、`--execute`） |
| `texel graph` | 导出全图或 `--focus <id> --depth <1-3>` 局部子图 JSON |
| `texel format <file>` | 中英文与数学排版自动格式化（预览 / `--check` / `--write`） |
| `texel trust <notebook>` | 显式授权受信任的 `.ipynb` 文件用于 `--execute` |

## 交互式工作流

```bash
pnpm texel tui --project . --locale zh-CN
```

首页显示当前目录名、配置文件是否存在，以及含 index.md 的书籍和博客目录数。按 ↑ ↓ 或数字定位，Enter 确认。完成、取消或失败后自动刷新。首页按 q 或 Esc 退出。

1. 选择 5 初始化。填写子目录名后，创建成功会自动进入新项目。留空使用当前项目目录。
2. 选择 6 新建书籍，再选 7 添加章节。用方向键选择书籍或分卷（如 algebra/part-1），Esc 返回首页。候选来自书籍清单，未列出的路径可手动输入。文件计划需输入 y 确认，/q 取消。
3. 选择 3 构建，再选 4 预览。也可选 2 启动热更新。服务启动后按 Enter 或 Esc 停止并返回首页。

目录统计不验证 Frontmatter，选 1 检查项目。脚本请直接调用对应子命令获取退出码。

宽屏按项目与创作分栏。按 j/k 下移或上移，? 切换帮助，/ 按命令、编号或译名搜索。搜索时用方向键选择，Enter 执行，Esc 清除搜索。选 8 为已有分卷书添加分卷，选 9 新建博客。输入标识和标题后核对文件清单。

### 浏览项目与排查错误

在 `texel tui` 首页输入 `/tree` 再按 Enter，或按 ↑ 选第十项。文件树按照清单展示分卷、章节和附录。带 `+` 的节点可按 Enter 新建分卷或章节，缺失项标有 `!`。Esc 返回。

按 1 再按 Enter 检查。用 1、2、3 配合 Enter 筛选全部、错误或警告。选中诊断按 Enter 查看完整消息及关联位置。首页按 3 再按 Enter 构建，结束时显示各阶段耗时，成功时列出页面数和内容资源数。Ctrl+C 在下一阶段前取消，发布开始后等待切换结束。
