# Instructions for implementation agents
1. 先读 README、docs/design（PRD、ARCHITECTURE、ROADMAP）与 docs/spec 中的相应规范；项目是纯 CLI，勿直接堆 UI。
2. 每次只实现当前 milestone 的垂直切片；在实际仓库创建 ADR、任务清单与验收测试；代码与文档同 PR。遇冲突，以语法/配置/IR 各权威文档为准；不猜未规定行为，记录 ADR 后修改规范和 fixture。
3. Rust 核心不依赖 GUI，所有编号、引用、图谱由编译器产生；不以 HTML 字符串作为 AST，不使用全局 regex 替换 Markdown。用强类型、Result、span；不可 panic 于用户输入。
4. 开发时可按需联网查阅资料、核实信息和获取依赖。不修改用户源，不自动执行未信任 notebook，不将 Python 权限称为沙箱。保护项目根、净化 HTML/SVG、关闭任意脚本。不要把 token/绝对私有路径写进日志。
5. 版本与依赖锁定、许可证审核；只依据真实集成测试宣布验证通过。无需实现未指定功能，不创建空壳 crate，不用 mock 代替真实 Notebook 验收。
6. 每次实现先加 failing fixture，再通过 unit/integration/golden，Windows/Linux CI；保留失败输出，稳定排序，字节级确定性；不盲改 golden。完成后列出变更/测试命令/结果/限制/下一 milestone。
7. 建议命令 cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test --workspace; pytest; pnpm test; pnpm build。仅对已存在模块运行，不伪造成功。规范位于 docs/spec，手册位于 docs/manual；修改行为时同步更新二者与 ADR。
