//! Source-preserving spacing for Markdown prose.
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use texel_core::{
    AstNode, Block, DiagResult, Diagnostic, EnvironmentConfig, Inline, InlineKind, SourceFile, tr,
};

#[derive(Default, Deserialize)]
struct Settings {
    #[serde(default)]
    environments: BTreeMap<String, EnvironmentConfig>,
}

/// Format Chinese prose using original UTF-8 offsets and optional JSON environment config.
/// Only inserts ASCII spaces. The caller controls file access and persistence.
///
/// ```
/// use texel_core::SourceFile;
/// use texel_compiler::format_markdown;
/// let source = SourceFile::new("demo.md", "用Rust计算$x+y$。".into());
/// let output = format_markdown(&source, None).unwrap();
/// assert_eq!(output, "用 Rust 计算 $x+y$。");
/// assert_eq!(source.text, "用Rust计算$x+y$。");
/// ```
///
/// # Errors
/// Rejects invalid environment settings, parser errors and unstable edits.
pub fn format_markdown(source: &SourceFile, config_json: Option<&str>) -> DiagResult<String> {
    let settings: Settings = match config_json {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(raw).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0002",
                tr!(
                    "无法读取环境配置",
                    "Invalid environment configuration",
                    "環境設定が無効です"
                ),
                None,
            ))
        })?,
        _ => Settings::default(),
    };
    let plan = |file: &SourceFile| -> DiagResult<BTreeSet<usize>> {
        let parsed = texel_parser::parse_with_envs(file, &settings.environments);
        if let Some(mut d) = parsed.diagnostics.into_iter().next() {
            d.position = d.primary.as_ref().and_then(|s| file.position(s.start));
            return Err(Box::new(d));
        }
        let mut edits = Spacing {
            text: &file.text,
            offsets: BTreeSet::new(),
        };
        edits.blocks(&parsed.ast.blocks);
        Ok(edits.offsets)
    };
    let offsets = plan(source)?;
    if offsets.is_empty() {
        return Ok(source.text.clone());
    }
    let mut result = String::with_capacity(source.text.len() + offsets.len());
    let mut last = 0;
    for offset in offsets {
        // All offsets are char boundaries from checked source slices.
        result.push_str(&source.text[last..offset]);
        result.push(' ');
        last = offset;
    }
    result.push_str(&source.text[last..]);
    let formatted = SourceFile::new(&source.id, result);
    if !plan(&formatted)?.is_empty() {
        return Err(Box::new(Diagnostic::error(
            "E0002",
            tr!(
                "排版结果不稳定，请手动检查",
                "Formatting is unstable. Review the source.",
                "整形結果が安定しません。原稿を確認してください"
            ),
            None,
        )));
    }
    Ok(formatted.text)
}

fn han(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{20000}'..='\u{2fa1f}')
}

struct Spacing<'a> {
    text: &'a str,
    offsets: BTreeSet<usize>,
}

impl Spacing<'_> {
    fn blocks(&mut self, nodes: &[AstNode]) {
        for node in nodes {
            match &node.value {
                Block::Paragraph { children } => self.inlines(children),
                Block::Container { children, .. } | Block::Footnote { children, .. } => {
                    self.blocks(children)
                }
                Block::List { items, .. } => {
                    for item in items {
                        self.blocks(item);
                    }
                }
                Block::Table { header, rows, .. } => {
                    for cell in header.iter().chain(rows.iter().flatten()) {
                        self.inlines(cell);
                    }
                }
                // Headings can be bound to a manifest. Preserve quotes verbatim.
                _ => {}
            }
        }
    }

    fn inlines(&mut self, nodes: &[Inline]) {
        // The parser represents literal HTML with Text nodes too. Leave the
        // entire inline group alone, including quoted attributes and children.
        if nodes.iter().any(|node| {
            matches!(&node.value,
            InlineKind::Text { text } if text.contains(['<', '>']))
        }) {
            return;
        }
        for node in nodes {
            let span = &node.span;
            let Some(raw) = self.text.get(span.start..span.end) else {
                continue;
            };
            match &node.value {
                InlineKind::Text { text } if raw == text => self.prose(raw, span.start),
                InlineKind::Strong { children }
                | InlineKind::Emphasis { children }
                | InlineKind::Strike { children } => self.inlines(children),
                InlineKind::Math { .. }
                | InlineKind::Reference { .. }
                | InlineKind::Citation { .. }
                | InlineKind::Code { .. } => {
                    if self.text[..span.start].chars().next_back().is_some_and(han) {
                        self.offsets.insert(span.start);
                    }
                    if self.text[span.end..].starts_with(han) {
                        self.offsets.insert(span.end);
                    }
                }
                _ => {}
            }
        }
    }

    fn prose(&mut self, raw: &str, base: usize) {
        // Avoid interpreting bare paths, URLs, raw markup and escapes as prose.
        let mut start = base;
        for token in
            raw.split_inclusive(|c: char| c.is_whitespace() || "，。！？；、（）".contains(c))
        {
            if !token.contains(['/', '\\', '@', '<', '>', '`', '$', '&', '#', '_', '{', '}']) {
                self.word(token, start);
            }
            start += token.len();
        }
    }

    fn word(&mut self, token: &str, base: usize) {
        let mut prev = ' ';
        for (i, c) in token.char_indices() {
            let suffix = &token[i..];
            let mixed = (han(prev) && c.is_ascii_alphanumeric())
                || (han(c) && (prev.is_ascii_alphanumeric() || matches!(prev, '%' | '°')));
            let unit = prev.is_ascii_digit()
                && c.is_ascii_alphabetic()
                && matches!(
                    suffix.split(|ch: char| !ch.is_ascii_alphabetic()).next(),
                    Some(
                        "KB" | "MB"
                            | "GB"
                            | "TB"
                            | "KiB"
                            | "MiB"
                            | "GiB"
                            | "ms"
                            | "Hz"
                            | "kHz"
                            | "MHz"
                            | "GHz"
                            | "kg"
                            | "km"
                            | "cm"
                            | "mm"
                    )
                );
            let product = token[..i].ends_with("豆瓣") && suffix.starts_with("FM");
            if (mixed || unit) && !product {
                self.offsets.insert(base + i);
            }
            prev = c;
        }
    }
}

#[test]
fn format_preserves_blockquote_callout_and_formats_container_callout_body() {
    let raw = "> [!tip]+ 用Rust写作\n> 保留引用块Callout原样。\n\n::: callout {type=\"note\" title=\"提示\"}\n用Rust计算$x+y$。\n:::\n";
    let src = SourceFile::new("demo.md", raw.into());
    let formatted = format_markdown(&src, None).expect("format callouts");
    assert_eq!(
        formatted,
        "> [!tip]+ 用Rust写作\n> 保留引用块Callout原样。\n\n::: callout {type=\"note\" title=\"提示\"}\n用 Rust 计算 $x+y$。\n:::\n"
    );
}
