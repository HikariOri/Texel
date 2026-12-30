//! Pure-data IR v3 and engine configuration contracts for Texel v2 (ADR 0050).
//!
//! These types define the JSON boundary between the Rust compiler engine (`texel-engine`)
//! and the Node.js/React SSG frontend (`texel`). No HTML templates, CSS classes,
//! `.html` URL paths, or UI localization strings belong in this schema.

use crate::config::{BibliographyScope, CustomAttrConfig, NotebookConfig, NumberingConfig};
use crate::model::{Align, CalloutFold, CalloutKind, Position, Severity, SourceSpan};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Schema version for all v2 engine JSON artifacts (`site-ir.json`, `graph.json`,
/// `search.json`, `diagnostics.json`, `assets-manifest.json`).
pub const IR_V3_SCHEMA_VERSION: u32 = 3;

/// Compiler configuration payload passed from Node CLI to `texel-engine` over stdin JSON.
///
/// Frontend-only settings (theme tokens, colors, default table style, navigation, footer,
/// UI i18n dictionaries) stay in `texel.config.ts` and are intentionally excluded here.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EngineConfig {
    /// Compiler execution mode (`strict` or `loose`).
    pub compiler: EngineCompilerConfig,
    /// Math parsing and macro configuration.
    pub math: EngineMathConfig,
    /// Numbering rules for parts, chapters, sections, and counters.
    pub numbering: NumberingConfig,
    /// Semantic declarations of custom math environments (no UI title or CSS style).
    pub environments: BTreeMap<String, EngineEnvironmentSpec>,
    /// Bibliography sources, CSL style, locale, and scope.
    pub bibliography: EngineBibliographyConfig,
    /// Trusted Notebook execution and output defaults.
    pub notebook: NotebookConfig,
    /// Knowledge graph limits.
    pub graph: EngineGraphConfig,
    /// Whether to include works/chapters marked `draft: true` (used by `texel dev`).
    #[serde(alias = "includeDrafts")]
    pub include_drafts: bool,
}

/// Compiler diagnostic strictness mode.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CompilerMode {
    /// Strict publication mode (default): semantic/reference/citation/heading errors block output.
    #[default]
    Strict,
    /// Permissive authoring mode: recoverable authoring diagnostics downgrade to warnings with deterministic fallbacks.
    Loose,
}

/// Compiler mode configuration consumed by `texel-engine`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct EngineCompilerConfig {
    /// Active compilation strictness mode (`strict` or `loose`).
    pub mode: CompilerMode,
}

/// Math configuration consumed by the Rust engine.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct EngineMathConfig {
    /// Enable strict TeX validation rules.
    pub strict: bool,
    /// Macro definitions (macro name without leading backslash -> expansion).
    pub macros: BTreeMap<String, String>,
}

impl Default for EngineMathConfig {
    fn default() -> Self {
        Self {
            strict: true,
            macros: BTreeMap::new(),
        }
    }
}

/// Semantic custom environment registration (display titles and colors belong to frontend).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EngineEnvironmentSpec {
    /// Whether this environment participates in automatic numbering.
    #[serde(default = "default_true")]
    pub numbered: bool,
    /// Counter name when numbered.
    #[serde(default)]
    pub counter: Option<String>,
    /// Typed custom attributes accepted on `::: <env> { ... }`.
    #[serde(default)]
    pub attributes: BTreeMap<String, CustomAttrConfig>,
}

fn default_true() -> bool {
    true
}

/// Bibliography configuration consumed by Hayagriva CSL in the Rust engine.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct EngineBibliographyConfig {
    /// Project-relative `.bib` source paths in priority order.
    pub sources: Vec<String>,
    /// Built-in CSL style name or project-relative `.csl` file path.
    pub style: Option<String>,
    /// Optional CSL locale (e.g. `"zh-CN"`, `"en-US"`) passed to Hayagriva.
    pub locale: Option<String>,
    /// Book-wide or per-chapter bibliography aggregation.
    pub scope: BibliographyScope,
}

/// Graph parameters consumed by the Rust engine.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct EngineGraphConfig {
    /// Maximum number of nodes returned in a local neighborhood subgraph.
    #[serde(alias = "maxLocalNodes")]
    pub max_local_nodes: usize,
}

impl Default for EngineGraphConfig {
    fn default() -> Self {
        Self {
            max_local_nodes: 300,
        }
    }
}

