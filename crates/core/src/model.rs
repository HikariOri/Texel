use crate::tr;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Half-open UTF-8 byte range in a source file or decoded notebook cell.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SourceSpan {
    /// Project-relative source ID.
    pub source: String,
    /// Cell ID for notebook content, otherwise `None`.
    pub cell: Option<String>,
    /// First byte included.
    pub start: usize,
    /// First byte after the range.
    pub end: usize,
}

impl SourceSpan {
    /// Create a file span from the source ID and byte bounds. The caller supplies valid offsets.
    pub fn new(source: &str, start: usize, end: usize) -> Self {
        Self {
            source: source.into(),
            cell: None,
            start,
            end,
        }
    }
}

/// Effect of a diagnostic on compilation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Prevents publication.
    Error,
    /// Allows compilation to continue.
    Warning,
}

/// One-based location for displaying a diagnostic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    /// Line counted from the start of the source.
    pub line: usize,
    /// Column counted in Unicode scalar values.
    pub column: usize,
}

/// More specific cause within an existing diagnostic code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticReason {
    /// A manifest key is not recognized in its containing table (E0002).
    UnknownField,
    /// A Markdown heading disagrees with its declared title (E0105).
    TitleMismatch,
}

/// A compiler finding with machine-readable identity and optional source context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// Stable error or warning code, such as `E0201`.
    pub code: String,
    /// Optional detail for consumers that need to distinguish causes within a code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<DiagnosticReason>,
    /// Whether the finding blocks publication.
    pub severity: Severity,
    /// Human-readable description.
    pub message: String,
    /// Main location if the problem can be localized.
    pub primary: Option<SourceSpan>,
    /// Additional locations, such as an earlier definition.
    pub related: Vec<SourceSpan>,
    /// Display positions in the same order as `related`, empty when unavailable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_positions: Vec<Position>,
    /// Suggested correction when available.
    pub hint: Option<String>,
    /// Display coordinates computed for the primary span, when available.
    pub position: Option<Position>,
    /// Optional machine-readable unresolved target ID or citation key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

impl Diagnostic {
    /// Create a blocking diagnostic with the given code, message and optional location.
    pub fn error(code: &str, message: impl Into<String>, span: Option<SourceSpan>) -> Self {
        Self {
            code: code.into(),
            reason: None,
            severity: Severity::Error,
            message: message.into(),
            primary: span,
            related: vec![],
            related_positions: vec![],
            hint: None,
            position: None,
            target: None,
        }
    }
    /// Create a non-blocking diagnostic with the given code, message and optional location.
    pub fn warning(code: &str, message: impl Into<String>, span: Option<SourceSpan>) -> Self {
        let mut result = Self::error(code, message, span);
        result.severity = Severity::Warning;
        result
    }
}

/// Source text with a line index built from its original bytes.
pub struct SourceFile {
    /// Identifier copied into spans.
    pub id: String,
    /// Unnormalized UTF-8 text. Recreate the file after edits to refresh its line index.
    pub text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    /// Index the original UTF-8 `text` under `id`, retaining CRLF byte offsets.
    pub fn new(id: impl Into<String>, text: String) -> Self {
        let mut line_starts = vec![0];
        line_starts.extend(
            text.bytes()
                .enumerate()
                .filter_map(|(i, b)| (b == b'\n').then_some(i + 1)),
        );
        Self {
            id: id.into(),
            text,
            line_starts,
        }
    }
    /// Convert a byte boundary to a one-based position. Returns `None` inside a UTF-8
    /// character or past the end. The end of the file is a valid position.
    ///
    /// ```
    /// use texel_core::{Position, SourceFile};
    /// let file = SourceFile::new("chapter.md", "甲\r\n乙".into());
    /// assert_eq!(file.position(1), None);
    /// assert_eq!(file.position(5), Some(Position { line: 2, column: 1 }));
    /// ```
    pub fn position(&self, byte: usize) -> Option<Position> {
        if byte > self.text.len() || !self.text.is_char_boundary(byte) {
            return None;
        }
        let row = self
            .line_starts
            .partition_point(|&start| start <= byte)
            .saturating_sub(1);
        Some(Position {
            line: row + 1,
            column: self.text[self.line_starts[row]..byte].chars().count() + 1,
        })
    }
}

/// Typed value of a Texel attribute.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AttrValue {
    /// String literal or identifier.
    String(String),
    /// Boolean switch.
    Bool(bool),
    /// Signed integer literal.
    Int(i64),
}

/// One attribute with its original location.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attr {
    /// Name used for validation and lookup.
    pub key: String,
    /// Parsed scalar.
    pub value: AttrValue,
    /// Source range of the attribute.
    pub span: SourceSpan,
}

/// An inline element and its location before reference resolution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inline {
    /// Range in the containing source.
    pub span: SourceSpan,
    /// Content or markup at that range.
    #[serde(flatten)]
    pub value: InlineKind,
}

