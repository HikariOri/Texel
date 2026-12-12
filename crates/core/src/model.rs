use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SourceSpan {
    pub source: String,
    pub cell: Option<String>,
    pub start: usize,
    pub end: usize,
}

impl SourceSpan {
    pub fn new(source: &str, start: usize, end: usize) -> Self {
        Self {
            source: source.into(),
            cell: None,
            start,
            end,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub primary: Option<SourceSpan>,
    pub related: Vec<SourceSpan>,
    pub hint: Option<String>,
    pub position: Option<Position>,
}

impl Diagnostic {
    pub fn error(code: &str, message: impl Into<String>, span: Option<SourceSpan>) -> Self {
        Self {
            code: code.into(),
            severity: Severity::Error,
            message: message.into(),
            primary: span,
            related: vec![],
            hint: None,
            position: None,
        }
    }
    pub fn warning(code: &str, message: impl Into<String>, span: Option<SourceSpan>) -> Self {
        let mut result = Self::error(code, message, span);
        result.severity = Severity::Warning;
        result
    }
}

pub struct SourceFile {
    pub id: String,
    pub text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AttrValue {
    String(String),
    Bool(bool),
    Int(i64),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attr {
    pub key: String,
    pub value: AttrValue,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inline {
    pub span: SourceSpan,
    #[serde(flatten)]
    pub value: InlineKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InlineKind {
    Text {
        text: String,
    },
    Code {
        text: String,
    },
    Math {
        tex: String,
    },
    Emphasis {
        children: Vec<Inline>,
    },
    Strong {
        children: Vec<Inline>,
    },
    Strike {
        children: Vec<Inline>,
    },
    Link {
        destination: String,
        title: String,
        children: Vec<Inline>,
    },
    Image {
        destination: String,
        title: String,
        children: Vec<Inline>,
    },
    Reference {
        raw: String,
    },
    Citation {
        raw: String,
    },
    FootnoteRef {
        name: String,
    },
    TaskMarker {
        checked: bool,
    },
    SoftBreak,
    HardBreak,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    None,
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstNode {
    pub span: SourceSpan,
    #[serde(flatten)]
    pub value: Block,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Block {
    Include {
        path: String,
    },
    Paragraph {
        children: Vec<Inline>,
    },
    Heading {
        level: u8,
        children: Vec<Inline>,
        attrs: Vec<Attr>,
    },
    Container {
        env: String,
        attrs: Vec<Attr>,
        children: Vec<AstNode>,
    },
    DisplayMath {
        tex: String,
        attrs: Vec<Attr>,
    },
    Figure {
        destination: String,
        alt: String,
        title: String,
        attrs: Vec<Attr>,
    },
    Code {
        language: String,
        text: String,
    },
    Table {
        align: Vec<Align>,
        header: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    List {
        start: Option<u64>,
        items: Vec<Vec<AstNode>>,
    },
    Quote {
        children: Vec<AstNode>,
    },
    Footnote {
        name: String,
        children: Vec<AstNode>,
    },
    ThematicBreak,
    Invalid {
        raw: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    pub source: String,
    pub blocks: Vec<AstNode>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParseResult {
    pub ast: Document,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relation {
    pub kind: String,
    pub target: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meta {
    pub key: String,
    pub id: Option<String>,
    pub span: SourceSpan,
    pub title: Option<String>,
    pub numbered: bool,
    pub relations: Vec<Relation>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub custom_attrs: BTreeMap<String, AttrValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockIr {
    pub meta: Meta,
    #[serde(flatten)]
    pub value: BlockKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FigureAlign {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigureLayout {
    pub width: Option<u8>,
    pub align: Option<FigureAlign>,
    pub area: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridLayout {
    pub columns: Vec<String>,
    pub areas: Option<Vec<Vec<String>>>,
    pub gap_px: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigureIr {
    pub meta: Meta,
    pub asset: String,
    pub alt: String,
    pub caption: Vec<Inline>,
    pub layout: FigureLayout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputKind {
    Stream,
    Stderr,
    Text,
    Raw,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockKind {
    Paragraph {
        children: Vec<Inline>,
    },
    Heading {
        level: u8,
        children: Vec<Inline>,
    },
    Environment {
        env: String,
        body: Vec<BlockIr>,
    },
    Equation {
        tex: String,
    },
    Figure {
        asset: String,
        alt: String,
        caption: Vec<Inline>,
        layout: FigureLayout,
    },
    FigureGroup {
        caption: Vec<Inline>,
        layout: GridLayout,
        figures: Vec<FigureIr>,
    },
    Code {
        language: String,
        text: String,
    },
    Output {
        stream: OutputKind,
        text: String,
    },
    Table {
        caption: Vec<Inline>,
        align: Vec<Align>,
        header: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    Bibliography,
    List {
        start: Option<u64>,
        items: Vec<Vec<BlockIr>>,
    },
    Quote {
        children: Vec<BlockIr>,
    },
    Footnote {
        name: String,
        children: Vec<BlockIr>,
    },
    ThematicBreak,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookIr {
    pub schema_version: u32,
    pub parts: Vec<PartIr>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartIr {
    pub id: String,
    pub title: String,
    pub chapters: Vec<ChapterIr>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterIr {
    pub id: String,
    pub title: String,
    pub sections: Vec<SectionIr>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionIr {
    pub id: String,
    pub title: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading_span: Option<SourceSpan>,
    pub blocks: Vec<BlockIr>,
}

impl SectionIr {
    /// Internal unnumbered content before a chapter's first H2.
    pub fn is_intro(&self) -> bool {
        self.id.starts_with("auto-intro-")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefFormat {
    Default,
    Number,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    pub id: String,
    pub key: String,
    pub kind: String,
    pub title: Option<String>,
    pub section: Option<String>,
    pub span: Option<SourceSpan>,
    pub number: Option<String>,
    pub href: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedRefItem {
    #[serde(default, skip_serializing_if = "Availability::published")]
    pub availability: Availability,
    pub target: String,
    pub label: String,
    pub href: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedRef {
    pub occurrence: String,
    pub section: String,
    pub format: RefFormat,
    pub text: Option<String>,
    pub items: Vec<ResolvedRefItem>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedCitationItem {
    pub key: String,
    pub anchor: String,
    pub href: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedCitation {
    pub occurrence: String,
    pub section: String,
    pub text: String,
    pub items: Vec<ResolvedCitationItem>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BibliographyEntry {
    pub key: String,
    pub anchor: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BibliographyOutput {
    pub scope_key: String,
    pub target_href: String,
    pub inline_section: Option<String>,
    pub chapter_id: Option<String>,
    pub entries: Vec<BibliographyEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub kind: String,
    pub title: Option<String>,
    pub number: Option<String>,
    pub href: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdgeOccurrence {
    pub source_id: String,
    pub span: SourceSpan,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub kind: String,
    pub count: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub occurrences: Vec<GraphEdgeOccurrence>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Graph {
    pub schema_version: u32,
    pub max_local_nodes: usize,
    #[serde(default)]
    pub truncated: bool,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backlink {
    pub target: String,
    pub from: String,
    pub from_kind: String,
    pub from_title: Option<String>,
    pub from_number: Option<String>,
    pub from_href: String,
    pub kind: String,
    pub count: usize,
    pub occurrences: Vec<GraphEdgeOccurrence>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchItem {
    pub id: String,
    pub kind: String,
    pub kind_label: String,
    pub title: Option<String>,
    pub number: Option<String>,
    pub href: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    pub preview: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchIndex {
    pub schema_version: u32,
    pub items: Vec<SearchItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedBook {
    pub schema_version: u32,
    pub book: BookIr,
    pub symbols: BTreeMap<String, Symbol>,
    pub numbers: BTreeMap<String, String>,
    pub refs: Vec<ResolvedRef>,
    pub citations: Vec<ResolvedCitation>,
    pub bibliographies: Vec<BibliographyOutput>,
    #[serde(default)]
    pub graph: Graph,
    #[serde(default)]
    pub search: SearchIndex,
    #[serde(default)]
    pub uses_bundled_csl: bool,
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
    pub id: String,
    pub title: String,
    pub article: bool,
    pub prefix: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectIr {
    pub schema_version: u32,
    pub works: Vec<WorkIr>,
    pub graph: Graph,
    pub search: SearchIndex,
}
pub type DiagResult<T> = Result<T, Box<Diagnostic>>;

pub struct Artifact {
    pub path: String,
    pub bytes: Vec<u8>,
}

pub struct IncrementalRenderOutput {
    pub artifacts: Vec<Artifact>,
    pub page_hashes: BTreeMap<String, String>,
    pub reused_pages: usize,
    pub rendered_pages: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    #[default]
    Published,
    PreviewOnly,
}
impl Availability {
    fn published(&self) -> bool {
        *self == Self::Published
    }
}
#[derive(Clone, Debug, Ord, PartialOrd, PartialEq, Eq)]
pub struct WorkId(pub String);
#[derive(Clone, Debug, Ord, PartialOrd, PartialEq, Eq)]
pub struct QualifiedId {
    pub work: WorkId,
    pub object: String,
}
impl QualifiedId {
    pub fn parse(s: &str) -> Option<Self> {
        let (w, o) = s.split_once("::")?;
        (valid_id(w) && valid_id(o)).then(|| Self {
            work: WorkId(w.into()),
            object: o.into(),
        })
    }
}
pub fn valid_target(s: &str) -> bool {
    valid_id(s) || QualifiedId::parse(s).is_some()
}

#[derive(Default)]
pub struct PreviewIndex {
    pub by_id: BTreeMap<String, String>,
    pub by_span: Vec<(SourceSpan, String)>,
}

impl PreviewIndex {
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

pub trait OutputBackend {
    fn previews(&self, _c: &crate::Config, _b: &ResolvedBook, _at_root: bool) -> PreviewIndex {
        PreviewIndex::default()
    }
    fn landing(
        &self,
        _config: &crate::Config,
        _works: &[crate::Publication],
        _graph: &Graph,
        _search: &SearchIndex,
    ) -> DiagResult<Vec<Artifact>> {
        Err(Box::new(Diagnostic::error(
            "E0002",
            "Backend does not support collections",
            None,
        )))
    }
    fn render(&self, book: &ResolvedBook, config: &crate::Config) -> DiagResult<Vec<Artifact>>;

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
pub const CONTAINERS: &[&str] = &["table", "figure-group", "bibliography"];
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

pub const UNNUMBERED_ENVIRONMENTS: &[&str] =
    &["proof", "solution", "remark", "assumption", "notation"];
pub const PROVABLE_ENVIRONMENTS: &[&str] = &[
    "theorem",
    "lemma",
    "corollary",
    "proposition",
    "conjecture",
    "property",
    "identity",
];

pub fn default_numbered(env: &str) -> bool {
    !UNNUMBERED_ENVIRONMENTS.contains(&env)
}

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

pub fn valid_id(id: &str) -> bool {
    id.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        && !id.starts_with("auto-")
}

pub fn valid_env_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn valid_attr_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn validate_rel_posix_path(path: &str) -> Result<(), &'static str> {
    if path.is_empty() {
        return Err("路径不能为空");
    }
    if path.starts_with('/') || path.ends_with('/') {
        return Err("路径必须为相对 POSIX 路径且不能以 / 开头或结尾");
    }
    if path.contains('\\') || path.contains(':') || path.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err("路径包含非法字符（反斜杠、冒号或控制字符）");
    }
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err("路径不能包含空段、. 或 ..");
        }
        if segment.ends_with(' ') || segment.ends_with('.') {
            return Err("路径段不能以空格或点号结尾");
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
            return Err("路径包含 Windows 保留设备名");
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestFile {
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub schema_version: u32,
    pub config_hash: String,
    pub files: Vec<ManifestFile>,
    pub page_ids: Vec<String>,
    pub generation: String,
}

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