/// Top-level `site-ir.json` artifact emitted by `texel-engine`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SiteIrV3 {
    /// Always [`IR_V3_SCHEMA_VERSION`] (`3`).
    pub schema_version: u32,
    /// Version string of the `texel-engine` binary that produced this artifact.
    pub engine_version: String,
    /// Deterministic SHA-256 hex digest of compiler-relevant configuration.
    pub config_hash: String,
    /// Deterministically ordered list of compiled works (books and blogs).
    pub works: Vec<WorkIrV3>,
    /// Optional compiled About page (`about/index.md` or `about.md`).
    pub about: Option<AboutIrV3>,
    /// Site-wide aggregated tag index sorted lexicographically by tag name.
    pub tags: Vec<TagIndexEntryV3>,
    /// Global qualified symbol table keyed by `"work::id"` (or `"about::id"`).
    pub symbols: BTreeMap<String, SymbolEntryV3>,
    /// Incoming backlinks keyed by target qualified ID.
    pub backlinks: BTreeMap<String, Vec<BacklinkItemV3>>,
    /// Structured rich preview payloads keyed by qualified ID.
    pub previews: BTreeMap<String, PreviewIrV3>,
}

/// Shared metadata attached to books and blog posts.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkMetaV3 {
    /// Display title.
    pub title: String,
    /// Optional rich inline title AST (populated when title contains math or inline formatting).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_inlines: Option<Vec<InlineIrV3>>,
    /// Optional subtitle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Optional author display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Optional work-level locale override (e.g. `"zh-CN"`, `"en"`, `"ja"`).
    /// Allowed only on book/blog root frontmatter; forbidden on Part/Chapter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Publication date (`YYYY-MM-DD`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Last updated date (`YYYY-MM-DD`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    /// Deduplicated tags preserving declaration order.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Optional short summary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Optional content-hashed cover asset ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_asset_id: Option<String>,
    /// Whether marked as draft in Frontmatter.
    #[serde(default)]
    pub draft: bool,
}

/// A compiled work inside [`SiteIrV3::works`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WorkIrV3 {
    /// Structured multi-chapter book (with or without parts).
    Book(BookWorkIrV3),
    /// Standalone blog post under `blogs/<slug>/index.md`.
    Blog(BlogWorkIrV3),
}

/// Compiled book work.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BookWorkIrV3 {
    /// Unique work ID (defaults to directory slug).
    pub id: String,
    /// Directory slug under `books/<slug>/`.
    pub slug: String,
    /// Book metadata from `books/<slug>/index.md` Frontmatter.
    pub meta: WorkMetaV3,
    /// Total deterministic CJK + Latin word count summed across all chapters and appendices.
    #[serde(default)]
    pub word_count: usize,
    /// Total estimated reading duration in whole minutes summed across all chapters and appendices.
    #[serde(default)]
    pub reading_minutes: usize,
    /// Optional preface/intro blocks from `books/<slug>/index.md` body.
    pub intro_blocks: Vec<BlockIrV3>,
    /// `true` when book uses `parts`; `false` when book declares flat `chapters`.
    pub has_parts: bool,
    /// Ordered parts (non-empty when `has_parts == true`, empty otherwise).
    pub parts: Vec<PartIrV3>,
    /// Ordered flat chapters (non-empty when `has_parts == false`, empty otherwise).
    pub chapters: Vec<ChapterIrV3>,
    /// Optional ordered appendix chapters.
    pub appendices: Vec<ChapterIrV3>,
    /// Book-level structured CSL bibliography entries (when `scope == book`).
    pub bibliography: Vec<BibliographyEntryV3>,
}

/// Compiled part inside a book with `has_parts == true`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PartIrV3 {
    /// Part ID (defaults to `part-<slug>`).
    pub id: String,
    /// Directory slug under `books/<book>/<slug>/`.
    pub slug: String,
    /// Part display title.
    pub title: String,
    /// Optional rich inline title AST (populated when title contains math or inline formatting).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_inlines: Option<Vec<InlineIrV3>>,
    /// Formatted part number (e.g. `"I"`), or `None` when numbering is disabled.
    pub number: Option<String>,
    /// Optional intro blocks from `<part>/index.md` body.
    pub intro_blocks: Vec<BlockIrV3>,
    /// Ordered atomic chapters belonging to this part.
    pub chapters: Vec<ChapterIrV3>,
}

