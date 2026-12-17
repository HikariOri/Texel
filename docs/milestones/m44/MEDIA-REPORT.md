# M44-F　交互媒体与公式验收

范围仅含媒体和公式，博客元数据与个人资料另行实施。[Demo 源码](../../../examples/site/blogs/rendering-pipeline/index.md) 包含一个 Sketchfab 模型、四个 Desmos 平面图、一个 Desmos 三维图和一个 YouTube 播放器。示例保留原 ID，以实验说明替换占位文字，不引入外部头像。

## 本地结果（Windows）

旧引擎对七处嵌入均返回 E0103。新引擎构建成功。对比无嵌入首页与混合媒体文章，Edge 在首次加载时没有外部请求。逐项按 Enter 后各发起一次对应的请求。测试主动中止第三方请求，验证原始链接、打印和无 JS 回退。另用真实剪贴板读取 MathJax 与 KaTeX 的复制结果，仅归一化 Windows 换行。测试命令如下。

~~~sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
pnpm --filter create-texel build
pnpm --filter texel typecheck
pnpm --filter texel build
pnpm --filter texel test:build
pnpm --filter texel test
python -m unittest discover -s tests/m39
pnpm exec playwright test
~~~

Rust 共 55 项、Node 10 项、Python 5 项、Playwright 本地 11 项通过。Linux CI 未在此机器执行。

## 在线限制

设置 TEXEL_LIVE_EMBEDS=1 后运行 pnpm exec playwright test tests/m44 可额外检测平台控件。此次 Edge 访问 sketchfab.com、www.desmos.com（二维与三维）、www.youtube.com 均返回 net::ERR_TIMED_OUT。外部内容加载、模型旋转、函数图交互及视频播放仍需在可连接平台的环境中验证。
