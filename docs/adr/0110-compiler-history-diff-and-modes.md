# ADR 0110: 后端编译器符号历史对比与严格/宽松模式

- **状态**: 已采纳
- **日期**: 2026-12-30
- **关联规范**: `docs/spec/COMPILER_SPEC.md`, `docs/spec/CONFIG_SPEC.md`, `docs/spec/IR_SPEC.md`, `docs/manual/12-configuration.md`

## 背景

1. **ID 重命名后的陈旧引用缺乏上下文提示**：作者修改公式、定理、图、表或章节的显式 ID（例如将 `{#eq-euler}` 改为 `{#eq-fundamental-bridge-identity}`）而漏改某处 `@ref(...)` 或关系属性时，编辑距离（Levenshtein）无法匹配语义完全不同的新 ID，导致只能报孤立的 `E0201` 找不到目标。
2. **草稿写作与重构阶段缺乏宽松编译模式**：Texel 默认对全部语义、引用、文献、标题一致性和数学宏展开错误均阻断发布。在长文重构、跨章迁徙或草稿预览阶段，作者需要既能看到全部警告（含历史对比重命名提示），又能产出可预览站点的宽松模式，同时保留在 CI / 发布阶段强制执行的严格模式。

## 决策

### 1. 符号历史快照与重命名/删除对比（`.texel/cache/symbol-history.json`）

- 每次未指定 `--no-cache` 且编译成功时，`texel-engine` 将当前项目全部显式 ID 符号的确定性指纹写入 `.texel/cache/symbol-history.json`（仅记录项目根规范路径 SHA-256 哈希与项目内相对 POSIX 路径，禁止写入宿主机私有绝对路径；拒绝 `.texel`、`.texel/cache` 与快照文件上的符号链接/重解析点；损坏或版本不匹配的快照被静默忽略而不阻断编译）。
- 每个符号记录 `qualified_id`、`work_id`、`local_id`、`kind`、`source`、`title`、规范化语义内容哈希 `content_hash`（如去多余空白的公式 TeX、环境/表格/图/节正文指纹）以及同文件同类型序号 `kind_ordinal`。
- 发生 `E0201`（`@ref(...)`、`depends_on`、`of`、`related_to` 找不到目标）时，对比上次快照与本次新增符号集合，按确定性四级策略匹配：
  1. 同作品、同类型且 `content_hash` 精确一致；
  2. 跨作品、同类型且 `content_hash` 精确一致；
  3. 同源文件、同类型且非空 `title` 一致；
  4. 同源文件、同类型且 `kind_ordinal` 唯一一致（覆盖改 ID 同时微调正文的常见编辑）。
- 命中唯一重命名候选时，发出结构化诊断键 `unresolved_reference_renamed`（附 `target`、`renamed_to`、`kind`、`source` 参数），并在 `related` 中附加 `symbol_renamed_here` 指向新定义位置（含 1-based 行列号）；若旧符号存在但无匹配新增符号，发出 `unresolved_reference_removed`（附 `previous_source` 及近似候选建议）；多候选内容并列时列出排序后的候选列表而不误猜。
- 编译失败或处于宽松模式且仍存在 `E0201` 时，保留既有历史基线不覆盖，确保连续修改与校验期间重命名提示持续有效，直到陈旧引用全部修复。
- **确定性不变量**：历史快照仅丰富诊断输出，绝不改变 `site-ir.json`、`graph.json`、`search.json`、`assets-manifest.json` 的任何字节；传入 `--no-cache` 时完全跳过历史读写。

### 2. 编译器严格模式与宽松模式（`compiler.mode` / `--strict` / `--loose`）

- 在 `texel.config.ts` 新增编译器层配置 `compiler?: { mode?: 'strict' | 'loose' }`（默认 `'strict'`），提取并透传至 `EngineConfig.compiler.mode`。
- 在 `texel build`、`texel check`、`texel dev`（及底层 `texel-engine compile` / `check`）新增互斥选项 `--strict` 与 `--loose`，用于临时覆盖配置文件中的 `compiler.mode`（同时传入二者报 `E0002` 并返回退出码 `2`）。
- 模式语义分级：
  - **严格模式（`strict`，默认）**：所有 `E0xxx` 诊断保持 `error` 并阻断发布；规范定义的非阻断建议警告（`W0203` ID 前缀提示、`W0601` `depends_on` 依赖环）保持 `warning`。
  - **宽松模式（`loose`）**：
    - 以下可恢复的写作/语义错误降级为 `warning`（保留原诊断码与历史对比提示，不阻断构建）：未知 Frontmatter 键（`E0002/unknown_frontmatter_key`）、重复/非法块属性（`E0102`、`E0103`）、标题/H1 不一致与博客缺失 H1（`E0105/title_mismatch`、`missing_blog_h1`、`heading_mismatch`、`duplicate_chapter_h1`）、编译期数学宏展开错误（`E0107`，保留未展开原 TeX）、未解析交叉引用与关系目标（`E0201`）、证明 `of` 目标类型不匹配（`E0204`）、无编号对象使用 `format="number"`（`E0205`）、缺失参考文献条目（`E0401`，同作用域内其余合法引用仍正常经 Hayagriva 格式化）。
    - 为保证渲染安全且无断链：未解析的 `@ref(...)` 输出 `ResolvedRefItemV3 { availability: "unresolved" }`，前端渲染为 `<span class="tx-ref tx-unavailable tx-ref-unresolved">`，缺失文献输出空 `anchors` 的回退 `Citation` 节点并渲染为 `<span class="tx-cite tx-unavailable tx-cite-unresolved">`。
    - **永不降级的硬错误**：安全与路径防护（`E0003` 符号链接/路径越界/I/O）、配置与清单结构错误（`E0002` 如缺失 Frontmatter、`parts`/`chapters` 冲突、宏循环定义）、语法结构破损（`E0101` 未闭合块、`E0104` 非法嵌套、`E0106` 废弃 `\include`）、重复/非法 ID（`E0202`、`E0206`）、计数器配置错误（`E0301`）、重复 BibTeX 键（`E0402`）、未授权/失败 Notebook（`E0501`/`E0502`/`E0505`）以及非法/不安全资产与 SVG（`E0701`/`E0702`）。

## 影响

- 所有诊断文本本地化（`zh-CN`、`en`、`ja`）保持完全位于 `packages/texel/src/i18n.ts`，`texel-engine` 仍为零 HTML/CSS/UI i18n 的纯数据 Rust 引擎。
- 现有默认构建与全部历史测试行为保持 100% 向后兼容。