/// Inline Markdown and Texel constructs shared by the AST and semantic model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InlineKind {
    /// Untrusted markup token, distinct from escaped prose.
    Markup {
        /// Original spelling.
        text: String,
    },
    /// Literal prose.
    Text {
        /// Decoded text.
        text: String,
    },
    /// Inline code span.
    Code {
        /// Literal code content.
        text: String,
    },
    /// Inline formula.
    Math {
        /// TeX body without delimiters.
        tex: String,
    },
    /// Emphasized content.
    Emphasis {
        /// Nested inline elements.
        children: Vec<Inline>,
    },
    /// Strong emphasis.
    Strong {
        /// Nested inline elements.
        children: Vec<Inline>,
    },
    /// Strikethrough.
    Strike {
        /// Deleted inline content.
        children: Vec<Inline>,
    },
    /// Markdown hyperlink.
    Link {
        /// Link target before rendering.
        destination: String,
        /// Optional link title, empty when omitted.
        title: String,
        /// Visible link content.
        children: Vec<Inline>,
    },
    /// Inline image.
    Image {
        /// Image source before asset processing.
        destination: String,
        /// Optional image title, empty when omitted.
        title: String,
        /// Alternative text as inline content.
        children: Vec<Inline>,
    },
    /// Cross-reference pending resolution.
    Reference {
        /// Reference syntax retained for parsing.
        raw: String,
    },
    /// Bibliographic citation group.
    Citation {
        /// Citation syntax including keys and locators.
        raw: String,
    },
    /// Footnote call.
    FootnoteRef {
        /// Label matching its definition.
        name: String,
    },
    /// Task list checkbox.
    TaskMarker {
        /// Whether the box is ticked.
        checked: bool,
    },
    /// Source newline without a forced line break.
    SoftBreak,
    /// Explicit line break.
    HardBreak,
}

/// Horizontal alignment of a table column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    /// Use the renderer default.
    None,
    /// Align to the left.
    Left,
    /// Center the cell content.
    Center,
    /// Align to the right.
    Right,
}

/// Built-in semantic callout types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalloutKind {
    /// General note.
    Note,
    /// Practical tip or hint.
    Tip,
    /// Informational callout.
    Info,
    /// Important highlight.
    Important,
    /// Warning or caution.
    Warning,
    /// Danger or critical alert.
    Danger,
    /// Question or FAQ.
    Question,
    /// Abstract or summary.
    Abstract,
    /// Success or takeaway.
    Success,
    /// Example callout.
    Example,
    /// Styled quotation callout.
    Quote,
}

impl CalloutKind {
    /// Canonical list of built-in callout type names for diagnostics.
    pub const VALID_NAMES: &'static str =
        "note, tip, info, important, warning, danger, question, abstract, success, example, quote";

    /// Parse a case-insensitive callout type name or built-in alias.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "note" => Some(Self::Note),
            "tip" | "hint" => Some(Self::Tip),
            "info" => Some(Self::Info),
            "important" => Some(Self::Important),
            "warning" | "caution" => Some(Self::Warning),
            "danger" | "error" => Some(Self::Danger),
            "question" | "faq" => Some(Self::Question),
            "abstract" | "summary" => Some(Self::Abstract),
            "success" | "check" => Some(Self::Success),
            "example" => Some(Self::Example),
            "quote" => Some(Self::Quote),
            _ => None,
        }
    }

    /// Canonical lowercase identifier used in CSS classes and IR serialization.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Tip => "tip",
            Self::Info => "info",
            Self::Important => "important",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Question => "question",
            Self::Abstract => "abstract",
            Self::Success => "success",
            Self::Example => "example",
            Self::Quote => "quote",
        }
    }

    /// Localized default title when the author omits an explicit callout title.
    pub fn default_label(self, language: &str) -> &'static str {
        let lower = language.trim().to_ascii_lowercase();
        if lower.starts_with("zh") {
            match self {
                Self::Note => "注记",
                Self::Tip => "提示",
                Self::Info => "信息",
                Self::Important => "重要",
                Self::Warning => "警告",
                Self::Danger => "危险",
                Self::Question => "思考",
                Self::Abstract => "摘要",
                Self::Success => "结论",
                Self::Example => "示例",
                Self::Quote => "引语",
            }
        } else if lower.starts_with("ja") {
            match self {
                Self::Note => "注記",
                Self::Tip => "ヒント",
                Self::Info => "情報",
                Self::Important => "重要",
                Self::Warning => "警告",
                Self::Danger => "危険",
                Self::Question => "質問",
                Self::Abstract => "要約",
                Self::Success => "結論",
                Self::Example => "例",
                Self::Quote => "引用",
            }
        } else {
            match self {
                Self::Note => "Note",
                Self::Tip => "Tip",
                Self::Info => "Info",
                Self::Important => "Important",
                Self::Warning => "Warning",
                Self::Danger => "Danger",
                Self::Question => "Question",
                Self::Abstract => "Abstract",
                Self::Success => "Success",
                Self::Example => "Example",
                Self::Quote => "Quote",
            }
        }
    }
}

/// Folding behavior for a callout block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalloutFold {
    /// Non-collapsible static callout (`<aside>`).
    #[default]
    None,
    /// Collapsible callout rendered expanded by default (`<details open>`).
    Open,
    /// Collapsible callout rendered collapsed by default (`<details>`).
    Closed,
}

/// A parsed block before semantic lowering.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstNode {
    /// Extent of the block in its original source.
    pub span: SourceSpan,
    /// Block syntax and child nodes.
    #[serde(flatten)]
    pub value: Block,
}