/// Compiled atomic chapter (`*.md` or `*.ipynb`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChapterIrV3 {
    /// Chapter ID (defaults to `ch-<stem>`).
    pub id: String,
    /// URL-safe file stem slug.
    pub slug: String,
    /// Chapter title from `#` H1 (matching optional Frontmatter `title`).
    pub title: String,
    /// Optional rich inline title AST (populated when title contains math or inline formatting).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_inlines: Option<Vec<InlineIrV3>>,
    /// Formatted chapter number (e.g. `"1"` or `"A"` for appendix).
    pub number: Option<String>,
    /// Project-relative POSIX source path.
    pub source: String,
    /// Whether this chapter came from Markdown or Jupyter Notebook.
    pub source_kind: SourceKindV3,
    /// Chapter-level tags.
    pub tags: Vec<String>,
    /// Optional chapter summary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Deterministic CJK + Latin word count.
    pub word_count: usize,
    /// Estimated reading duration in whole minutes (minimum 1).
    pub reading_minutes: usize,
    /// Optional intro blocks appearing between `#` H1 and first `##` H2.
    pub intro_blocks: Vec<BlockIrV3>,
    /// Ordered top-level `##` sections.
    pub sections: Vec<SectionIrV3>,
    /// Logical chapter table of contents (H2–H4).
    pub toc: Vec<TocItemV3>,
    /// Chapter-scoped CSL bibliography entries (when `scope == chapter`).
    pub bibliography: Vec<BibliographyEntryV3>,
}

/// Source format of a chapter.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SourceKindV3 {
    /// Markdown file (`*.md`).
    Markdown,
    /// Jupyter Notebook (`*.ipynb`).
    Notebook,
}

/// Compiled section started by a top-level `##` heading inside a chapter.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SectionIrV3 {
    /// Section ID (explicit `{#sec-...}` or deterministic `sec-<ch>-<n>`).
    pub id: String,
    /// Section title text.
    pub title: String,
    /// Optional rich inline title AST (populated when title contains math or inline formatting).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_inlines: Option<Vec<InlineIrV3>>,
    /// Formatted section number (e.g. `"1.1"`).
    pub number: Option<String>,
    /// Always `2` for chapter sections.
    pub level: u8,
    /// Ordered blocks inside this section.
    pub blocks: Vec<BlockIrV3>,
}

/// Per-article navigation and display options.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlogOptionsV3 {
    /// Ordered root-to-leaf category path.
    pub categories: Vec<String>,
    /// Reading group.
    pub series: Option<String>,
    /// Explicit reading position.
    pub series_order: Option<u32>,
    /// Prioritize on the feed.
    pub pinned: bool,
    /// Show the generated article outline.
    pub show_toc: bool,
    /// Author preference only, never authorizes third-party scripts.
    pub comments: Option<bool>,
}

/// Compiled blog post under `blogs/<slug>/index.md`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlogWorkIrV3 {
    /// Blog-specific metadata.
    pub options: BlogOptionsV3,
    /// Unique work ID (defaults to directory slug).
    pub id: String,
    /// Directory slug under `blogs/<slug>/`.
    pub slug: String,
    /// Post metadata from Frontmatter.
    pub meta: WorkMetaV3,
    /// Project-relative POSIX source path (`blogs/<slug>/index.md`).
    pub source: String,
    /// Deterministic CJK + Latin word count.
    pub word_count: usize,
    /// Estimated reading duration in whole minutes.
    pub reading_minutes: usize,
    /// Logical outline entries (H2–H4).
    pub toc: Vec<TocItemV3>,
    /// Ordered content blocks.
    pub blocks: Vec<BlockIrV3>,
    /// Structured CSL bibliography entries cited by this post.
    pub bibliography: Vec<BibliographyEntryV3>,
}

/// Compiled site About page (`about/index.md` or `about.md`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AboutIrV3 {
    /// Optional explicit title from Frontmatter / `#` H1 (`None` falls back to frontend i18n).
    pub title: Option<String>,
    /// Optional rich inline title AST (populated when title contains math or inline formatting).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_inlines: Option<Vec<InlineIrV3>>,
    /// Project-relative POSIX source path.
    pub source: String,
    /// Deterministic word count.
    pub word_count: usize,
    /// Estimated reading duration in minutes.
    pub reading_minutes: usize,
    /// Logical outline entries.
    pub toc: Vec<TocItemV3>,
    /// Ordered content blocks.
    pub blocks: Vec<BlockIrV3>,
    /// Structured CSL bibliography entries cited by the About page.
    pub bibliography: Vec<BibliographyEntryV3>,
}

