# 前端主题技能迁移指南

这份指南可以单独复制到其他项目。技能供开发工具读取，网站运行和 CI 构建均不需要安装它们。

## 按任务选技能

| 技能 | 使用时机 | 本轮应产出的结果 |
| --- | --- | --- |
| visual-design-foundations | 拿到参考截图，开始排版前 | 用像素标出容器宽度、栏距、字号、行高、边框和颜色 |
| design-system-patterns | 新增主题、明暗模式或多套皮肤共存 | 定义语义颜色、主题作用域和复用组件，列出切换后应保留的状态 |
| interaction-design | 导航、展开、筛选、悬停和主题切换 | 列出键盘、触屏、焦点、反馈时长和减少动态效果时的表现 |
| impeccable | 第一次真机截图后和交付前 | 用 critique 评审层级，用 audit 查可访问性，用 typeset、layout、animate 逐项修正，复测同一视口 |

若项目已有 frontend-design，可用它探索原创方向。有明确参考图时优先遵照参考图，不要求每次都做风格探索。theme-factory 可用于比较配色，canvas-design 适合静态视觉稿，两者均为可选项。

## 在另一台机器复现

下面是本次使用的公开仓库和固定提交。先审阅目标目录中的 SKILL.md、脚本和许可。使用 Codex 自带的 skill-installer，不需要把第三方代码提交到产品仓库。已有同名目录时先比对版本，安装器不会覆盖。

~~~powershell
$root = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $HOME '.codex' }
$installer = Join-Path $root 'skills/.system/skill-installer/scripts/install-skill-from-github.py'
python $installer --repo wshobson/agents --ref ec7a90c03fcb6a453bf79e14de611b23d04c1c53 --path plugins/ui-design/skills/visual-design-foundations plugins/ui-design/skills/design-system-patterns plugins/ui-design/skills/interaction-design
python $installer --repo pbakaus/impeccable --ref ba1ff6f68a9f5ac8b0ef3275214765a0ec41a83f --path .agents/skills/impeccable
Get-ChildItem (Join-Path $root 'skills') -Directory | Select-Object Name
~~~

在 macOS 或 Linux 上用 python3 调用相同脚本，默认路径为 ~/.codex/skills/.system/skill-installer/scripts/install-skill-from-github.py。换项目但沿用同一 Codex 用户目录时，无需重复安装。打开新对话确认四个名称都可用。无需开启项目钩子。

源码可查阅 [UI Design](https://github.com/wshobson/agents/tree/ec7a90c03fcb6a453bf79e14de611b23d04c1c53/plugins/ui-design/skills) 与 [Impeccable](https://github.com/pbakaus/impeccable/tree/ba1ff6f68a9f5ac8b0ef3275214765a0ec41a83f/.agents/skills/impeccable)。

## 可直接复制到 AGENTS.md 的工作约定

> 实现主题前，先用 visual-design-foundations 分析参考图，记录目标视口、组件位置和尺寸。区分浏览器外框和网页区域。用 design-system-patterns 限制样式作用域，保留网站现有数据、路由与可访问性。用 interaction-design 检查鼠标、键盘、触屏和减少动态效果模式。用真实浏览器截取同尺寸页面，使用 impeccable 做视觉评审，修正后重新截图。交付时附截图、执行的测试、仍有差异的地方。没有数据的模块应省略或展示空状态。

## 复查清单

- 以参考图原尺寸、1440、820、375 CSS 像素分别检查。对比导航基线、首屏信息量、头像大小、正文行长和卡片间距。
- 同时测试浅色与深色、长标题、无头像、无文章、单条和跨年数据。检查页面滚动宽度不超过视口。宽表格和日历可在自己的容器内滚动。
- 用 Tab、Enter、方向键操作；检查焦点和锚点不会被固定导航覆盖。验证主题切换后输入、阅读位置和选项仍可用。
- 对每个问题记录页面、视口、预期、实测和修改后截图。把稳定的行为写进浏览器测试，避免依赖机器字体造成的逐像素差异。
