# M0 技术预研报告

日期：2026-12-10。结论：核心技术原型（parser、nbclient、CSL、render、graph）完成本机验收；Windows/Linux 自动化配置已建立，远端 CI 尚未执行。没有进入 M1，也没有实现可用的 Texel CLI。

## 实际结果

| Spike | 实现与验收 | 证据 |
|---|---|---|
| parser | 独立 Rust scanner + pulldown-cmark 0.13.6；22 个测试，20+ fixtures；嵌套、UTF-8、CRLF、代码保护、表格 math、原始范围 | windows-rust.log、linux-rust.log；ADR 0002 |
| nbclient | 两 cells 共享 x=2 → 3；真实 PNG/Markdown MIME；未授权拒绝；执行错误；总超时终止 kernel/后代；Windows/Linux 各 4 项通过 | windows-notebook.log、linux-notebook.log；ADR 0003 |
| CSL | Hayagriva 0.10.1；中文 numeric、英文 APA golden、重复引用、page locator；两种 XML style roundtrip；namespace 安全回归；4 项通过 | windows-rust.log、linux-rust.log；ADR 0005 |
| render | KaTeX 0.19.1 / MathJax 4.1.3；各 20 公式；真实 Edge、拒绝外部请求、无渲染错误、输入锚点/编号不变 | windows-browser.log；ADR 0004 |
| graph | Cytoscape.js 3.35.1；1000 nodes/3000 edges；局部深度/类型筛选、≤300 nodes、实际鼠标点击与目标链接 | windows-browser.log；ADR 0004 |

原始 `.log` 验收日志已按 `.gitignore` 排除出版本库；当时均保存退出码并脱敏私有绝对路径。Rust 共 26 个集成测试；浏览器 3 个测试；Notebook 每平台 4 个测试。格式检查和主 workspace clippy 均通过。

## 关键实验发现与处置

1. GFM 会解码表格 `\|`，原始 offset 仍正确。LANGUAGE_SPEC 已明确从源 span 取得 TeX，不能从库事件 payload 复制。完整 AST 和 IR 留给 M1。
2. Windows `taskkill /T` 留下后代，替换为发送代码前绑定的 Job Object；Linux kernel 可另建 session，仅 killpg 不足，增加后代终止。两平台均以真实 PID 验证。此能力不是沙箱。
3. MathJax 组合包的 speech blob worker 违反 CSP；改为最小模块和本地字体，无需允许任意脚本或 CDN。语音/盲文未纳入当前实验。
4. OSV 实际发现 quick-xml 0.38.4 两项 DoS 公告。vendor citationberg 仅升级 quick-xml 到 0.42.0；旧版 namespace 测试失败、新版通过，原有 CSL golden 不变。原始代码及许可保留，替换条件写入 ADR。
5. 156 个锁定条目完成许可证元数据审查（包括本地补丁）。最终查询无上述 XML 漏洞；保留 paste、unsafe-libyaml 的停止维护公告。详见 [许可证审查](LICENSES.md) 和 [清单](dependencies.json)。这些告警不可在发布前忽略。

## 复现命令

依赖准备需要单独授权联网；本次已获授权。不要对用户 Notebook 执行这些测试路径以外的代码。

```powershell
# 准备：依赖获取，不是验收结果
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy
cargo fetch --locked --config net.offline=false
python -m venv .venv
.venv/Scripts/python -m pip install --require-hashes -r workers/python/requirements.lock
pnpm install --frozen-lockfile

# 验收：测试阶段不下载依赖
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
.venv/Scripts/python -m pytest tests -q --tb=short  # M0 时为 spikes/notebook，现已整合进 tests/
pnpm test
```

本机 Windows 使用已有 `stable` alias（实际 rustc 1.100.1）运行以上 Cargo 命令的 `cargo +stable` 形式，未假装下载了另一套 toolchain。Linux 实测 rustc 1.100.0 / Python 3.14.10；CI 指定 1.100.1 / 3.15.2。Linux Python 使用 `.m0-local/linux-venv/bin/python`，相同哈希锁文件；编译产物单独存放。

Windows 环境：NT build 26300、Ryzen 9 9950X3D、Node 25.1.0、pnpm 10.20.0、Python 3.15.2、Edge 158.0.4370.61。未做 PRD 性能基准，不由测试耗时推断 5s build 或 30fps 已满足。

## 已知限制

- CI YAML 已添加但没有远端运行证据，PR/提交未创建；不宣称 CI 已绿。Git 工作区初始规范本来未提交，未代替用户提交。
- 浏览器交互本次实测平台为 Windows，未验证 Linux 浏览器。
- parser 是保护区/fence/span 原型，尚无完整属性验证、错误恢复、AST→IR、编号、引用、图谱编译及发布逻辑。浏览器的编号与图数据是固定输入 fixture，不是完成了 M2/M5。
- Notebook 仅执行仓库测试内定义的可信代码，不是完整 worker 协议、持久信任、缓存、资源限额或 XSS 净化实现。进程生命周期措施不能隔离恶意 Python 权限。
- GB/T 内置 numeric 样式未在文中显示 page locator；APA locator 已验证。M3 必须按实际选定样式继续扩展 golden，不能自行拼接 locator。
- vendored citationberg 补丁需持续跟踪上游；停止维护告警及完整分发 notices 是后续发行门禁。第一方代码与文档采用 MIT，第三方内容保留原有许可。

## 下一阶段

M1 只做一个 Rust 垂直切片：配置读取 → 源 span/AST → 语义 IR → 单页安全 HTML → init/check/build CLI。先补 T01–T03 失败 fixture，实现属性错误和恢复、Markdown/数学环境、原始 TeX 保留。GUI、全局编号/引用、完整 Notebook、CSL 发布、图谱推导不提前混入。代码与 ADR/规范/fixture 同步进入待审 PR；先运行本次提供的 Windows/Linux CI。
