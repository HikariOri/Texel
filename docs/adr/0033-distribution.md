# ADR 0033　保留源码安装与平台发行包

2026-12-13 · 采纳 · [待办 08](../design/BACKLOG.md)

本轮暂缓 crates.io 发布。离线打包只有 texel-core 通过验证。其余四个包的清单缺少工作区依赖版本。即使补齐版本，当前依赖树仍依赖工作区根的 citationberg 覆盖。不得以移除 [ADR 0005](0005-csl-dependency-security.md) 的补丁换取打包成功。

支持从完整源码树执行 `cargo install --path crates/cli --locked --offline`。这条路径只安装 CLI。保留平台发行包作为需要示例、手册和 worker 的用户入口，随包提供现有 Node 和 Python 锁文件。解释器、第三方模块和内核由用户准备。静态公式与 Notebook 的信任及执行规则不变。

打包时从离线 Cargo 元数据汇总第三方依赖声明，包含目标平台和开发依赖，复制包根目录随附的许可证和通知。另列本地补丁、CSL 归属与内嵌 Cytoscape。历史审查记录留在 M0。完整判断依据及重评条件见[验收报告](../milestones/m18/REPORT.md)。