/// Block syntax preserved by the parser, including recoverable failures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Block {
    /// Paragraph of running text.
    Paragraph {
        /// Inline contents in reading order.
        children: Vec<Inline>,
    },
    /// Markdown heading.
    Heading {
        /// Heading depth starting at one.
        level: u8,
        /// Heading text and markup.
        children: Vec<Inline>,
        /// Attributes attached to the heading.
        attrs: Vec<Attr>,
    },
    /// A fenced environment or structural container.
    Container {
        /// Registered name following the opening fence.
        env: String,
        /// Opening fence attributes.
        attrs: Vec<Attr>,
        /// Enclosed blocks in source order.
        children: Vec<AstNode>,
    },
    /// Display equation.
    DisplayMath {
        /// TeX body without delimiters.
        tex: String,
        /// Equation metadata before validation.
        attrs: Vec<Attr>,
    },
    /// Block image with optional layout and caption.
    Figure {
        /// Source image path.
        destination: String,
        /// Alternative text.
        alt: String,
        /// Image title.
        title: String,
        /// Figure attributes before lowering.
        attrs: Vec<Attr>,
    },
    /// Literal code block.
    Code {
        /// Language hint for highlighting.
        language: String,
        /// Code with line breaks preserved.
        text: String,
    },
    /// Markdown table.
    Table {
        /// Column alignment hints.
        align: Vec<Align>,
        /// Header cells in column order.
        header: Vec<Vec<Inline>>,
        /// Body rows containing cells of inline elements.
        rows: Vec<Vec<Vec<Inline>>>,
    },
    /// Ordered or unordered list.
    List {
        /// First ordinal, or `None` for bullets.
        start: Option<u64>,
        /// Blocks grouped by list item.
        items: Vec<Vec<AstNode>>,
    },
    /// Block quotation.
    Quote {
        /// Quoted blocks.
        children: Vec<AstNode>,
    },
    /// Callout admonition block parsed from blockquote `[!type]` syntax.
    Callout {
        /// Semantic callout kind.
        callout_kind: CalloutKind,
        /// Optional custom inline title; empty uses the localized default label.
        title: Vec<Inline>,
        /// Folding behavior.
        fold: CalloutFold,
        /// Body blocks in source order.
        children: Vec<AstNode>,
    },
    /// Footnote definition.
    Footnote {
        /// Label for matching footnote calls.
        name: String,
        /// Footnote body.
        children: Vec<AstNode>,
    },
    /// Horizontal separator.
    ThematicBreak,
    /// Placeholder for syntax that could not be parsed.
    Invalid {
        /// Original invalid source fragment.
        raw: String,
    },
}

/// Parsed content of a single source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    /// Identifier used by this document's spans.
    pub source: String,
    /// Top-level blocks in source order.
    pub blocks: Vec<AstNode>,
}

/// Recovered document and findings from one parse. Check diagnostics before lowering.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParseResult {
    /// Syntax tree, possibly containing invalid nodes.
    pub ast: Document,
    /// Errors and warnings encountered during parsing.
    pub diagnostics: Vec<Diagnostic>,
}

/// Explicit semantic link from the enclosing object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relation {
    /// Relationship name such as `depends_on`.
    pub kind: String,
    /// Referenced symbol ID.
    pub target: String,
}

/// Metadata common to lowered blocks and subfigures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meta {
    /// Build-local identity, including for anonymous objects.
    pub key: String,
    /// Public symbol ID when addressable.
    pub id: Option<String>,
    /// Origin of the object.
    pub span: SourceSpan,
    /// Optional author-supplied heading.
    pub title: Option<String>,
    /// Whether a counter should be assigned.
    pub numbered: bool,
    /// Declared links to other symbols.
    pub relations: Vec<Relation>,
    /// Additional attributes accepted by a custom environment.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub custom_attrs: BTreeMap<String, AttrValue>,
}

/// One semantic block after structural validation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockIr {
    /// Identity, source and numbering policy.
    pub meta: Meta,
    /// Validated block content.
    #[serde(flatten)]
    pub value: BlockKind,
}

/// Horizontal placement of a figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FigureAlign {
    /// Left edge.
    Left,
    /// Centered placement.
    Center,
    /// Right edge.
    Right,
}

/// Sizing and placement overrides for an individual image.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigureLayout {
    /// Width as a percentage of available space.
    pub width: Option<u8>,
    /// Horizontal placement override.
    pub align: Option<FigureAlign>,
    /// Named area in a group layout.
    pub area: Option<String>,
}

/// Validated layout for a group of figures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridLayout {
    /// Column track sizes in display order.
    pub columns: Vec<String>,
    /// Optional matrix of grid area names.
    pub areas: Option<Vec<Vec<String>>>,
    /// Spacing between tracks in pixels.
    pub gap_px: u8,
}

/// A separately addressable member of a figure group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigureIr {
    /// Subfigure identity and metadata.
    pub meta: Meta,
    /// Published image asset path.
    pub asset: String,
    /// Text alternative to the image.
    pub alt: String,
    /// Formatted subcaption.
    pub caption: Vec<Inline>,
    /// Sizing and grid placement.
    pub layout: FigureLayout,
}

/// Origin of a text-like notebook block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputKind {
    /// Standard output stream.
    Stream,
    /// Standard error stream.
    Stderr,
    /// Textual display or result.
    Text,
    /// Raw notebook cell.
    Raw,
}

/// Supported third-party media, without any markup or remote URLs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaProvider {
    /// Sketchfab model.
    Sketchfab,
    /// Desmos graph.
    Desmos,
    /// Desmos 3D graph.
    Desmos3d,
    /// YouTube video.
    Youtube,
}

