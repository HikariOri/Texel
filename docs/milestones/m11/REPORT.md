# M11 按章编排验收

2026-12-13 · [ADR 0025](../../adr/0025-chapter-layout.md) · [操作与迁移](../../manual/09-publication.md#一章一页)

## 覆盖范围

[CLI 集成测试](../../../crates/cli/tests/chapter_layout.rs)最初有 3 组失败，旧编译器报 E0002，无法识别新清单。后续补测发现并修正了无效结构引发的连带引用错误、反链位置变化导致的多余重建、临时 ID 冲突、重复节 ID 的源位置和导言重复进入图谱等问题。原始本地记录保存在忽略目录 `logs/`。

最终 6 组测试比较两种写法的章页面，保留真实反链来源文件名。相同输入的增量和无缓存构建按 manifest 逐字节比较。标题冲突检查 Markdown 行与清单字节范围，并检查上次成功的产物保持不变。[浏览器验收](../../../tests/browser/publication.spec.js)使用[两章示例](../../../tests/m11/fixtures/chapters)实测三级目录、跨章跳转、页内高亮与返回来源。

## 本机验证

| 命令 | 环境 | 结果 |
|---|---|---|
| `cargo fmt --all --check` | Windows | 通过 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows | 通过 |
| `cargo test --workspace --locked --offline` | Windows、WSL Arch Linux | 各 52 项通过，含既有 golden |
| `cargo build --bin texel --locked --offline` | Windows | 通过 |
| `python -m pytest tests -q --tb=short` | Windows | 27 项通过，含真实 ipykernel |
| `pnpm test` | Windows Edge | 22 项通过 |

Windows 使用 Rust 1.100.1 工具链。受限环境无法可靠创建目录联接、启动 Edge 和在限时内启动真实内核，已在本机正常环境复跑。WSL 使用发行版 Rust 工具链（Cargo 1.100.0），本地索引缺少锁定的 serde 版本，使用 Windows 缓存通过 `cargo vendor --locked --offline` 生成临时目录源，并用 Cargo 的 `--config` 参数指定它。未更新依赖或 golden，未运行远端 CI。

## 边界

仅 v2 显式选择 `layout = "chapter"` 的 Markdown 正文启用。旧 URL 无自动重定向。下一阶段建议处理待办 15、18 的文件引入与编排顺序。
