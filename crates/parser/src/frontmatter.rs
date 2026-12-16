//! Zero-dependency, UTF-8 byte-span-preserving YAML Frontmatter parser for Texel v2.
//!
//! Splits an optional leading `---` YAML frontmatter block from a Markdown document,
//! parses typed keys/values (scalars, booleans, inline flow arrays, block sequences)
//! with exact byte spans, and provides `parse_with_frontmatter` to parse the remaining
//! Markdown body while keeping every AST and diagnostic span aligned to the original file.

use crate::parse_with_envs;
use std::collections::BTreeMap;
use texel_core::{
    AstNode, Block, Diagnostic, EnvironmentConfig, Inline, InlineKind, ParseResult, SourceFile,
    SourceSpan,
};

/// Typed YAML Frontmatter value carrying its original UTF-8 byte span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrontmatterValue {
    /// Scalar text (unquoted, single-quoted, or double-quoted).
    Scalar(String),
    /// Boolean literal (`true` or `false`).
    Bool(bool),
    /// Ordered sequence of scalar items with per-item spans.
    List(Vec<SpannedScalar>),
}

/// Scalar string paired with its exact UTF-8 byte span in the source file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpannedScalar {
    /// Decoded string value.
    pub value: String,
    /// Exact UTF-8 byte range in the source file.
    pub span: SourceSpan,
}

/// Single Frontmatter key-value entry with spans for both key and value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontmatterEntry {
    /// Key name.
    pub key: String,
    /// Exact UTF-8 byte span of the key.
    pub key_span: SourceSpan,
    /// Decoded value.
    pub value: FrontmatterValue,
    /// Exact UTF-8 byte span of the value.
    pub value_span: SourceSpan,
}

/// Parsed YAML Frontmatter mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedFrontmatter {
    /// Entries keyed by field name in deterministic order.
    pub entries: BTreeMap<String, FrontmatterEntry>,
    /// Span covering the entire frontmatter block including delimiters.
    pub block_span: SourceSpan,
}