/// Media presented with figure numbering and captions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Embed {
    /// Remote content identified by a validated provider and ID.
    Remote {
        /// Media service.
        provider: MediaProvider,
        /// Service-specific identifier.
        id: String,
    },
    /// Browser-native video backed by the figure's content-addressed asset.
    Video {
        /// Optional content-addressed image displayed before playback.
        poster: Option<String>,
    },
}

impl MediaProvider {
    /// Counter and reference kind shared by media of the same category.
    pub fn counter_kind(self) -> &'static str {
        match self {
            Self::Sketchfab => "model",
            Self::Youtube => "video",
            Self::Desmos | Self::Desmos3d => "figure",
        }
    }
}

impl Embed {
    /// Ordinary images have no embed descriptor.
    pub fn counter_kind(embed: Option<&Self>) -> &'static str {
        match embed {
            None => "figure",
            Some(Self::Video { .. }) => "video",
            Some(Self::Remote { provider, .. }) => provider.counter_kind(),
        }
    }
}

/// Semantic block variants consumed by output backends.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockKind {
    /// Paragraph of running text.
    Paragraph {
        /// Inline content.
        children: Vec<Inline>,
    },
    /// In-body heading.
    Heading {
        /// Heading depth starting at one.
        level: u8,
        /// Formatted heading text.
        children: Vec<Inline>,
    },
    /// Built-in or custom mathematical environment.
    Environment {
        /// Registered environment name.
        env: String,
        /// Optional parsed inline AST for `title="..."`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        title: Vec<Inline>,
        /// Nested semantic blocks.
        body: Vec<BlockIr>,
    },
    /// Display equation.
    Equation {
        /// TeX source without delimiters.
        tex: String,
        /// Optional parsed inline AST for `title="..."`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        title: Vec<Inline>,
    },
    /// Standalone image or embedded media.
    Figure {
        /// Media descriptor, omitted for ordinary images.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        embed: Option<Embed>,
        /// Published asset path.
        asset: String,
        /// Text alternative.
        alt: String,
        /// Formatted figure caption.
        caption: Vec<Inline>,
        /// Sizing and alignment.
        layout: FigureLayout,
    },
    /// Images sharing a group caption.
    FigureGroup {
        /// Formatted group caption.
        caption: Vec<Inline>,
        /// Grid and spacing rules.
        layout: GridLayout,
        /// Subfigures in reading order.
        figures: Vec<FigureIr>,
    },
    /// Code listing.
    Code {
        /// Syntax highlighting hint.
        language: String,
        /// Literal source text.
        text: String,
    },
    /// Text-like notebook output.
    Output {
        /// Origin of the content.
        stream: OutputKind,
        /// Output to display as text.
        text: String,
    },
    /// Table with optional caption and style override.
    Table {
        /// Formatted table caption.
        caption: Vec<Inline>,
        /// Per-column alignment.
        align: Vec<Align>,
        /// Cells in the header row.
        header: Vec<Vec<Inline>>,
        /// Body rows containing cells of inline elements.
        rows: Vec<Vec<Vec<Inline>>>,
    },
    /// Insertion point for the current scope's bibliography.
    Bibliography,
    /// Ordered or unordered list.
    List {
        /// Initial ordinal, or `None` for bullets.
        start: Option<u64>,
        /// Lowered blocks for each list item.
        items: Vec<Vec<BlockIr>>,
    },
    /// Block quotation.
    Quote {
        /// Quoted semantic blocks.
        children: Vec<BlockIr>,
    },
    /// Callout admonition block.
    Callout {
        /// Semantic callout kind.
        callout_kind: CalloutKind,
        /// Optional custom inline title; empty uses the localized default label.
        title: Vec<Inline>,
        /// Folding behavior.
        fold: CalloutFold,
        /// Lowered callout body blocks.
        children: Vec<BlockIr>,
    },
    /// Multi-tab container block (`:::: tabs` / `::: tab`).
    Tabs {
        /// Optional synchronization group key shared across tab groups.
        sync: Option<String>,
        /// Zero-based index of the initially active tab.
        default_index: usize,
        /// Ordered tabs belonging to this container.
        items: Vec<TabItem>,
    },
    /// Footnote definition.
    Footnote {
        /// Footnote label.
        name: String,
        /// Lowered footnote body.
        children: Vec<BlockIr>,
    },
    /// Horizontal separator.
    ThematicBreak,
}

/// One tab pane inside [`BlockKind::Tabs`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabItem {
    /// Stable key used for cross-group `sync` matching (defaults to plain title text).
    pub key: String,
    /// Inline tab label rendered in the tab strip.
    pub title: Vec<Inline>,
    /// Lowered semantic blocks inside this tab panel.
    pub children: Vec<BlockIr>,
}

/// Semantic tree of one work before presentation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookIr {
    /// Version of the book IR encoding.
    pub schema_version: u32,
    /// Parts in publication order, including synthetic wrappers.
    pub parts: Vec<PartIr>,
}
/// A book division or an internal grouping of chapters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartIr {
    /// Structural ID.
    pub id: String,
    /// Display title.
    pub title: String,
    /// Chapters in reading order.
    pub chapters: Vec<ChapterIr>,
}
/// A chapter and its ordered section bodies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterIr {
    /// Chapter symbol ID.
    pub id: String,
    /// Display heading.
    pub title: String,
    /// Optional chapter-level tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Section bodies, possibly starting with an introduction.
    pub sections: Vec<SectionIr>,
}
/// Content unit that may share a chapter page with other sections.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionIr {
    /// Section ID or generated introduction key.
    pub id: String,
    /// Display heading.
    pub title: String,
    /// Optional parsed inline AST for headings containing rich formatting or math.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub title_inlines: Vec<Inline>,
    /// Original source ID, shared when splitting one Markdown chapter.
    pub source: String,
    /// Source heading if supplied by Markdown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading_span: Option<SourceSpan>,
    /// Lowered body in reading order.
    pub blocks: Vec<BlockIr>,
}