/// Logical table-of-contents item.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TocItemV3 {
    /// Target anchor ID within the current page.
    pub anchor: String,
    /// Heading level (`2`..=`4`).
    pub level: u8,
    /// Optional compiler-assigned heading number.
    pub number: Option<String>,
    /// Plain heading title text.
    pub title: String,
    /// Optional rich inline title AST (populated when title contains math or inline formatting).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_inlines: Option<Vec<InlineIrV3>>,
}

/// Aggregated tag index entry across books, chapters, and blogs.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TagIndexEntryV3 {
    /// Tag display label.
    pub tag: String,
    /// Deterministic ASCII slug for URL anchors.
    pub slug: String,
    /// References to works/chapters tagged with this label.
    pub targets: Vec<TagTargetV3>,
}

/// Single tagged item in [`TagIndexEntryV3::targets`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TagTargetV3 {
    /// Target type: `"book"`, `"chapter"`, or `"blog"`.
    pub kind: String,
    /// Owning work ID.
    pub work_id: String,
    /// Logical page ID (`"index"` for book, chapter ID for chapter, `"blog"` for post).
    pub page_id: String,
    /// Display title.
    pub title: String,
    /// Optional parent book title when `kind == "chapter"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_title: Option<String>,
    /// Optional publication date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

/// Qualified symbol entry in [`SiteIrV3::symbols`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SymbolEntryV3 {
    /// Qualified ID (`"work::id"`).
    pub id: String,
    /// Owning work ID (`"about"` for the about page).
    pub work_id: String,
    /// Local ID within the owning work.
    pub local_id: String,
    /// Logical page ID (chapter ID, part ID, `"index"`, `"blog"`, `"about"`).
    pub page_id: String,
    /// Anchor ID within `page_id`.
    pub anchor: String,
    /// Semantic kind (`"theorem"`, `"equation"`, `"figure"`, `"table"`, `"section"`, etc.).
    pub kind: String,
    /// Optional plain title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional compiler-assigned pure number string (no localized prefix or parens).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

/// Reverse reference entry in [`SiteIrV3::backlinks`] and [`GraphV3::backlinks`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BacklinkItemV3 {
    /// Qualified ID of the referencing source object or section.
    pub source_id: String,
    /// Owning work ID of the referencing source.
    pub work_id: String,
    /// Logical page ID of the referencing source.
    pub page_id: String,
    /// Anchor ID inside `page_id`.
    pub anchor: String,
    /// Optional source title/context label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_title: Option<String>,
    /// Optional structured excerpt blocks (the referencing paragraph).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excerpt: Vec<BlockIrV3>,
}

/// Structured rich preview stored in [`SiteIrV3::previews`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreviewIrV3 {
    /// Qualified symbol ID.
    pub id: String,
    /// Semantic kind (`"theorem"`, `"equation"`, `"bibliography"`, etc.).
    pub kind: String,
    /// Pure number string if numbered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Plain title if present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Logical location metadata.
    pub work_id: String,
    /// Logical page ID.
    pub page_id: String,
    /// Target anchor ID.
    pub anchor: String,
    /// Structured IR blocks for rich frontend rendering (math, code, tables, figures).
    pub blocks: Vec<BlockIrV3>,
}

/// Typed presentation/custom attribute value passed through to frontend renderers.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum AttrValueV3 {
    /// String attribute value (e.g. `style = "normal"`, `width = "80%"`).
    String(String),
    /// Boolean attribute value.
    Bool(bool),
    /// Integer attribute value.
    Int(i64),
}

/// Semantic relation edge declared on a block.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RelationEdgeV3 {
    /// Relation kind (`"depends_on"`, `"proves"`, `"related_to"`, etc.).
    pub kind: String,
    /// Qualified target ID.
    pub target: String,
}

/// Shared metadata attached to structural and numbered blocks.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockMetaV3 {
    /// Build-unique node key.
    pub key: String,
    /// Explicit author ID when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Stable anchor ID within the page (explicit `id` or deterministic `auto-...`).
    pub anchor: String,
    /// Pure compiler-assigned number string (e.g. `"1.2.1"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Whether this block is numbered.
    pub numbered: bool,
    /// Optional structured inline title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<Vec<InlineIrV3>>,
    /// Original UTF-8 byte span.
    pub span: SourceSpan,
    /// Pure metadata attributes passed through to frontend (e.g. `style`, `width`, `align`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attrs: BTreeMap<String, AttrValueV3>,
    /// Explicit semantic relations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relations: Vec<RelationEdgeV3>,
}