impl ParsedFrontmatter {
    /// Returns a scalar string entry if present; emits a type error diagnostic if not a scalar.
    pub fn get_string(
        &self,
        key: &str,
        file: &SourceFile,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<SpannedScalar> {
        let entry = self.entries.get(key)?;
        match &entry.value {
            FrontmatterValue::Scalar(s) => Some(SpannedScalar {
                value: s.clone(),
                span: entry.value_span.clone(),
            }),
            FrontmatterValue::Bool(b) => Some(SpannedScalar {
                value: b.to_string(),
                span: entry.value_span.clone(),
            }),
            FrontmatterValue::List(_) => {
                let mut d = Diagnostic::error(
                    "E0002",
                    format!("Frontmatter field `{key}` must be a string, not a list"),
                    Some(entry.value_span.clone()),
                );
                d.position = file.position(entry.value_span.start);
                diags.push(d);
                None
            }
        }
    }

    /// Returns a boolean entry if present; emits a type error diagnostic if not a boolean.
    pub fn get_bool(
        &self,
        key: &str,
        file: &SourceFile,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<bool> {
        let entry = self.entries.get(key)?;
        match &entry.value {
            FrontmatterValue::Bool(b) => Some(*b),
            _ => {
                let mut d = Diagnostic::error(
                    "E0002",
                    format!("Frontmatter field `{key}` must be a boolean (`true` or `false`)"),
                    Some(entry.value_span.clone()),
                );
                d.position = file.position(entry.value_span.start);
                diags.push(d);
                None
            }
        }
    }

    /// Returns a string list entry (or single scalar coerced when `allow_scalar` is true).
    pub fn get_string_list(
        &self,
        key: &str,
        allow_scalar: bool,
        file: &SourceFile,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<(Vec<SpannedScalar>, SourceSpan)> {
        let entry = self.entries.get(key)?;
        match &entry.value {
            FrontmatterValue::List(items) => Some((items.clone(), entry.value_span.clone())),
            FrontmatterValue::Scalar(s) if allow_scalar => Some((
                vec![SpannedScalar {
                    value: s.clone(),
                    span: entry.value_span.clone(),
                }],
                entry.value_span.clone(),
            )),
            _ => {
                let mut d = Diagnostic::error(
                    "E0002",
                    format!("Frontmatter field `{key}` must be a list of strings"),
                    Some(entry.value_span.clone()),
                );
                d.position = file.position(entry.value_span.start);
                diags.push(d);
                None
            }
        }
    }
}

/// Result of splitting and parsing leading YAML Frontmatter from a source file.
#[derive(Clone, Debug)]
pub struct FrontmatterSplit {
    /// Parsed frontmatter block if the file begins with `---`.
    pub frontmatter: Option<ParsedFrontmatter>,
    /// Exact UTF-8 byte offset where the Markdown body begins.
    pub body_start: usize,
    /// Any frontmatter syntax or duplicate-key diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}

/// Result of parsing a Markdown file with optional leading YAML Frontmatter.
#[derive(Clone, Debug)]
pub struct DocumentParseResult {
    /// Parsed YAML Frontmatter if present.
    pub frontmatter: Option<ParsedFrontmatter>,
    /// Byte offset where the Markdown body starts.
    pub body_start: usize,
    /// Markdown AST and combined diagnostics with spans aligned to the full source file.
    pub parsed: ParseResult,
}

/// Split and parse optional leading YAML Frontmatter without modifying the original source text.
///
/// ```
/// use texel_core::SourceFile;
/// use texel_parser::frontmatter::{split_frontmatter, FrontmatterValue};
/// let src = SourceFile::new("a.md", "---\ntitle: Hello\ntags: [a, b]\n---\n\n# Hello\n".into());
/// let res = split_frontmatter(&src);
/// assert!(res.diagnostics.is_empty());
/// let fm = res.frontmatter.unwrap();
/// assert_eq!(fm.entries["title"].value, FrontmatterValue::Scalar("Hello".into()));
/// assert_eq!(&src.text[res.body_start..], "\n# Hello\n");
/// ```
pub fn split_frontmatter(source: &SourceFile) -> FrontmatterSplit {
    let text = &source.text;
    let bom_len = if text.starts_with('\u{feff}') { 3 } else { 0 };
    let rest = &text[bom_len..];

    let Some(first_line_end) = find_line_end(rest) else {
        return FrontmatterSplit {
            frontmatter: None,
            body_start: bom_len,
            diagnostics: Vec::new(),
        };
    };
    let first_line = strip_cr(&rest[..first_line_end.0]);
    if first_line != "---" {
        return FrontmatterSplit {
            frontmatter: None,
            body_start: bom_len,
            diagnostics: Vec::new(),
        };
    }

    let yaml_start = bom_len + first_line_end.1;
    let mut cursor = yaml_start;
    let mut close_span: Option<(usize, usize)> = None;
    let mut lines: Vec<(usize, usize)> = Vec::new();

    while cursor < text.len() {
        let slice = &text[cursor..];
        let (content_len, next_rel) = find_line_end(slice).unwrap_or((slice.len(), slice.len()));
        let line_no_cr = strip_cr(&slice[..content_len]);
        if line_no_cr == "---" || line_no_cr == "..." {
            close_span = Some((cursor, cursor + next_rel));
            break;
        }
        lines.push((cursor, cursor + content_len));
        cursor += next_rel;
    }

    let Some((_close_start, body_start)) = close_span else {
        let mut d = Diagnostic::error(
            "E0101",
            "Unclosed YAML frontmatter block (missing closing `---`)",
            Some(SourceSpan::new(&source.id, bom_len, bom_len + 3)),
        );
        d.position = source.position(bom_len);
        return FrontmatterSplit {
            frontmatter: None,
            body_start: text.len(),
            diagnostics: vec![d],
        };
    };

    let mut entries: BTreeMap<String, FrontmatterEntry> = BTreeMap::new();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut idx = 0usize;

    while idx < lines.len() {
        let (line_start, line_end) = lines[idx];
        let raw_line = strip_cr(&text[line_start..line_end]);
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            idx += 1;
            continue;
        }
        if raw_line.starts_with('\t') {
            push_err(
                source,
                &mut diagnostics,
                "E0002",
                "YAML frontmatter does not allow leading tab indentation; use spaces",
                line_start,
                line_start + 1,
            );
            idx += 1;
            continue;
        }
        if raw_line.starts_with(' ') {
            push_err(
                source,
                &mut diagnostics,
                "E0002",
                "Unexpected indented line in YAML frontmatter",
                line_start,
                line_end,
            );
            idx += 1;
            continue;
        }

        let Some(colon_rel) = raw_line.find(':') else {
            push_err(
                source,
                &mut diagnostics,
                "E0002",
                "Expected `key: value` mapping entry in YAML frontmatter",
                line_start,
                line_end,
            );
            idx += 1;
            continue;
        };

        let key_raw = &raw_line[..colon_rel];
        let key = key_raw.trim();
        if key.is_empty() {
            push_err(
                source,
                &mut diagnostics,
                "E0002",
                "Empty key in YAML frontmatter",
                line_start,
                line_start + colon_rel + 1,
            );
            idx += 1;
            continue;
        }
        let key_leading = key_raw.len() - key_raw.trim_start().len();
        let key_start = line_start + key_leading;
        let key_end = key_start + key.len();
        let key_span = SourceSpan::new(&source.id, key_start, key_end);

        let after_colon_start = line_start + colon_rel + 1;
        let after_colon = &raw_line[colon_rel + 1..];
        let after_trimmed = strip_inline_comment(after_colon).trim();

        if after_trimmed.is_empty() {
            // Check for indented block sequence (`  - item`) on following lines.
            let mut items = Vec::new();
            let mut list_start: Option<usize> = None;
            let mut list_end: usize = after_colon_start;
            let mut j = idx + 1;
            while j < lines.len() {
                let (ls, le) = lines[j];
                let sub_raw = strip_cr(&text[ls..le]);
                let sub_trim = sub_raw.trim();
                if sub_trim.is_empty() || sub_trim.starts_with('#') {
                    j += 1;
                    continue;
                }
                if sub_raw.starts_with('\t') {
                    push_err(
                        source,
                        &mut diagnostics,
                        "E0002",
                        "YAML frontmatter list items must use spaces, not tabs",
                        ls,
                        ls + 1,
                    );
                    j += 1;
                    continue;
                }
                let indent = sub_raw.len() - sub_raw.trim_start_matches(' ').len();
                let after_indent = &sub_raw[indent..];
                if after_indent == "-" || after_indent.starts_with("- ") {
                    let dash_abs = ls + indent;
                    let item_raw = after_indent.strip_prefix('-').unwrap_or("");
                    let item_uncommented = strip_inline_comment(item_raw);
                    let item_lead = item_uncommented.len() - item_uncommented.trim_start().len();
                    let item_trimmed = item_uncommented.trim();
                    let item_start = dash_abs + 1 + item_lead;
                    let item_end = item_start + item_trimmed.len();
                    match parse_scalar_token(item_trimmed, source, item_start, item_end) {
                        Ok(val) => {
                            if list_start.is_none() {
                                list_start = Some(dash_abs);
                            }
                            list_end = item_end;
                            items.push(SpannedScalar {
                                value: val,
                                span: SourceSpan::new(&source.id, item_start, item_end),
                            });
                        }
                        Err(d) => diagnostics.push(*d),
                    }
                    j += 1;
                } else {
                    break;
                }
            }
            let val_span = SourceSpan::new(
                &source.id,
                list_start.unwrap_or(after_colon_start),
                list_end,
            );
            insert_entry(
                source,
                &mut entries,
                &mut diagnostics,
                FrontmatterEntry {
                    key: key.to_owned(),
                    key_span,
                    value: FrontmatterValue::List(items),
                    value_span: val_span,
                },
            );
            idx = j;
            continue;
        }

        let val_lead = after_colon.len() - after_colon.trim_start().len();
        let val_start = after_colon_start + val_lead;
        let val_end = val_start + after_trimmed.len();
        let value_span = SourceSpan::new(&source.id, val_start, val_end);

        if after_trimmed.starts_with('[') {
            match parse_flow_list(after_trimmed, source, val_start, val_end) {
                Ok(items) => insert_entry(
                    source,
                    &mut entries,
                    &mut diagnostics,
                    FrontmatterEntry {
                        key: key.to_owned(),
                        key_span,
                        value: FrontmatterValue::List(items),
                        value_span,
                    },
                ),
                Err(d) => diagnostics.push(*d),
            }
        } else if after_trimmed == "true" {
            insert_entry(
                source,
                &mut entries,
                &mut diagnostics,
                FrontmatterEntry {
                    key: key.to_owned(),
                    key_span,
                    value: FrontmatterValue::Bool(true),
                    value_span,
                },
            );
        } else if after_trimmed == "false" {
            insert_entry(
                source,
                &mut entries,
                &mut diagnostics,
                FrontmatterEntry {
                    key: key.to_owned(),
                    key_span,
                    value: FrontmatterValue::Bool(false),
                    value_span,
                },
            );
        } else {
            match parse_scalar_token(after_trimmed, source, val_start, val_end) {
                Ok(scalar) => insert_entry(
                    source,
                    &mut entries,
                    &mut diagnostics,
                    FrontmatterEntry {
                        key: key.to_owned(),
                        key_span,
                        value: FrontmatterValue::Scalar(scalar),
                        value_span,
                    },
                ),
                Err(d) => diagnostics.push(*d),
            }
        }
        idx += 1;
    }

    FrontmatterSplit {
        frontmatter: Some(ParsedFrontmatter {
            entries,
            block_span: SourceSpan::new(&source.id, bom_len, body_start),
        }),
        body_start,
        diagnostics,
    }
}

/// Parse a Markdown source with optional leading YAML Frontmatter, shifting all AST and
/// diagnostic spans back to exact UTF-8 byte offsets in the original file.
pub fn parse_with_frontmatter(
    source: &SourceFile,
    custom_envs: &BTreeMap<String, EnvironmentConfig>,
) -> DocumentParseResult {
    let split = split_frontmatter(source);
    let body_source = SourceFile::new(&source.id, source.text[split.body_start..].to_owned());
    let mut parsed = parse_with_envs(&body_source, custom_envs);
    if split.body_start > 0 {
        shift_blocks(&mut parsed.ast.blocks, split.body_start);
        for diag in &mut parsed.diagnostics {
            if let Some(sp) = &mut diag.primary {
                sp.start += split.body_start;
                sp.end += split.body_start;
                diag.position = source.position(sp.start);
            }
            for rel in &mut diag.related {
                rel.start += split.body_start;
                rel.end += split.body_start;
            }
            if !diag.related.is_empty() {
                diag.related_positions = diag
                    .related
                    .iter()
                    .filter_map(|s| source.position(s.start))
                    .collect();
            }
        }
    }
    let mut combined = split.diagnostics;
    combined.append(&mut parsed.diagnostics);
    parsed.diagnostics = combined;
    DocumentParseResult {
        frontmatter: split.frontmatter,
        body_start: split.body_start,
        parsed,
    }
}

fn shift_blocks(blocks: &mut [AstNode], offset: usize) {
    for node in blocks {
        node.span.start += offset;
        node.span.end += offset;
        match &mut node.value {
            Block::Paragraph { children } => shift_inlines(children, offset),
            Block::Heading {
                children, attrs, ..
            } => {
                shift_inlines(children, offset);
                for attr in attrs {
                    attr.span.start += offset;
                    attr.span.end += offset;
                }
            }
            Block::Quote { children } | Block::Footnote { children, .. } => {
                shift_blocks(children, offset);
            }
            Block::List { items, .. } => {
                for item in items {
                    shift_blocks(item, offset);
                }
            }
            Block::Table { header, rows, .. } => {
                for cell in header {
                    shift_inlines(cell, offset);
                }
                for row in rows {
                    for cell in row {
                        shift_inlines(cell, offset);
                    }
                }
            }
            Block::Container {
                attrs, children, ..
            } => {
                for attr in attrs {
                    attr.span.start += offset;
                    attr.span.end += offset;
                }
                shift_blocks(children, offset);
            }
            Block::Callout {
                title, children, ..
            } => {
                shift_inlines(title, offset);
                shift_blocks(children, offset);
            }
            Block::DisplayMath { attrs, .. } | Block::Figure { attrs, .. } => {
                for attr in attrs {
                    attr.span.start += offset;
                    attr.span.end += offset;
                }
            }
            Block::Code { .. }
            | Block::ThematicBreak
            | Block::Include { .. }
            | Block::Invalid { .. } => {}
        }
    }
}

fn shift_inlines(inlines: &mut [Inline], offset: usize) {
    for inline in inlines {
        inline.span.start += offset;
        inline.span.end += offset;
        match &mut inline.value {
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => shift_inlines(children, offset),
            _ => {}
        }
    }
}

fn insert_entry(
    source: &SourceFile,
    entries: &mut BTreeMap<String, FrontmatterEntry>,
    diagnostics: &mut Vec<Diagnostic>,
    entry: FrontmatterEntry,
) {
    if let Some(prev) = entries.get(&entry.key) {
        let mut d = Diagnostic::error(
            "E0102",
            format!("Duplicate key `{}` in YAML frontmatter", entry.key),
            Some(entry.key_span.clone()),
        );
        d.position = source.position(entry.key_span.start);
        d.related.push(prev.key_span.clone());
        if let Some(pos) = source.position(prev.key_span.start) {
            d.related_positions.push(pos);
        }
        diagnostics.push(d);
    } else {
        entries.insert(entry.key.clone(), entry);
    }
}

fn push_err(
    source: &SourceFile,
    diagnostics: &mut Vec<Diagnostic>,
    code: &str,
    msg: &str,
    start: usize,
    end: usize,
) {
    let mut d = Diagnostic::error(code, msg, Some(SourceSpan::new(&source.id, start, end)));
    d.position = source.position(start);
    diagnostics.push(d);
}

fn find_line_end(s: &str) -> Option<(usize, usize)> {
    s.find('\n').map(|pos| (pos, pos + 1))
}

fn strip_cr(s: &str) -> &str {
    s.strip_suffix('\r').unwrap_or(s)
}

fn strip_inline_comment(s: &str) -> &str {
    let bytes = s.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if in_double {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_double = false;
            }
        } else if in_single {
            if b == b'\'' {
                in_single = false;
            }
        } else {
            match b {
                b'"' => in_double = true,
                b'\'' => in_single = true,
                b'#' if i == 0 || bytes[i - 1].is_ascii_whitespace() => return &s[..i],
                _ => {}
            }
        }
    }
    s
}

fn parse_scalar_token(
    raw: &str,
    source: &SourceFile,
    start: usize,
    end: usize,
) -> Result<String, Box<Diagnostic>> {
    if raw.starts_with('"') {
        if !raw.ends_with('"') || raw.len() < 2 {
            let mut d = Diagnostic::error(
                "E0002",
                "Unclosed double-quoted string in YAML frontmatter",
                Some(SourceSpan::new(&source.id, start, end)),
            );
            d.position = source.position(start);
            return Err(Box::new(d));
        }
        return unescape_double_quoted(&raw[1..raw.len() - 1], source, start, end);
    }
    if raw.starts_with('\'') {
        if !raw.ends_with('\'') || raw.len() < 2 {
            let mut d = Diagnostic::error(
                "E0002",
                "Unclosed single-quoted string in YAML frontmatter",
                Some(SourceSpan::new(&source.id, start, end)),
            );
            d.position = source.position(start);
            return Err(Box::new(d));
        }
        return Ok(raw[1..raw.len() - 1].replace("''", "'"));
    }
    Ok(raw.to_owned())
}

fn unescape_double_quoted(
    inner: &str,
    source: &SourceFile,
    start: usize,
    end: usize,
) -> Result<String, Box<Diagnostic>> {
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('/') => out.push('/'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                let cp = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32);
                match cp {
                    Some(ch) => out.push(ch),
                    None => {
                        let mut d = Diagnostic::error(
                            "E0002",
                            "Invalid \\uXXXX escape in YAML frontmatter string",
                            Some(SourceSpan::new(&source.id, start, end)),
                        );
                        d.position = source.position(start);
                        return Err(Box::new(d));
                    }
                }
            }
            _ => {
                let mut d = Diagnostic::error(
                    "E0002",
                    "Unsupported escape sequence in YAML frontmatter string",
                    Some(SourceSpan::new(&source.id, start, end)),
                );
                d.position = source.position(start);
                return Err(Box::new(d));
            }
        }
    }
    Ok(out)
}