impl SectionIr {
    /// Internal unnumbered content before a chapter's first H2.
    pub fn is_intro(&self) -> bool {
        self.id.starts_with("auto-intro-")
    }
}

/// How to display a cross-reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefFormat {
    /// Use the target's label and number or fallback title.
    Default,
    /// Display only the assigned number.
    Number,
}

/// Addressable object or structural element of a work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    /// Stable lookup ID.
    pub id: String,
    /// Build-local node key.
    pub key: String,
    /// Object category used for labeling.
    pub kind: String,
    /// Title when supplied.
    pub title: Option<String>,
    /// Containing section if applicable.
    pub section: Option<String>,
    /// Declaration location when available.
    pub span: Option<SourceSpan>,
    /// Formatted counter value, absent for unnumbered symbols.
    pub number: Option<String>,
    /// Link from the publication root, including any fragment.
    pub href: String,
}

/// One destination of a resolved cross-reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedRefItem {
    /// Whether the reader can follow the link.
    #[serde(default, skip_serializing_if = "Availability::published")]
    pub availability: Availability,
    /// Target symbol, possibly qualified by work.
    pub target: String,
    /// Compiler-generated display text.
    pub label: String,
    /// Destination or an empty string for preview-only targets.
    pub href: String,
}

/// One cross-reference occurrence, possibly naming several targets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedRef {
    /// Key matching the inline reference in this build.
    pub occurrence: String,
    /// ID of the referring section.
    pub section: String,
    /// Requested label style.
    pub format: RefFormat,
    /// Author's replacement text if provided.
    pub text: Option<String>,
    /// Destinations in author order.
    pub items: Vec<ResolvedRefItem>,
    /// Range of the reference syntax.
    pub span: SourceSpan,
}

/// Destination for one cited work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedCitationItem {
    /// Bibliography lookup key.
    pub key: String,
    /// Fragment identifier of the entry.
    pub anchor: String,
    /// Destination including the entry fragment.
    pub href: String,
}

/// A citation group formatted by the bibliography processor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedCitation {
    /// Key matching this inline citation.
    pub occurrence: String,
    /// Referring section ID.
    pub section: String,
    /// Formatted citation for display.
    pub text: String,
    /// Cited entries and their destinations.
    pub items: Vec<ResolvedCitationItem>,
    /// Origin of the citation group.
    pub span: SourceSpan,
}

/// A formatted entry in a scoped bibliography.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BibliographyEntry {
    /// Lookup key in the bibliography source.
    pub key: String,
    /// HTML fragment identifier for incoming citations.
    pub anchor: String,
    /// Formatted reference text.
    pub text: String,
}

/// References for one book or chapter scope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BibliographyOutput {
    /// Identifier of the bibliography scope.
    pub scope_key: String,
    /// Destination for this bibliography.
    pub target_href: String,
    /// Section containing an explicit insertion point, if present.
    pub inline_section: Option<String>,
    /// Chapter for chapter-scoped output.
    pub chapter_id: Option<String>,
    /// Entries in processor-defined order.
    pub entries: Vec<BibliographyEntry>,
}

/// Symbol or bibliography entry represented in the graph.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphNode {
    /// Endpoint identifier, qualified in a project graph.
    pub id: String,
    /// Symbol or entry category.
    pub kind: String,
    /// Display title if known.
    pub title: Option<String>,
    /// Formatted number when assigned.
    pub number: Option<String>,
    /// Reader destination.
    pub href: String,
    /// Containing part, if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// Containing chapter, if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
    /// Containing section, if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
}

/// Evidence for one occurrence of a graph relation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdgeOccurrence {
    /// ID of the object that contributed the occurrence.
    pub source_id: String,
    /// Location that established the relation.
    pub span: SourceSpan,
    /// Optional source excerpt for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

/// Relation aggregated by endpoint pair and kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    /// Source endpoint ID.
    pub from: String,
    /// Destination endpoint ID.
    pub to: String,
    /// Relation name. Symmetric relations use canonical endpoint order.
    pub kind: String,
    /// Number of occurrences aggregated.
    pub count: usize,
    /// Individual locations contributing to this edge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub occurrences: Vec<GraphEdgeOccurrence>,
}

/// Knowledge graph or bounded neighborhood returned by a query.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Graph {
    /// Graph encoding version.
    pub schema_version: u32,
    /// Configured node limit for local exploration.
    pub max_local_nodes: usize,
    /// Whether the query left out nodes due to its limit.
    #[serde(default)]
    pub truncated: bool,
    /// Vertices in the result.
    pub nodes: Vec<GraphNode>,
    /// Relations between returned vertices.
    pub edges: Vec<GraphEdge>,
}

