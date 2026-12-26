# ADR 0107: Inline Math and Rich Formatting in Environment, Heading, and TOC Titles

- Status: Accepted
- Date: 2026-12-26

## Context

Callouts and Tabs already parsed their `title="..."` attributes into `InlineIrV3[]`, allowing inline LaTeX math (`$...$`) and formatting. However:
1. Built-in and custom mathematical environments (`::: definition {title="生成的 $\\sigma$-代数与 Borel $\\sigma$-代数"}`) and display equations stored `title` only as plain `String` during lowering, and `convert_meta` wrapped it into a single `InlineIrV3::Text` node without parsing inline math—causing raw `$\sigma$` to appear verbatim in rendered environment headers.
2. Book, Part, Chapter (`#`), Section (`##`), Blog (`#`), About (`#`), and TOC (`TocItemV3`) titles carried only plain `title: String`, dropping `$...$` math nodes in `<h1>`, `<h2>`, sidebar trees, directory tables, and right-rail outlines.
3. Frontmatter `title` vs Markdown `#` H1 consistency checks compared raw Frontmatter strings against `plain_inline_text` (which strips `$` delimiters), producing false `E0105 title_mismatch` errors whenever a title contained inline math.

## Decision

1. **Parse Environment & Equation `title` attributes as inline AST (`crates/compiler`)**
   - Extend `BlockKind::Environment` and `BlockKind::Equation` with `title: Vec<Inline>`, populated via `parse_caption_inlines` in `lower.rs` and converted to `BlockMetaV3.title: Option<Vec<InlineIrV3>>` in `engine_v2.rs`.
   - Harden `texel_parser::parse_inline_fragment` with a neutral prefix sentinel so inline titles beginning with block-level Markdown markers (e.g. `1. `, `- `, `> `, `# `) are always parsed as inlines while preserving exact UTF-8 byte spans.
2. **Optional `title_inlines` on IR v3 structural titles (`crates/core`, `crates/compiler`)**
   - Add `#[serde(default, skip_serializing_if = "Option::is_none")] pub title_inlines: Option<Vec<InlineIrV3>>` to `WorkMetaV3`, `PartIrV3`, `ChapterIrV3`, `SectionIrV3`, `AboutIrV3`, and `TocItemV3`.
   - Emit `Some(...)` only when the parsed title contains non-`Text` inlines (such as `Math`, `Code`, `Emphasis`, `Strong`, `Strikethrough`), preserving byte-for-byte compatibility with existing plain-text IR v3 fixtures.
   - Update H1 vs Frontmatter `title` validation (`titles_match_inline`) to compare canonical inline representations so matching inline math titles pass cleanly while genuine mismatches still emit `E0105 title_mismatch`.
3. **Render `title_inlines` and discover math in Node SSG (`packages/texel`)**
   - Update `prepareMath` (`packages/texel/src/ssg/math.ts`) to scan `title_inlines` across works, parts, chapters, sections, TOC items, and About pages so local KaTeX/MathJax assets are always emitted even when math appears only in a title.
   - Add `RenderTitle` (`packages/texel/src/ssg/blocks.tsx`) and use it across page headings (`<h1>`, `<h2>`), Book sidebar trees, GitHub directory tables, TOC/outline rails, pagers, and work lists without nesting `<a>` elements.

## Consequences

- Inline math (and inline formatting such as code/emphasis) now renders consistently via KaTeX/MathJax in environment titles, equation titles, headings (`#`/`##`/`###`/`####`), sidebars, directory tables, and outlines while keeping plain-text `title` strings intact for `<title>`, ARIA labels, tooltips, and search indexing.