fn parse_flow_list(
    raw: &str,
    source: &SourceFile,
    start: usize,
    end: usize,
) -> Result<Vec<SpannedScalar>, Box<Diagnostic>> {
    if !raw.ends_with(']') {
        let mut d = Diagnostic::error(
            "E0002",
            "Unclosed inline array `[...]` in YAML frontmatter",
            Some(SourceSpan::new(&source.id, start, end)),
        );
        d.position = source.position(start);
        return Err(Box::new(d));
    }
    let inner = &raw[1..raw.len() - 1];
    if inner.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut items = Vec::new();
    let mut seg_start = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let bytes = inner.as_bytes();
    for i in 0..=bytes.len() {
        let at_end = i == bytes.len();
        let b = if at_end { b',' } else { bytes[i] };
        if !at_end {
            if in_double {
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == b'"' {
                    in_double = false;
                }
                continue;
            }
            if in_single {
                if b == b'\'' {
                    in_single = false;
                }
                continue;
            }
            match b {
                b'"' => {
                    in_double = true;
                    continue;
                }
                b'\'' => {
                    in_single = true;
                    continue;
                }
                _ => {}
            }
        }
        if b == b',' {
            let seg = &inner[seg_start..i];
            let trimmed = seg.trim();
            if !(at_end && trimmed.is_empty()) {
                let lead = seg.len() - seg.trim_start().len();
                let item_start = start + 1 + seg_start + lead;
                let item_end = item_start + trimmed.len();
                let value = parse_scalar_token(trimmed, source, item_start, item_end)?;
                items.push(SpannedScalar {
                    value,
                    span: SourceSpan::new(&source.id, item_start, item_end),
                });
            }
            seg_start = i + 1;
        }
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scalars_lists_booleans_and_shifts_markdown_spans() {
        let text = "---\r\ntitle: \"理解奇异值分解\"\r\ndraft: false\r\ntags: [线性代数, '矩阵分析']\r\nparts:\r\n  - calculus # comment\r\n  - lab\r\n---\r\n\r\n# 理解奇异值分解\r\n";
        let src = SourceFile::new("blogs/svd/index.md", text.to_owned());
        let doc = parse_with_frontmatter(&src, &BTreeMap::new());
        assert!(
            doc.parsed.diagnostics.is_empty(),
            "{:?}",
            doc.parsed.diagnostics
        );
        let fm = doc.frontmatter.expect("frontmatter");
        assert_eq!(
            fm.entries["title"].value,
            FrontmatterValue::Scalar("理解奇异值分解".into())
        );
        assert_eq!(fm.entries["draft"].value, FrontmatterValue::Bool(false));
        match &fm.entries["parts"].value {
            FrontmatterValue::List(items) => {
                let vals: Vec<_> = items.iter().map(|i| i.value.as_str()).collect();
                assert_eq!(vals, vec!["calculus", "lab"]);
            }
            other => panic!("unexpected: {other:?}"),
        }
        let h1 = &doc.parsed.ast.blocks[0];
        assert_eq!(
            &src.text[h1.span.start..h1.span.end].trim(),
            &"# 理解奇异值分解"
        );
    }

    #[test]
    fn rejects_unclosed_and_duplicate_keys() {
        let unclosed = SourceFile::new("bad.md", "---\ntitle: Oops\n# Body\n".into());
        let res = split_frontmatter(&unclosed);
        assert_eq!(res.diagnostics[0].code, "E0101");

        let dup = SourceFile::new("dup.md", "---\ntitle: A\ntitle: B\n---\n".into());
        let res2 = split_frontmatter(&dup);
        assert_eq!(res2.diagnostics[0].code, "E0102");
        assert_eq!(res2.diagnostics[0].related.len(), 1);
    }
}