/// Pure-data block IR consumed by React SSG components (zero HTML/CSS strings).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockIrV3 {
    /// Paragraph of inline nodes.
    Paragraph {
        /// Inline children.
        inlines: Vec<InlineIrV3>,
    },
    /// Heading (`level` 2..=6).
    Heading {
        /// Block metadata (ID, number, anchor).
        meta: BlockMetaV3,
        /// Heading depth (`2`..=`6`).
        level: u8,
        /// Inline heading content.
        inlines: Vec<InlineIrV3>,
    },
    /// Built-in or custom mathematical environment (`theorem`, `proof`, etc.).
    Environment {
        /// Block metadata.
        meta: BlockMetaV3,
        /// Canonical lowercase environment name.
        env: String,
        /// Nested body blocks.
        body: Vec<BlockIrV3>,
    },
    /// Callout admonition block (`> [!type]` or `::: callout`).
    Callout {
        /// Block metadata.
        meta: BlockMetaV3,
        /// Canonical callout kind.
        callout_kind: CalloutKind,
        /// Folding behavior (`none`, `open`, `closed`).
        fold: CalloutFold,
        /// Explicit inline title (empty means frontend falls back to localized default).
        title: Vec<InlineIrV3>,
        /// Nested body blocks.
        body: Vec<BlockIrV3>,
    },
    /// Multi-tab content container (`:::: tabs` / `::: tab`).
    Tabs {
        /// Block metadata.
        meta: BlockMetaV3,
        /// Optional cross-group synchronization key.
        #[serde(skip_serializing_if = "Option::is_none")]
        sync: Option<String>,
        /// Zero-based index of the default active tab.
        default_index: usize,
        /// Ordered tab entries.
        items: Vec<TabItemV3>,
    },
    /// Display TeX equation.
    Equation {
        /// Block metadata (number, anchor, optional title).
        meta: BlockMetaV3,
        /// Raw TeX source extracted from original span.
        tex: String,
    },
    /// Structured table (presentation style passed via `meta.attrs["style"]`).
    Table {
        /// Block metadata.
        meta: BlockMetaV3,
        /// Optional inline caption.
        caption: Vec<InlineIrV3>,
        /// Per-column GFM alignments.
        alignments: Vec<Align>,
        /// Header cells.
        header: Vec<Vec<InlineIrV3>>,
        /// Body rows.
        rows: Vec<Vec<Vec<InlineIrV3>>>,
    },
    /// Standalone figure or embedded local video.
    Figure {
        /// Block metadata (layout `width`/`align` passed in `meta.attrs`).
        meta: BlockMetaV3,
        /// Content-hashed asset ID in `assets-manifest.json`.
        #[serde(skip_serializing_if = "Option::is_none")]
        asset_id: Option<String>,
        /// Alternative / accessible description.
        alt: String,
        /// Inline caption.
        caption: Vec<InlineIrV3>,
        /// Present for embedded video figures.
        #[serde(skip_serializing_if = "Option::is_none")]
        embed: Option<MediaEmbedV3>,
    },
    /// Multi-figure grid group.
    FigureGroup {
        /// Block metadata.
        meta: BlockMetaV3,
        /// Group caption.
        caption: Vec<InlineIrV3>,
        /// CSS grid column template string (e.g. `"1fr 1fr"`).
        columns: String,
        /// Optional named grid areas matrix.
        #[serde(skip_serializing_if = "Option::is_none")]
        areas: Option<Vec<Vec<String>>>,
        /// Optional gap in pixels.
        #[serde(skip_serializing_if = "Option::is_none")]
        gap_px: Option<u32>,
        /// Child sub-figures.
        figures: Vec<SubFigureV3>,
    },
    /// Fenced or Notebook code block (syntax highlighting performed in Node via Shiki).
    Code {
        /// Block metadata.
        meta: BlockMetaV3,
        /// Optional language tag.
        #[serde(skip_serializing_if = "Option::is_none")]
        language: Option<String>,
        /// Exact literal code content.
        code: String,
        /// Whether emitted from a Notebook code cell.
        from_notebook: bool,
    },
    /// Sanitized Notebook execution outputs.
    Output {
        /// Block metadata.
        meta: BlockMetaV3,
        /// Ordered sanitized outputs.
        outputs: Vec<SanitizedOutputV3>,
    },
    /// Ordered or unordered list.
    List {
        /// `true` for ordered lists.
        ordered: bool,
        /// Starting index for ordered lists.
        start: u64,
        /// List items.
        items: Vec<ListItemV3>,
    },
    /// Blockquote.
    Quote {
        /// Nested blocks.
        body: Vec<BlockIrV3>,
    },
    /// Footnote definition.
    Footnote {
        /// Footnote identifier.
        id: String,
        /// Nested blocks.
        body: Vec<BlockIrV3>,
    },
    /// Explicit bibliography placement marker (`::: bibliography`).
    BibliographySlot,
    /// Horizontal rule (`---`).
    ThematicBreak,
}

