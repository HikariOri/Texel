# ADR 0051: 全前端三语 i18n 与两级作品语言配置（禁止单书内多语混排）

- **状态**：Accepted
- **日期**：2026-12-17
- **关联**：[ADR 0050](0050-v2-rust-engine-and-node-ssg.md) · [M41 PLAN](../milestones/m41/PLAN.md) · [CONFIG_SPEC](../spec/CONFIG_SPEC.md) · [IR_SPEC](../spec/IR_SPEC.md)

## 背景

Texel v2 已确立「Rust 纯数据编译引擎 + Node.js/React 19 SSG 前端渲染层」边界（ADR 0050）。在实际多语言站点（例如同时包含中文、英文、日文三语指南与教材的官网 `site/`）中，存在两项需求：

1. **三语前端完整适配（`zh-CN` / `en` / `ja`）**：不仅导航栏、按钮与数学环境名需要三语适配，结构化编号前缀（`第 {n} 部分 / Part {n} / 第 {n} 部`、`第 {n} 章 / Chapter {n} / 第 {n} 章`、`附录 {n} / Appendix {n} / 付録 {n}`）、文章字数与阅读时间、知识图谱工具栏与预览面板、搜索弹窗、悬停预览、灯箱、代码复制按钮等全部面向读者的文本都需要按语言渲染。
2. **两级语言配置与单书单语约束**：
   - 全站默认语言由 `texel.config.ts` 的 `i18n.defaultLocale` 指定；
   - 单本书（`books/<slug>/index.md`）或单篇博客（`blogs/<slug>/index.md`）可单独通过 Frontmatter `lang` 覆写语言；
   - **一本书内部严禁混配多种语言**：Part 与单章必须与其所属书籍保持同一语言，避免目录、跨节编号前缀与 `<html lang>` 在同一本书内割裂。

## 决策

1. **所有面向读者的三语文案与结构化编号前缀统一归前端层**：
   - Rust 引擎（`texel-engine`）继续保持**零 HTML/CSS/JS 与零 UI i18n**；仅在 `WorkMetaV3` 中透传可选字符串字段 `lang: Option<String>`，并在 Hayagriva CSL 参考文献排版时按 `work.meta.lang ?? config.bibliography.locale` 选择文献语言。
   - Node.js SSG（`packages/texel/src/i18n.ts`、`pages.tsx`、`blocks.tsx`、`build.ts`）负责全部结构化编号前缀格式化（Part / Chapter / Appendix / Section / Equation / Environments / Figure / Table）、阅读时间文案以及按作品解析 `<html lang="...">` 和独立 `I18nContext`。
   - 客户端交互岛（`packages/texel/client/src/`：`<SearchPalette />`、`<HoverPreview />`、`<Lightbox />`、`<BackToTop />`、代码复制与知识图谱 `graph.ts`）统一读取 `<html lang>`，完整支持 `zh` / `en` / `ja` 三语。
2. **两级语言配置规则**：
   - **全局默认**：`texel.config.ts` 的 `i18n.defaultLocale` 应用于首页、书架、博客列表、归档、标签页、关于页、全站知识图谱，以及未声明 `lang` 的书籍与博客。
   - **作品级覆写**：
     - `books/<slug>/index.md` 允许可选 `lang`（非空 BCP-47 标签字符串，匹配 `^[A-Za-z][A-Za-z0-9_-]*$`），作用于整本书的书首页、全部 Part 页、全部单章/附录页与参考文献页。
     - `blogs/<slug>/index.md` 允许可选 `lang`，作用于该博客文章页。
   - **单书单语硬约束**：
     - `books/<slug>/<part>/index.md`（Part Frontmatter）与单章 `*.md`（Chapter Frontmatter）**禁止声明 `lang` 或 `locale`**。
     - 若检测到该键，Rust 引擎直接返回结构化错误 `E0002`（`key = "intra_book_lang_forbidden"`），明确提示作者改为在所属书籍的 `books/<slug>/index.md` 统一配置 `lang`。

## 影响

- **IR v3 向后兼容**：`WorkMetaV3.lang` 为可选字段（`skip_serializing_if = "Option::is_none"`），未声明时输出字节完全不变，无需提升 `schema_version`（维持 `3`）。
- **单一事实源**：同一多语言站点（如 `site/`）可原生同时呈现中文书、英文书与日文书，且每本书内部结构前缀、环境标签、`<html lang>` 与客户端交互岛语言完全一致。
