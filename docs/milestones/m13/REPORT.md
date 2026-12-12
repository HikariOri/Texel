# M13　配置与命令参考验收

2026-12-13 · [决策](../../adr/0027-verified-reference.md) · [任务](TASKS.md) · [配置参考](../../manual/02-project.md) · [命令参考](../../manual/06-cli.md)

## 发现与修复

[最初的验收](../../../tests/m13/test_reference.py)有 4 项失败，1 项通过。旧手册没有完整的用法块和两种编号配置，且 `create --book --collection` 意外写入书籍。原始失败记录经路径脱敏后保存在忽略文件 `red.log`。补充的 Rust 参数测试复现了问题。现在 `--collection` 只允许与 `--blog` 同用，其他根类型在写文件前失败。

命令参考与 9 条业务子命令的帮助逐项比较长选项，共用的帮助和版本参数另列。测试在临时目录运行创建、添加、检查、选书发布、单次监听、图谱查询和参数冲突示例。手册中的最小书籍和两段公式配置由测试直接读取，分别交给实际 CLI 构建。

[两章样例](../../../tests/m13/fixtures/equations)中第一章末条公式的编号分别为 1.3、1.2.1、E1-3。第二章引用同步更新，锚点始终为 `eq-last`。未编号公式仍有 ID，编号为 null，不占用计数。无效配置返回 E0301，原 manifest 不变。

[浏览器验收](../../../tests/browser/publication.spec.js)实测动态 MathJax 与动态 KaTeX 请求 CDN。静态 KaTeX 仍请求样式、字体和复制脚本。静态 MathJax 没有发起 CDN 请求。测试拦截浏览器请求并使用本地锁定资源响应，不验证公网连通性。

## 本机验证

| 命令 | 环境 | 结果 |
|---|---|---|
| `cargo fmt --all --check` | Windows | 通过 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows | 通过 |
| `cargo test --workspace --locked --offline` | Windows、WSL Arch Linux | 各 59 项通过 |
| `cargo build --bin texel --locked --offline` | Windows | 通过 |
| `python -m pytest tests -q --tb=short` | Windows | 34 项通过，含真实 Jupyter 内核与 6 项 M13 用例 |
| `pnpm test` | Windows Edge | 27 项通过，含 4 项新增组合 |
| `texel check --project PATH` 与 `texel build --project PATH` | Windows | site、examples 下的 demo、library、textbook、article、posts 及 M13 公式样例均通过 |
| `texel build --project PATH --renderer mathjax --math-mode static --no-cache` | Windows | site 与 examples/demo 均通过，验证后恢复默认构建 |

WSL 使用已备好的临时离线依赖目录，通过 `--config target/m11-linux.toml` 指定。Windows 的目录联接、浏览器和真实内核测试在本机正常环境运行。没有下载依赖、修改 golden、发布站点或运行远端 CI。

## 范围

本轮不扩展编号语言，不改变公式默认模式。公式起始值、逐行独立编号和手写单条编号仍无对应字段。发行包中包含静态 worker 脚本，使用时另需 Node.js 和数学依赖。发行流程本轮仅核对打包脚本。待办 03b 的全量翻译、22 和 21 的示例重整及持续验收另行开展。
