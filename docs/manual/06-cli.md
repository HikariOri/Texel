# 06 命令行参考（Texel v2）

**简体中文** · [English](en/06-cli.md) · [日本語](ja/06-cli.md)

Texel v2 对外暴露标准 npm / pnpm 命令（`pnpm create texel`、`pnpm texel <cmd>` / `npx texel <cmd>`），底层自动调用当前平台的原生 `texel-engine` 二进制（支持 `TEXEL_ENGINE_BIN` 覆盖）。

| 命令 | 说明 |
|---|---|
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
