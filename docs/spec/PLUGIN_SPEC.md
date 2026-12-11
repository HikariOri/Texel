# Extension strategy
v1 声明式环境注册即必需扩展；编译器内置策略接口可替换但不承诺稳定 Rust ABI。第三方可执行插件后续。
```toml
[environments.identity]
title = "恒等式"
numbered = true
counter = "theorem"
style = "identity"
```
title 本地化显示，style 为安全 CSS class token；counter 必须存在，若环境既在 members 又在自身 counter 声明，两者一致；自定义属性通过 [environments.identity.attributes.name] type="string" 等定义（类型 string/bool/int，required 可选）；不能注入 HTML、JS 或任意 pass。未知环境错误。
内置 traits: SourceProvider::prepare(SourceRequest)->Prepared; SyntaxExtension::parse(TokenCursor)->AstNode; EnvironmentProvider::schema()->EnvironmentSpec; ExecutionProvider::execute(ExecRequest)->ExecResponse; OutputBackend::emit(ResolvedBook,staging)->Manifest; MathRenderer 见 COMPILER；GraphProvider::relations(BookIr)->Vec<Relation>。所有输出经 schema/路径/ID 验证；扩展不得绕过符号收集。注册名称冲突报错；执行顺序配置显式且稳定；pass 按 phase 约束 read/write，禁止编号后添加可编号对象。
未来插件 manifest {name,version,api_version,capabilities,entrypoint}; WASM 或独立进程，默认无文件/网络/执行权限；能力由用户授权；超时与资源限制，失败隔离。版本不兼容则拒绝加载。运行时插件、第三方 GUI、远程 registry 均非 v1。测试自定义环境无需改 Rust、未知属性、重复注册、无效 counter。
