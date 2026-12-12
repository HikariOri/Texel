# M12　书籍分层引入验收

2026-12-13 · [ADR 0026](../../adr/0026-book-includes.md) · [同书对照与迁移](../../manual/09-publication.md#用-markdown-引入章和节)

## 结果

在编译器改动之前，[章节 CLI 用例](../../../crates/cli/tests/chapter_layout.rs)的 8 组测试全部失败。初次失败输出保存在本地忽略目录 `logs/red.log`。最终 10 组通过，包括父文件相对路径、图片解析、重排后编号变化、错误位置、无缓存与增量构建的一致性，以及失败时保留上次成功的输出。

[解析器测试](../../../crates/parser/tests/include.rs)核对 UTF-8 字节位置、CRLF、代码和数学块。[浏览器测试](../../../tests/browser/publication.spec.js)从 Part 目录进入章，点击跨章引用，再沿反链返回，并比较 TOML 和 Markdown 两种编排下的章页截图。[真实内核测试](../../../tests/m4/test_m4_notebook.py)核对未授权时拒绝执行、授权后结果为 42、源文件字节不变。首次测试发现错误缺失单元格 ID，修复后已核对单元格 ID 和第 3 行。

## 本机验证

| 命令 | 环境 | 结果 |
|---|---|---|
| `cargo fmt --all --check` | Windows | 通过 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows | 通过 |
| `cargo test --workspace --locked --offline` | Windows、WSL Arch Linux | 各 58 项通过，含已有 golden |
| `cargo build --bin texel --locked --offline` | Windows | 通过 |
| `python -m pytest tests -q --tb=short` | Windows | 28 项通过，含真实 ipykernel |
| `pnpm test` | Windows Edge | 23 项通过 |
| `texel check --project PATH` 和 `texel build --project PATH` | Windows | M11 和 [M12 示例](../../../tests/m12/fixtures/include)、examples/library、examples/textbook、site 均通过 |

WSL 使用已有临时离线依赖目录，通过 `--config target/m11-linux.toml` 指定。Windows 的目录联接、真实内核及浏览器测试在本机正常环境运行。未修改依赖或 golden，未运行远端 CI。

另从手册提取两份 Part 配置，在临时项目中分别运行无缓存构建。两次生成的 `ch-limits.html` 和 `ch-continuity.html` 逐字节一致。检查了 19 份改动文档的本地链接和标题锚点，均能找到目标。

## 范围

v2 书籍正文移除 `book.layout`，不生成旧节页或重定向。Notebook 通过 TOML 节表登记。博客、附录和 v1 项目的输出规则不变。下一阶段建议核实待办 03a、12、13、20 的文档和配置示例。