/// An incoming relation enriched with the referring node's display data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backlink {
    /// ID whose backlinks were requested.
    pub target: String,
    /// Referring node ID.
    pub from: String,
    /// Category of the referring node.
    pub from_kind: String,
    /// Referring title when available.
    pub from_title: Option<String>,
    /// Formatted number of the referring node.
    pub from_number: Option<String>,
    /// Reader link back to the source.
    pub from_href: String,
    /// Name of the incoming relation.
    pub kind: String,
    /// Aggregated number of occurrences.
    pub count: usize,
    /// Source locations and optional excerpts.
    pub occurrences: Vec<GraphEdgeOccurrence>,
}

/// One entry in the offline reader's search index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchItem {
    /// Searchable object ID.
    pub id: String,
    /// Machine-readable object category.
    pub kind: String,
    /// Localized category for display.
    pub kind_label: String,
    /// Object title when present.
    pub title: Option<String>,
    /// Formatted object number when assigned.
    pub number: Option<String>,
    /// Reader destination.
    pub href: String,
    /// Part context if available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// Chapter context if available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
    /// Section context if available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// Human-readable location in the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// Short excerpt for result lists.
    pub preview: String,
    /// Searchable content.
    pub text: String,
}

/// Search data emitted alongside the reader.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchIndex {
    /// Index encoding version.
    pub schema_version: u32,
    /// Entries for the published content.
    pub items: Vec<SearchItem>,
}

/// One work with compiler-generated lookup tables for rendering.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedBook {
    /// Resolved model encoding version.
    pub schema_version: u32,
    /// Lowered semantic tree.
    pub book: BookIr,
    /// Addressable objects indexed by symbol ID.
    pub symbols: BTreeMap<String, Symbol>,
    /// Formatted counter values indexed by node key.
    pub numbers: BTreeMap<String, String>,
    /// Resolved cross-reference occurrences.
    pub refs: Vec<ResolvedRef>,
    /// Formatted citation groups.
    pub citations: Vec<ResolvedCitation>,
    /// References grouped by scope.
    pub bibliographies: Vec<BibliographyOutput>,
    /// Object relations used for graph views and backlinks.
    #[serde(default)]
    pub graph: Graph,
    /// Reader search data.
    #[serde(default)]
    pub search: SearchIndex,
    /// Whether bundled citation styles require attribution.
    #[serde(default)]
    pub uses_bundled_csl: bool,
    /// Static formula fragments indexed by [`math_fragment_key`].
    #[serde(skip)]
    pub precompiled_math: BTreeMap<String, String>,
}

/// Stable lookup key for precompiled math fragments inside `ResolvedBook::precompiled_math`.
pub fn math_fragment_key(display: bool, tex: &str) -> String {
    let kind = if display { 'D' } else { 'I' };
    format!("{kind}:{tex}")
}

/// A multi-work publication keeps local IRs separate; paths point to their
/// independent artifact roots, relative to the site index.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkIr {
    /// Work identifier used to qualify local IDs.
    pub id: String,
    /// Title for the project index.
    pub title: String,
    /// True for an article, false for a book.
    pub article: bool,
    /// Output directory relative to the site root.
    pub prefix: String,
}
/// Collection-level index linking the selected works.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectIr {
    /// Collection encoding version.
    pub schema_version: u32,
    /// Published works in display order.
    pub works: Vec<WorkIr>,
    /// Merged graph with work-qualified endpoints.
    pub graph: Graph,
    /// Combined search index for the selection.
    pub search: SearchIndex,
}
/// Result of a fallible stage that reports a single structured diagnostic.
pub type DiagResult<T> = Result<T, Box<Diagnostic>>;

/// A generated file held in memory until publication.
pub struct Artifact {
    /// Relative destination under the output root.
    pub path: String,
    /// Complete file contents.
    pub bytes: Vec<u8>,
}

/// Complete rendered output and reuse accounting for the next build.
pub struct IncrementalRenderOutput {
    /// All output files, including any reused pages.
    pub artifacts: Vec<Artifact>,
    /// Content fingerprints by page path.
    pub page_hashes: BTreeMap<String, String>,
    /// Pages served from cached bytes.
    pub reused_pages: usize,
    /// Pages regenerated by this render pass.
    pub rendered_pages: usize,
}

/// Navigation policy for a resolved reference.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    /// Destination is included in the output.
    #[default]
    Published,
    /// Only a preview of the excluded destination is available.
    PreviewOnly,
}
impl Availability {
    fn published(&self) -> bool {
        *self == Self::Published
    }
}
/// Work component of a qualified reference. Use [`QualifiedId::parse`] to validate input.
#[derive(Clone, Debug, Ord, PartialOrd, PartialEq, Eq)]
pub struct WorkId(pub String);
/// A reference that names both the work and the object within it.
#[derive(Clone, Debug, Ord, PartialOrd, PartialEq, Eq)]
pub struct QualifiedId {
    /// Work containing the target.
    pub work: WorkId,
    /// Symbol ID local to that work.
    pub object: String,
}
impl QualifiedId {
    /// Split `work::object`, returning `None` unless both components pass [`valid_id`].
    ///
    /// ```
    /// use texel_core::QualifiedId;
    /// let id = QualifiedId::parse("algebra::thm-spectral").unwrap();
    /// assert_eq!(id.work.0, "algebra");
    /// assert!(QualifiedId::parse("book::auto-1").is_none());
    /// ```
    pub fn parse(s: &str) -> Option<Self> {
        let (w, o) = s.split_once("::")?;
        (valid_id(w) && valid_id(o)).then(|| Self {
            work: WorkId(w.into()),
            object: o.into(),
        })
    }
}
/// Accept either a local symbol ID or a valid `work::object` pair.
pub fn valid_target(s: &str) -> bool {
    valid_id(s) || QualifiedId::parse(s).is_some()
}

