# Notebook
支持 nbformat v4 的 Markdown/code/raw cells；raw 默认文本显示或跳过 warning，不执行。默认读取已有 outputs，不执行、也不回写 ipynb；--execute + 本地信任记录才启动。用户可设系统 Python、venv、Conda/uv 路径及 kernelspec；不自动安装依赖。信任绑定项目规范根路径、Notebook 相对路径及按顺序计算的代码单元格指纹（ID、原始源码、有效 eval）。代码变化后须重新运行 texel trust。未授权执行报 E0501。
## Worker
Rust spawn configured python -m texel_worker；stdin/stdout 单次 UTF-8 JSON line，stderr 日志；不得 shell 插值。协议：
```json
{"version":1,"op":"execute","request_id":"r1","notebook":"notes/integral.ipynb","cwd":"notes","kernel_name":"python3","timeout_sec":120,"total_timeout_sec":600}
```
响应 {"version":1,"request_id":"r1","status":"ok","cells":[{"cell_id":"c1","outputs":[{"kind":"display_data","data":{"text/plain":"42"}}]}],"diagnostics":[]}。大型 binary base64 限额 32 MiB/输出、128 MiB/Notebook；超限 E0505。worker 校验 schema、路径；NotebookClient 顺序执行，独立 Notebook 独立 kernel；中断与超时关闭 kernel 并终止子进程树（Windows job object/Unix process group spike）。防 stdout 协议污染。失败不缓存、不覆盖旧产物。allow_errors 默认 false。
## Cell 配置
优先级 cell 开头 #| YAML 单行标量 > cell.metadata.texel > project notebook defaults；重复、未知项报错。echo/output/eval/warning/cache bool 默认 true,true,true,true,true；label、fig-cap、tbl-cap、tbl-style（`three-line` | `normal`）可选。eval=false 通过执行副本替换对应 cell 为 no-op，清空其旧输出，后续 cell 不得假定其变量存在；未执行模式读取存量 outputs，eval 不自动清空。echo=false 仅隐藏代码，output=false 隐藏输出且不注册其引用对象；warning=false 仅隐藏 warning 文本，不隐藏执行错误；cache=false 整个 notebook 不缓存。禁止 label 对多个输出产生歧义：一个可编号图或表才接受 label，多图需显式 group Markdown MIME。
## MIME
优先 text/markdown→image/svg+xml→image/png→image/jpeg→text/latex→text/html→text/plain（每个 display bundle 只挑一种）；文本 Markdown 走 parser 可含定理/引用；图像生成 content hash asset、caption label 转 Figure；HTML 净化，只有安全 table 转 Table，否则非编号 HTML/text 降级；text/latex 作为 display math，移除最外层标准 delimiter；stream stdout/stderr 为文本；error traceback 为诊断。交互 widget/JS 不支持，使用 text/plain 或 warning。display_id update、clear_output 以 nbclient 最终结果为准。Markdown 附件引用 attachment: 解析为 assets。
## Cache
执行缓存键包含代码指纹、eval 序列、worker 返回的环境指纹、已声明的输入路径和内容哈希、单元格与总超时。外部未声明依赖不可保证复现；提供 --execute --no-cache（CLI 扩展）并明确提示。仅缓存成功输出，不缓存授权；不依赖 cell 粒度。测试真实 kernel 共享状态、跳过、超时、失败、PNG/Markdown/HTML XSS、离线缓存命中、环境/数据变更。

## v2 书籍正文

Notebook 通过 TOML 的节表登记，章页使用节表的 ID 和标题生成 H2。Markdown 单元格内小标题从 H3 开始，标题错误定位到单元格和行。Markdown 引入指令不能加载 Notebook。读取已保存输出、信任、执行和缓存遵循上述规则。

启动器通过内部环境变量 `TEXEL_WORKER_LANG` 传入已选的诊断语言（`zh`、`en` 或 `ja`）。Python worker 读取后立即移除该变量，避免传给内核。协议版本与字段不变。异常类型和异常原文保持不变，语言选择不改变信任或执行条件。
