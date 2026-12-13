# M18　crates.io 分发评估

2026-12-13 · [待办 08](../../design/BACKLOG.md) · [ADR 0033](../../adr/0033-distribution.md) · [安装指南](../../manual/01-quickstart.md)

**建议暂缓 crates.io 发布。** 目前可以从完整源码仓库安装 CLI，或使用附有 worker、示例和三语手册的平台包。源码安装保留工作区的依赖覆盖，安装后的命令名是 `texel`。本轮未更改依赖、发布 crate 或查询线上名称归属。

## 打包阻塞项

Windows Cargo 1.100.1，分别运行 `cargo package --locked --offline -p 包名`。原始输出保留在本地忽略文件 `target/m18-cargo.log`。

| 包 | 结果 | 仅声明 path 的内部普通依赖 |
|---|---|---|
| texel-core | 8 个文件，打包与编译验证通过 | 无 |
| texel-parser | 退出 101 | texel-core |
| texel-render-html | 退出 101 | texel-core |
| texel-compiler | 退出 101 | texel-core、texel-parser |
| texel-cli | 退出 101 | texel-core、texel-compiler、texel-render-html |

四次失败都发生在清单验证。Cargo 明确提示打包时移除 path，要求依赖声明版本。所有包另有项目描述和文档或仓库地址缺失警告。`texel-compiler` 还通过开发依赖使用 `texel-render-html`。部分测试引用 crate 目录外的 fixtures，后续应在解包后单独验证测试。用 `cargo package --list` 核对过 core 和 render-html 的文件范围，core 未含根 LICENSE，render-html 列出了内嵌资源。文件列表本身无法证明可发布。

`cargo tree --locked --offline -i quick-xml` 显示 compiler 直接使用 0.42.0，Hayagriva 0.10.1 也通过本地 citationberg 0.7.0 使用同一版本。补丁在工作区根的 `[patch.crates-io]` 中，五个成员均未携带这份覆盖与 vendor 源码。仅补依赖版本无法保证安装者得到 [ADR 0005](../../adr/0005-csl-dependency-security.md) 验证的 XML 依赖树。

重新评估前需确认可从注册表独立解析的 CSL 路径，复跑文献 golden 和 XML 回归，核验包名与发布权限，补齐清单和许可材料。按 core、parser 与 render-html、compiler、cli 的依赖顺序验证打包。最终需从隔离环境用注册表版本安装并构建示例。

## 安装和资源

| 使用方式 | 实测结果 |
|---|---|
| `cargo install --path crates/cli --locked --offline --root 临时目录` | Windows 与 WSL Arch Linux 均安装成功，使用已有构建缓存。Windows 在安装目录构建 minimal-book 成功。无 worker 的静态 MathJax 报 E0002，设置 `TEXEL_MATH_WORKER` 指向已备好依赖的脚本后生成内联 SVG |
| 只取发行包中的 CLI | Windows ZIP 与 Linux tar.gz 均将可执行文件和教材移出解压目录，清空 PATH，构建 17 节、140 块，零警告。已保存的 Notebook 输出、书目、Cytoscape 脚本与许可、Hayagriva 通知均通过断言 |
| Windows 发行包与外部环境 | 在临时目录用本机 Python 和 Jupyter 内核，审阅并仅授权教材副本中的 ftc.ipynb，使用 `--execute --no-cache` 得到两次 0.841471。解压目录用 pnpm 10.20.0 离线安装，指定已有缓存，复用 9 个包，下载 0 个。Node.js 25.1.0 分别生成静态 MathJax SVG 与 KaTeX MathML |

原 M17 压缩包在新验收中首先缺少 package.json，见本地 `target/m18-red.log`。本轮补入该清单、pnpm-lock.yaml 与 workers/python/requirements.lock。未打包解释器、第三方模块、内核、用户缓存或信任记录。动态数学与静态 KaTeX 的阅读依赖见[数学渲染](../../manual/07-output-themes.md#数学渲染)。

## 许可核对

M0 记录了 104 个注册表 Rust 包，当前锁文件多 17 个。发行包改用 `cargo metadata --format-version 1 --locked --offline` 生成 THIRD-PARTY-LICENSES.md。含开发和平台依赖，共列出 121 个注册表包与一份本地补丁。所有包均有许可声明。roman-numerals-rs 3.1.0 声明 `0BSD OR CC0-1.0`，其包根没有独立许可文件，清单已标明。

Windows 包内 licenses/ 共 216 个文件，包括 citationberg 的两份许可、NOTICE 和补丁说明，Hayagriva 的 CSL 通知（CC BY-SA 3.0）及 Cytoscape 的 MIT 许可和来源说明。此次核对限于锁定源码的声明、包根文件和已知内嵌资源。未做在线公告查询、完整 SBOM 或法律审查。

## 本地回归

| 检查 | 结果 |
|---|---|
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows 通过 |
| `cargo test --workspace --locked --offline` | Windows 59 项通过。沙箱内不能建立 NTFS 联接，主机复跑通过 |
| `python -m pytest tests -q --tb=short` | Windows 67 项通过。沙箱内真实内核未在超时用例期限内启动，主机复跑通过 |
| `pnpm test`、`python scripts/sync_site_guides.py --check` | Edge 28 项通过，三语指南同步检查通过 |
| `texel check --project site`、`texel build --project site` | Windows 检查、构建和 WSL 检查均为 111 节、533 块、零警告 |
| `python scripts/package.py`、[发行包用例](../../../tests/m18/test_distribution.py) | 两平台各自用相同输入重复打包，字节一致，SHA-256 及许可链接核对通过。Windows 另核对 release ZIP 内 30 份手册文件 |

WSL 使用 Arch Linux Cargo 1.100.0 和本地离线源，直接运行发行包用例，未运行 Linux 完整 pytest。未运行 macOS 或远端 CI。下一阶段建议处理待办 19，完善 Rustdoc。