/// Rendered preview fragments indexed by object and source range.
#[derive(Default)]
pub struct PreviewIndex {
    /// Previews addressed by symbol ID.
    pub by_id: BTreeMap<String, String>,
    /// Source ranges paired with rendered HTML.
    pub by_span: Vec<(SourceSpan, String)>,
}

impl PreviewIndex {
    /// Return the smallest nonblank preview enclosing `span` in the same file and cell,
    /// or `None` when no such fragment exists.
    pub fn find_span_html(&self, span: &SourceSpan) -> Option<&str> {
        self.by_span
            .iter()
            .filter(|(s, html)| {
                s.source == span.source
                    && s.cell == span.cell
                    && s.start <= span.start
                    && span.end <= s.end
                    && !html.trim().is_empty()
            })
            .min_by_key(|(s, _)| s.end.saturating_sub(s.start))
            .map(|(_, html)| html.as_str())
    }
}

/// Convert resolved content to in-memory files. The compiler handles publication.
pub trait OutputBackend {
    /// Build preview fragments for a work using its configuration and root placement.
    /// The default returns an empty index.
    fn previews(&self, _c: &crate::Config, _b: &ResolvedBook, _at_root: bool) -> PreviewIndex {
        PreviewIndex::default()
    }
    /// Render the collection index for the ordered works, graph and search index.
    ///
    /// # Errors
    /// Returns a rendering diagnostic. The default rejects collections with `E0002`.
    fn landing(
        &self,
        _config: &crate::Config,
        _works: &[crate::Publication],
        _graph: &Graph,
        _search: &SearchIndex,
    ) -> DiagResult<Vec<Artifact>> {
        Err(Box::new(Diagnostic::error(
            "E0002",
            tr!(
                "后端不支持作品集",
                "Backend does not support collections",
                "バックエンドが作品集に対応していません"
            ),
            None,
        )))
    }
    /// Render all artifacts for a resolved work using its effective configuration.
    ///
    /// # Errors
    /// Returns a diagnostic if the model cannot be rendered.
    fn render(&self, book: &ResolvedBook, config: &crate::Config) -> DiagResult<Vec<Artifact>>;

    /// Render a complete work, optionally reusing pages with matching previous hashes
    /// and cached bytes. The default calls [`Self::render`] and reports no cache statistics.
    ///
    /// # Errors
    /// Propagates errors encountered while rendering the work.
    fn render_incremental(
        &self,
        book: &ResolvedBook,
        config: &crate::Config,
        _prev_hashes: &BTreeMap<String, String>,
        _cached_bytes: &BTreeMap<String, Vec<u8>>,
    ) -> DiagResult<IncrementalRenderOutput> {
        let artifacts = self.render(book, config)?;
        Ok(IncrementalRenderOutput {
            artifacts,
            page_hashes: BTreeMap::new(),
            reused_pages: 0,
            rendered_pages: 0,
        })
    }
}

/// Built-in mathematical environment names.
pub const ENVIRONMENTS: &[&str] = &[
    "definition",
    "theorem",
    "lemma",
    "corollary",
    "proposition",
    "axiom",
    "conjecture",
    "example",
    "counterexample",
    "exercise",
    "remark",
    "property",
    "algorithm",
    "assumption",
    "notation",
    "identity",
    "proof",
    "solution",
];
/// Structural containers recognized alongside mathematical environments.
pub const CONTAINERS: &[&str] = &[
    "table",
    "figure-group",
    "bibliography",
    "embed",
    "callout",
    "tabs",
    "tab",
];
/// Names reserved for structural or built-in syntax.
pub const RESERVED_ENV_NAMES: &[&str] = &[
    "part",
    "chapter",
    "section",
    "heading",
    "equation",
    "figure",
    "block",
    "bib",
    "bibliography",
];
/// Attribute keys handled by the built-in environment logic.
pub const BUILTIN_ENV_ATTRS: &[&str] = &[
    "id",
    "title",
    "numbered",
    "depends-on",
    "related-to",
    "derives-from",
    "generalizes",
    "specializes",
    "illustrates",
    "contradicts",
    "of",
];

/// Built-in environments that omit numbering by default.
pub const UNNUMBERED_ENVIRONMENTS: &[&str] =
    &["proof", "solution", "remark", "assumption", "notation"];
/// Built-in kinds that a proof may target.
pub const PROVABLE_ENVIRONMENTS: &[&str] = &[
    "theorem",
    "lemma",
    "corollary",
    "proposition",
    "conjecture",
    "property",
    "identity",
];

/// Return whether `env` is outside the list of unnumbered built-ins.
/// For custom declarations use [`crate::Config::env_default_numbered`].
pub fn default_numbered(env: &str) -> bool {
    !UNNUMBERED_ENVIRONMENTS.contains(&env)
}

