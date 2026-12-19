# M45　Ink 终端与项目反馈

范围见 [ADR 0059](../../adr/0059-tui-project-panels.md) 和[任务清单](../tui/TODO.md)。首页第十项 tree 可由 ↑ 或 /tree 选中。配置向导仍在 P2。

## 实现与依赖

- Ink 7.1.1（MIT）按需加载，单会话挂载。已核对本地安装的运行时依赖许可，包括 MIT、ISC 与 MIT 或 CC0-1.0 双许可。Node 22+，React 19.2+。清单由 yaml 2.8.3（ISC）读取，Windows PTY 测试单独使用 pywinpty 3.0.2（MIT）。
- 保留原有数字键、三语搜索、父级选择和文件预演。书籍、分卷与附录依清单浏览，拒绝目录联接作为创建目标。无效清单保留书籍节点，由 check 诊断。
- 检查按严重度过滤，展示引擎的文件位置和关联信息。没有行列时显示原始字节范围。构建汇总只显示已进入的阶段，成功时统计页面和清单内容资源。没有引擎缓存命中数据。

## 本地验收

Windows ConPTY（Node 25.1.0）及 WSL Arch Linux PTY（Node 22.22.0）。两端均通过 21 项 Node 测试和四个实际终端会话。Linux 使用独立临时副本，以冻结锁文件安装。GitHub Actions 双平台已接入，尚未核实远端结果。

运行顺序如下。Windows 先在测试环境安装 pywinpty==3.0.2。

```sh
cargo build --locked -p texel-engine
pnpm --filter texel typecheck
pnpm --filter texel build
pnpm --filter texel test:build
pnpm --filter create-texel build
pnpm --filter texel test
python tests/m45/terminal.py
```

- 英文会话覆盖窄屏转宽屏、搜索执行文件树、取消向导、连续建博客、两次真实构建、预览停止与端口释放、错误过滤到空列表、失败构建和正常退出。
- 中文和日文会话检查缺失章节显示和 Ctrl+C。使用 NO_COLOR，Linux 额外比对退出前后的 termios 设置。
- 追加 15000 段 Markdown 后在编译阶段中断，验证退出码 130、旧产物标记保留、没有暂存或备份目录。取消发生在阶段边界，不会强杀编译进程。

## 排障记录

初始测试编译报 TS2305（尚无 projectTree、filterDiagnostics、stageClock）。菜单新增第十项后旧的循环断言报 9 !== 8，已更新。手工切换输入模式曾在 Windows 报 setRawMode EPERM，改由 Ink 常驻管理。Windows 沙盒限制创建测试目录联接，沙盒外复测通过。Linux 首次集成测试缺少 create-texel/dist/cli.js，补建后 21/21 通过。

本轮未改 Rust 或浏览器渲染协议，未重跑 Rust 全套和浏览器套件。M44 第三方媒体在线复验另行跟踪。
