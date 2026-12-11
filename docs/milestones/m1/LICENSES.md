# M1 新增依赖与内置资产许可审查

日期：2026-12-10。在 M0 已有锁定的 494 条依赖基础上，M1 仅从本机已缓存的 crates.io 注册表中离线锁定了 17 个 Rust 依赖（用于 TOML 解析、JSON 序列化与 SHA-256 哈希），并在 `crates/render-html/assets/katex/` 内置了 KaTeX 0.19.1 运行时静态资源（来自已锁定的 `pnpm-lock.yaml`）。

## M1 新增 Cargo.lock 依赖

| Crate | 版本 | 声明许可 |
|---|---|---|
| block-buffer | 0.12.2 | MIT OR Apache-2.0 |
| const-oid | 0.10.3 | Apache-2.0 OR MIT |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| digest | 0.11.3 | MIT OR Apache-2.0 |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 |
| libc | 0.2.191 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 |
| sha2 | 0.11.3 | MIT OR Apache-2.0 |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| winnow | 1.0.5 | MIT |
| zmij | 1.0.23 | MIT |

## 内置静态资源

- **KaTeX 0.19.1**（MIT）：`katex.min.js`、`katex.min.css`、`fonts/*`（60 个 `.woff2`/`.woff`/`.ttf` 字体文件）与上游 `LICENSE` 嵌入 `texel-render-html` 二进制并在发布时输出到 `dist/html/assets/katex/`，运行时不依赖 Node.js 或网络。
- 以上 17 个新增 crate 均已于本机注册表离线核对 `Cargo.toml` 声明许可，无 copyleft 或未知许可；尚未对这 17 个新增 crate 执行联网 OSV 查询，待后续授权联网或 CI 阶段统一复查。M0 既有依赖及三项停止维护告警仍以 [M0 依赖许可清单](../m0/LICENSES.md) 为准。