/// Return a Chinese (`zh`) or English label, falling back to the generic environment label.
pub fn env_label(env: &str, zh: bool) -> &'static str {
    if zh {
        match env {
            "definition" => "定义",
            "theorem" => "定理",
            "lemma" => "引理",
            "corollary" => "推论",
            "proposition" => "命题",
            "axiom" => "公理",
            "conjecture" => "猜想",
            "example" => "例",
            "counterexample" => "反例",
            "exercise" => "习题",
            "remark" => "注",
            "property" => "性质",
            "algorithm" => "算法",
            "assumption" => "假设",
            "notation" => "记号",
            "identity" => "恒等式",
            "proof" => "证明",
            "solution" => "解",
            _ => "环境",
        }
    } else {
        match env {
            "definition" => "Definition",
            "theorem" => "Theorem",
            "lemma" => "Lemma",
            "corollary" => "Corollary",
            "proposition" => "Proposition",
            "axiom" => "Axiom",
            "conjecture" => "Conjecture",
            "example" => "Example",
            "counterexample" => "Counterexample",
            "exercise" => "Exercise",
            "remark" => "Remark",
            "property" => "Property",
            "algorithm" => "Algorithm",
            "assumption" => "Assumption",
            "notation" => "Notation",
            "identity" => "Identity",
            "proof" => "Proof",
            "solution" => "Solution",
            _ => "Environment",
        }
    }
}

/// Check for a lowercase ASCII initial followed by lowercase letters, digits, `_` or `-`.
/// The `auto-` namespace belongs to the compiler.
pub fn valid_id(id: &str) -> bool {
    id.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        && !id.starts_with("auto-")
}

/// Check environment name syntax (lowercase initial, lowercase ASCII, digits and hyphens).
pub fn valid_env_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Check attribute name syntax, which also permits underscores after the initial letter.
pub fn valid_attr_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Check the spelling of a portable project-relative path without accessing the filesystem.
/// Callers must check actual filesystem boundaries separately.
///
/// # Errors
/// Returns a reason for invalid segments, forbidden characters or reserved device names.
///
/// ```
/// use texel_core::validate_rel_posix_path;
/// assert!(validate_rel_posix_path("notes/intro.md").is_ok());
/// assert!(validate_rel_posix_path("../intro.md").is_err());
/// ```
pub fn validate_rel_posix_path(path: &str) -> Result<(), &'static str> {
    if path.is_empty() {
        return Err(tr!(
            "路径不能为空",
            "The path cannot be empty",
            "パスは空にできません"
        ));
    }
    if path.starts_with('/') || path.ends_with('/') {
        return Err(tr!(
            "路径必须为相对 POSIX 路径且不能以 / 开头或结尾",
            "Use a relative POSIX path without a leading or trailing slash",
            "先頭と末尾に / がない POSIX 相対パスを指定してください"
        ));
    }
    if path.contains('\\') || path.contains(':') || path.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(tr!(
            "路径包含非法字符（反斜杠、冒号或控制字符）",
            "Paths cannot contain backslashes, colons or control characters",
            "パスにバックスラッシュ、コロン、制御文字は使用できません"
        ));
    }
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(tr!(
                "路径不能包含空段、. 或 ..",
                "Paths cannot contain empty components, . or ..",
                "パスに空の要素、. または .. は使用できません"
            ));
        }
        if segment.ends_with(' ') || segment.ends_with('.') {
            return Err(tr!(
                "路径段不能以空格或点号结尾",
                "Path components cannot end in a space or period",
                "パスの各要素の末尾に空白やピリオドは使用できません"
            ));
        }
        let stem = segment.split('.').next().unwrap_or("");
        let upper = stem.to_ascii_uppercase();
        if matches!(
            upper.as_str(),
            "CON"
                | "PRN"
                | "AUX"
                | "NUL"
                | "COM1"
                | "COM2"
                | "COM3"
                | "COM4"
                | "COM5"
                | "COM6"
                | "COM7"
                | "COM8"
                | "COM9"
                | "LPT1"
                | "LPT2"
                | "LPT3"
                | "LPT4"
                | "LPT5"
                | "LPT6"
                | "LPT7"
                | "LPT8"
                | "LPT9"
        ) {
            return Err(tr!(
                "路径包含 Windows 保留设备名",
                "The path contains a reserved Windows device name",
                "パスに Windows の予約デバイス名が含まれています"
            ));
        }
    }
    Ok(())
}

/// A generated file tracked for publication.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestFile {
    /// Path relative to the output root.
    pub path: String,
    /// Lowercase hexadecimal SHA-256 of the file bytes.
    pub sha256: String,
}

/// Content-based publication record used to identify a generation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// Manifest encoding version.
    pub schema_version: u32,
    /// Fingerprint of the build configuration.
    pub config_hash: String,
    /// Managed output files sorted by path.
    pub files: Vec<ManifestFile>,
    /// Logical page identifiers in this publication.
    pub page_ids: Vec<String>,
    /// Digest of the schema, configuration and ordered file hashes.
    pub generation: String,
}

/// Borrow attributes by name in key order. A later duplicate replaces the earlier value.
pub fn attrs_map(attrs: &[Attr]) -> BTreeMap<&str, &AttrValue> {
    attrs.iter().map(|a| (a.key.as_str(), &a.value)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_unicode_positions() {
        let source = SourceFile::new("notes/a.md", "中文\r\nα😀".into());
        assert_eq!(source.position(3), Some(Position { line: 1, column: 2 }));
        assert_eq!(source.position(10), Some(Position { line: 2, column: 2 }));
        assert_eq!(source.position(1), None);
        assert!(!valid_id("auto-a"));
        assert!(!valid_id("THM-a"));
    }
}