/// One tab panel inside [`BlockIrV3::Tabs`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TabItemV3 {
    /// Synchronization key used by `sync` tab groups.
    pub key: String,
    /// Inline tab title.
    pub title: Vec<InlineIrV3>,
    /// Nested body blocks inside this tab panel.
    pub blocks: Vec<BlockIrV3>,
}

/// Embedded media metadata on a figure.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MediaEmbedV3 {
    /// Local video.
    Video {
        /// Optional poster.
        #[serde(skip_serializing_if = "Option::is_none")]
        poster_asset_id: Option<String>,
    },
    /// Third-party content, resolved by the frontend.
    Remote {
        /// Allowed service.
        provider: crate::MediaProvider,
        /// Validated identifier.
        id: String,
    },
}

/// Child figure inside a [`BlockIrV3::FigureGroup`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubFigureV3 {
    /// Sub-figure metadata (sub-number e.g. `"1.1(a)"`, anchor, optional `attrs["area"]`).
    pub meta: BlockMetaV3,
    /// Content-hashed asset ID.
    pub asset_id: String,
    /// Alt text.
    pub alt: String,
    /// Inline caption.
    pub caption: Vec<InlineIrV3>,
}

/// List item inside [`BlockIrV3::List`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListItemV3 {
    /// Optional GFM task list checkbox state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    /// Nested item blocks.
    pub blocks: Vec<BlockIrV3>,
}

/// Sanitized Jupyter Notebook output payload.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SanitizedOutputV3 {
    /// Plain stdout/stderr/error text.
    Text {
        /// Output stream (`"stdout"`, `"stderr"`, `"error"`, `"plain"`).
        stream: String,
        /// Plain text content.
        text: String,
    },
    /// Sanitized image or SVG asset stored in `assets-manifest.json`.
    AssetImage {
        /// Content-hashed asset ID.
        asset_id: String,
        /// MIME type (e.g. `"image/png"`, `"image/svg+xml"`).
        mime: String,
    },
    /// Whitelist-sanitized HTML fragment from `text/html` MIME output.
    SanitizedHtml {
        /// Sanitized HTML string with scripts/handlers/unsafe URLs stripped.
        html: String,
    },
}

/// Pure-data inline IR node.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InlineIrV3 {
    /// Untrusted markup token. Never inject directly into a document.
    Markup {
        /// Original spelling.
        value: String,
    },
    /// Plain text run.
    Text {
        /// Literal text.
        value: String,
    },
    /// Emphasized (italic) inline content.
    Emphasis {
        /// Child inlines.
        children: Vec<InlineIrV3>,
    },
    /// Strong (bold) inline content.
    Strong {
        /// Child inlines.
        children: Vec<InlineIrV3>,
    },
    /// Strikethrough inline content.
    Strikethrough {
        /// Child inlines.
        children: Vec<InlineIrV3>,
    },
    /// Inline code span.
    Code {
        /// Literal code text.
        value: String,
    },
    /// Inline TeX math expression.
    Math {
        /// Raw TeX source without delimiters.
        tex: String,
        /// Original UTF-8 source span.
        span: SourceSpan,
    },
    /// Soft line break.
    SoftBreak,
    /// Hard line break.
    HardBreak,
    /// Hyperlink (validated URL scheme).
    Link {
        /// Validated destination URL or relative anchor.
        href: String,
        /// Whether the link points outside the site.
        external: bool,
        /// Optional title tooltip.
        #[serde(skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Child inlines.
        children: Vec<InlineIrV3>,
    },
    /// Inline non-figure image.
    InlineImage {
        /// Content-hashed asset ID.
        asset_id: String,
        /// Alt text.
        alt: String,
    },
    /// Inline footnote reference.
    FootnoteRef {
        /// Footnote identifier.
        id: String,
    },
    /// Resolved cross-reference (`@id`, `@ref(...)`, `@refs(...)`).
    Ref {
        /// Ordered resolved targets.
        items: Vec<ResolvedRefItemV3>,
        /// Requested format (`"default"`, `"number"`, `"title"`).
        format: String,
        /// Optional author-supplied override text (`text="..."`).
        #[serde(skip_serializing_if = "Option::is_none")]
        custom_text: Option<String>,
    },
    /// Resolved CSL citation group (`[@key, pp. 8-10]`).
    Citation {
        /// Cited BibTeX keys in order.
        keys: Vec<String>,
        /// Target bibliography anchors corresponding to `keys`.
        anchors: Vec<String>,
        /// Per-key locators, independent of how the chosen CSL style formats them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        locators: Vec<Option<CitationLocatorV3>>,
        /// Structured CSL-formatted spans (zero raw HTML).
        rendered: Vec<StyledSpanV3>,
    },
}

