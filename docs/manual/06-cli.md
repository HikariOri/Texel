# 06 命令参考

```
texel <command> [options]
texel --help | --version
```

除 `init` 外，命令默认以当前目录为项目根，可用 `--project PATH` 指定。`--json` 让输出（含诊断）变为机器可读的 JSON。有错误诊断时退出码非 0。

| 命令 | 作用 |
|---|---|
| `texel init [PATH]` | 创建新项目；目标必须不存在或为空目录 |
| `texel check` | 解析、编号、解析引用并校验，不写输出 |
| `texel build` | 构建站点到 `project.output`（默认 `dist/html`） |
| `texel graph` | 查询知识图谱与反向链接 |
| `texel watch` | 监听源文件，增量重建 |
| `texel serve` | 本地预览服务器 |
| `texel trust <NOTEBOOK>` | 信任一个 notebook（相对路径） |

## check / build

```
texel check|build [--project PATH] [--renderer katex|mathjax] [--math-mode dynamic|static] [--theme NAME] [--execute] [--no-cache] [--json]
```

- `--renderer`：覆盖 `math.renderer`。
- `--math-mode`：覆盖 `math.mode`（`dynamic` 浏览器端离线渲染；`static` 构建期预编译，需要本机 Node.js 与 `workers/math/render_math.mjs`）。
- `--theme`：覆盖 `theme.name`（`default` / `github` / `newsprint` / `night` / `pixyll` / `whitey`）。
- `--execute`：执行已信任的 notebook（见第 04 章）。
- `--no-cache`：忽略执行缓存。
- 构建先写入 staging 目录并保留备份，成功后才替换输出，失败不会破坏旧产物；未改变的页面按内容 hash 增量复用（缓存在 `.texel/cache`，可随时删除）。

## graph

```
texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N]
            [--kind KIND] [--relation REL] [--include-contains]
            [--backlinks ID] [--json]
```

## watch

```
texel watch [--project PATH] [--debounce-ms MS] [--renderer ...] [--math-mode dynamic|static] [--theme NAME] [--no-cache]
            [--once] [--max-cycles N] [--json]
```

`--once` 构建一次后退出，`--max-cycles N` 构建 N 轮后退出（便于脚本与测试）。

## serve

```
texel serve [--project PATH] [--host 127.0.0.1] [--port PORT] [--watch]
            [--renderer ...] [--math-mode dynamic|static] [--theme NAME] [--json]
```

出于安全，只允许绑定回环地址（`127.0.0.1`、`localhost`、`::1`）。`--watch` 在源文件变化时重建。

## trust

```
texel trust notes/ftc.ipynb [--project PATH] [--json]
```

## 环境变量

| 变量 | 作用 |
|---|---|
| `TEXEL_WORKER_DIR` | 指定含 `texel_worker/` 的目录；默认在当前目录及可执行文件上级的 `workers/python` 中查找 |
| `TEXEL_MATH_WORKER` | 指定静态数学预编译脚本路径（默认查找 `workers/math/render_math.mjs`） |
| `TEXEL_NODE_BIN` | 指定静态数学模式使用的 Node.js 可执行文件（默认 `node`） |

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)
