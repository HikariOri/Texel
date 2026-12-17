# M41 规划：前端三语全量适配（zh-CN / en / ja）与作品级语言配置

- **状态**：Completed ✓（见 [REPORT.md](REPORT.md)）
- **关联 ADR**：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md) · [ADR 0051](../../adr/0051-v2-trilingual-i18n-and-work-locale.md)
- **关联规范**：[CONFIG_SPEC](../../spec/CONFIG_SPEC.md) · [IR_SPEC](../../spec/IR_SPEC.md) · [NUMBERING_SPEC](../../spec/NUMBERING_SPEC.md) · [GRAPH_SPEC](../../spec/GRAPH_SPEC.md)

---

## 1. 目标与核心约束

1. **全前端三语完整适配（`zh-CN` / `en` / `ja`）**
   - 全部面向读者的结构化编号前缀与界面文案统一由 Node/React 前端层（`packages/texel/src/i18n.ts` 与 `packages/texel/client/`）按当前页面语言渲染，**Rust 引擎继续保持零 UI i18n 与零 HTML/CSS/JS**。
   - 必须完整覆盖三语的结构与界面元素：
     - **结构化编号前缀**：
       - Part：`第 {n} 部分`（`zh-CN`） / `Part {n}`（`en`） / `第 {n} 部`（`ja`）
       - Chapter：`第 {n} 章`（`zh-CN`） / `Chapter {n}`（`en`） / `第 {n} 章`（`ja`）
       - Appendix：`附录 {n}`（`zh-CN`） / `Appendix {n}`（`en`） / `付録 {n}`（`ja`）
     - **数学环境与对象标签**：全部 18 种内置环境（`definition`、`theorem`、`lemma`、`corollary`、`proposition`、`axiom`、`property`、`remark`、`example`、`exercise`、`solution`、`proof`、`algorithm`、`conjecture`、`counterexample`、`notation`、`assumption`、`identity`）、图（`图` / `Figure` / `図`）、表（`表` / `Table` / `表`）、公式与全部交叉引用标签格式。
     - **页面壳层与交互岛**：顶栏导航、搜索按钮与 `<SearchPalette />`、`<HoverPreview />`、`<Lightbox />`、`<BackToTop />`、代码复制按钮、博客阅读时间与字数文案、目录/大纲、上一章/下一章、参考文献/反链标题，以及**知识图谱页工具栏、状态栏与预览面板**（补齐 `renderGraphPage` 与 `client/src/entries/graph.ts` 的完整三语支持）。

2. **两级语言配置：全局默认 + 单作品覆写（书内禁止多语混排）**
   - **站点全局默认**：`texel.config.ts` 的 `i18n.defaultLocale` 控制全站首页、书架、博客列表、归档、标签、关于页、全局知识图谱，以及未单独声明语言的书籍/博客。
   - **单作品覆写**：
     - **单本书**：在 `books/<slug>/index.md` 的 YAML Frontmatter 中允许可选声明 `lang`（例如 `lang: en`、`lang: ja`、`lang: zh-CN` 或 `i18n.locales` 中注册的自定义语言），整本书（书首页、Part 页、全部单章页、参考文献页）的 `<html lang="...">`、前端文案与结构化编号前缀统一使用该语言。
     - **单篇博客**：在 `blogs/<slug>/index.md` 的 YAML Frontmatter 中允许可选声明 `lang`，该文章页的 `<html lang="...">` 与前端文案使用该语言。
   - **一本书内部严禁配置多种语言**：
     - `books/<slug>/<part>/index.md`（Part Frontmatter）与单章 `*.md` / `*.ipynb`（Chapter Frontmatter）**明确禁止声明 `lang` / `locale`**。
     - 若 Part 或单章 Frontmatter 出现 `lang` / `locale`，编译期直接报明确诊断错误（拒绝书内多语混排），提示作者在所属书的 `books/<slug>/index.md` 统一设置语言。

---

## 2. 分层实施清单（实施时执行）

1. **规范与 IR v3 契约扩展**：
   - 在 `docs/spec/CONFIG_SPEC.md` 与 `docs/spec/IR_SPEC.md` 补充作品级 `lang` 字段规范及 Part/Chapter 禁止声明 `lang` 的硬约束。
   - 在 Rust `texel-core` 的 `BookMetaV3`、`BlogMetaV3` 新增可选 `lang: Option<String>`；`engine_v2.rs` 仅解析校验并透传该字段（及按 `work.lang ?? config.bibliography.locale` 选择 Hayagriva CSL 语言），并在 Part/Chapter 声明 `lang`/`locale` 时发出清晰结构化错误。
2. **前端 i18n 字典与格式化器升级（`packages/texel/src/i18n.ts`、`pages.tsx`、`blocks.tsx`）**：
   - 新增 `formatPartHeading`、`formatChapterHeading`、`formatAppendixHeading`、`formatReadingMeta` 等三语格式化方法，替换所有硬编码英文/中文拼接（含 `renderGraphPage` 工具栏、字数/阅读时间 `min`、侧栏标签等）。
   - SSG 渲染每本书及其下属 Part/章/参考文献页时，按 `resolveLocale(book.meta.lang, siteLocale)` 创建作品专属 `I18nContext` 并写入 `<html lang="...">`；渲染每篇博客文章页时按 `resolveLocale(post.meta.lang, siteLocale)` 创建文章专属 `I18nContext`。
3. **客户端交互岛三语对齐（`packages/texel/client/src/`）**：
   - 补齐 `client/src/lib/i18n.ts` 与 `client/src/entries/graph.ts`、`SearchPalette.tsx`、`HoverPreview.tsx`、`BackToTop.tsx` 的完整 `zh` / `en` / `ja` 三语检测与文案（严格基于 `<html lang>`）。
4. **验证与示例覆盖**：
   - 新增 Rust 引擎测试：验证书/博客 `lang` 透传、CSL 按作品语言生效，以及 Part/Chapter 声明 `lang` 被明确拒绝。
   - 新增 Node SSG 与 Playwright 浏览器 E2E 测试：在同一个多语言站点（如 `site/` 的 `guide` 设为 `zh-CN`、`guide-en` 设为 `en`、`guide-ja` 设为 `ja`）中，实测三本书分别呈现「第 I 部分 / 第 1 章 / 定义 / 搜索」、「Part I / Chapter 1 / Definition / Search」、「第 I 部 / 第 1 章 / 定義 / 検索」，且 `<html lang>`、搜索框、悬停预览、灯箱与图谱三语完全一致。