/// Citation locator, aligned with its key in the citation group.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum CitationLocatorV3 {
    /// Page or page range.
    Page(String),
    /// Chapter identifier.
    Chapter(String),
}

/// Resolved cross-reference item carrying logical targets and pure numbers (no `.html` or UI words).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolvedRefItemV3 {
    /// Qualified target symbol ID (e.g. `"algebra::thm-spectral"`).
    pub target_id: String,
    /// Owning work ID.
    pub target_work: String,
    /// Logical page ID inside `target_work`.
    pub target_page: String,
    /// Target anchor ID inside `target_page`.
    pub target_anchor: String,
    /// Semantic kind (`"theorem"`, `"equation"`, `"figure"`, `"table"`, `"section"`, etc.).
    pub target_kind: String,
    /// Pure compiler-assigned number (no localized word or parens).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Plain target title if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `"linked"` when target is published, `"preview_only"` when excluded.
    pub availability: String,
}

/// Structured styled text span produced by Hayagriva CSL formatting (zero raw HTML).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StyledSpanV3 {
    /// Literal span text.
    pub text: String,
    /// Italic styling.
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    /// Bold styling.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    /// Small-caps styling.
    #[serde(default, skip_serializing_if = "is_false")]
    pub small_caps: bool,
    /// Superscript styling.
    #[serde(default, skip_serializing_if = "is_false")]
    pub superscript: bool,
    /// Subscript styling.
    #[serde(default, skip_serializing_if = "is_false")]
    pub subscript: bool,
    /// Validated external URL when CSL emits a link (e.g. DOI/URL).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

fn is_false(v: &bool) -> bool {
    !*v
}

/// Structured bibliography entry emitted by Hayagriva CSL.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BibliographyEntryV3 {
    /// Original BibTeX key.
    pub key: String,
    /// Deterministic anchor ID (`bib-<12-hex>`).
    pub anchor: String,
    /// Plain text summary (for search and graph nodes).
    pub plain_text: String,
    /// Structured formatted spans for React rendering.
    pub spans: Vec<StyledSpanV3>,
}

/// Top-level `graph.json` artifact (v3, pure data, zero `.html` paths).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GraphV3 {
    /// Always [`IR_V3_SCHEMA_VERSION`] (`3`).
    pub schema_version: u32,
    /// Maximum local neighborhood node count.
    pub max_local_nodes: usize,
    /// Deterministically sorted graph nodes.
    pub nodes: Vec<GraphNodeV3>,
    /// Deterministically sorted and deduplicated edges.
    pub edges: Vec<GraphEdgeV3>,
    /// Backlink index keyed by target qualified ID.
    pub backlinks: BTreeMap<String, Vec<BacklinkItemV3>>,
}

/// Node in [`GraphV3::nodes`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GraphNodeV3 {
    /// Qualified ID (`"work::id"` or `"bib:key"`).
    pub id: String,
    /// Owning work ID (`"bibliography"` for standalone bib nodes if unowned).
    pub work_id: String,
    /// Logical page ID.
    pub page_id: String,
    /// Target anchor ID.
    pub anchor: String,
    /// Semantic kind.
    pub kind: String,
    /// Optional display title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Optional pure number string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Structural grouping context (part and chapter IDs).
    pub group: GraphGroupV3,
    /// Incoming non-contains edge count.
    pub in_degree: usize,
    /// Outgoing non-contains edge count.
    pub out_degree: usize,
}

/// Structural clustering metadata on a graph node.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct GraphGroupV3 {
    /// Optional owning part ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// Optional owning chapter ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
}

/// Edge in [`GraphV3::edges`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GraphEdgeV3 {
    /// Source qualified node ID.
    pub from: String,
    /// Target qualified node ID.
    pub to: String,
    /// Semantic relation kind (`"references"`, `"depends_on"`, `"proves"`, `"contains"`, etc.).
    pub kind: String,
    /// Number of occurrences collapsed into this edge.
    pub count: usize,
}

/// Top-level `search.json` artifact for frontend fuzzy search (e.g. Fuse.js).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchIndexV3 {
    /// Always [`IR_V3_SCHEMA_VERSION`] (`3`).
    pub schema_version: u32,
    /// Deterministically sorted searchable items.
    pub items: Vec<SearchItemV3>,
}

/// Single searchable item in [`SearchIndexV3::items`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchItemV3 {
    /// Qualified ID.
    pub id: String,
    /// Owning work ID.
    pub work_id: String,
    /// Logical page ID.
    pub page_id: String,
    /// Target anchor ID.
    pub anchor: String,
    /// Semantic kind (`"theorem"`, `"section"`, `"chapter"`, `"blog"`, etc.).
    pub kind: String,
    /// Optional pure number string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Display title.
    pub title: String,
    /// Plain searchable body text.
    pub text: String,
    /// Optional parent structural breadcrumb (e.g. book/chapter title).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// Associated tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Top-level `diagnostics.json` artifact with structured i18n keys and parameters.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiagnosticsReportV3 {
    /// Always [`IR_V3_SCHEMA_VERSION`] (`3`).
    pub schema_version: u32,
    /// Deterministically ordered structured diagnostics.
    pub diagnostics: Vec<EngineDiagnosticV3>,
}

/// Structured engine diagnostic translated by Node CLI / frontend i18n.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EngineDiagnosticV3 {
    /// Stable diagnostic code (`E0002`, `E0105`, `E0201`, `W0601`, etc.).
    pub code: String,
    /// Error or warning severity.
    pub severity: Severity,
    /// Stable semantic translation key (e.g. `"title_mismatch"`, `"parts_chapters_conflict"`).
    pub key: String,
    /// Interpolation parameters for frontend i18n templates.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, String>,
    /// English fallback message when no translation template is loaded.
    pub fallback_message: String,
    /// Optional primary source location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<SourceLocationV3>,
    /// Related source locations (e.g. Frontmatter `title` vs Markdown `#` heading).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<RelatedLocationV3>,
}

/// Source file location with raw UTF-8 byte range and 1-based Unicode scalar line/column.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SourceLocationV3 {
    /// Project-relative POSIX file path.
    pub file: String,
    /// Start UTF-8 byte offset.
    pub start: usize,
    /// Exclusive end UTF-8 byte offset.
    pub end: usize,
    /// Optional 1-based line and column of `start`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
    /// Optional Jupyter Notebook cell identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<String>,
}

/// Secondary source location attached to an [`EngineDiagnosticV3`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RelatedLocationV3 {
    /// Semantic translation key for this related note.
    pub key: String,
    /// Interpolation parameters.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, String>,
    /// English fallback note.
    pub fallback_message: String,
    /// Source location.
    pub location: SourceLocationV3,
}

/// Top-level `assets-manifest.json` artifact mapping asset IDs to content-hashed files.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssetsManifestV3 {
    /// Always [`IR_V3_SCHEMA_VERSION`] (`3`).
    pub schema_version: u32,
    /// Assets keyed by deterministic `asset_id` (`<sha256>.<ext>`).
    pub assets: BTreeMap<String, AssetManifestEntryV3>,
}

/// Single media/static asset entry emitted under `<out-ir>/assets/<sha256>.<ext>`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssetManifestEntryV3 {
    /// Deterministic asset ID (`<sha256>.<ext>`).
    pub id: String,
    /// Relative path inside the IR output directory (`assets/<sha256>.<ext>`).
    pub path: String,
    /// SHA-256 hex digest of the emitted bytes.
    pub sha256: String,
    /// File extension without leading dot.
    pub ext: String,
    /// Canonical MIME type.
    pub mime: String,
    /// Size in bytes.
    pub bytes: usize,
}
