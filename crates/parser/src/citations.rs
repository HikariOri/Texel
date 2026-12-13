//! Structured parser for BibTeX/CSL citation groups: `[@key, pp. 8-10; @other]`.

use texel_core::tr;
use texel_core::{DiagResult, Diagnostic, SourceSpan};

/// Unit of a citation locator passed to the bibliography processor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParsedLocatorKind {
    /// A page or range introduced by `p.` or `pp.`.
    Page,
    /// A chapter introduced by `ch.`.
    Chapter,
}

/// One citation before bibliography lookup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCitationItem {
    /// Case-sensitive source key without `@`.
    pub key: String,
    /// Optional locator kind and its trimmed value.
    pub locator: Option<(ParsedLocatorKind, String)>,
}

/// Parse a bracketed citation group in source order. `span` locates the entire
/// group for diagnostics. Bibliography lookup happens during compilation.
///
/// # Errors
/// Returns `E0103` for malformed brackets, keys or locators.
///
/// ```
/// use texel_core::SourceSpan;
/// use texel_parser::citations::{parse_citation, ParsedLocatorKind};
/// let raw = "[@one, pp. 8-10; @two]";
/// let items = parse_citation(raw, &SourceSpan::new("a.md", 0, raw.len())).unwrap();
/// assert_eq!(items[0].locator, Some((ParsedLocatorKind::Page, "8-10".into())));
/// assert_eq!(items[1].key, "two");
/// ```
pub fn parse_citation(raw: &str, span: &SourceSpan) -> DiagResult<Vec<ParsedCitationItem>> {
    let inner = raw
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| {
            Box::new(Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "文献引用格式非法：{raw}",
                    "Invalid citation syntax ({raw})",
                    "文献引用の構文が無効です（{raw}）"
                ),
                Some(span.clone()),
            ))
        })?;
    let mut items = Vec::new();
    for segment in inner.split(';') {
        let trimmed = segment.trim();
        let Some(rest) = trimmed.strip_prefix('@') else {
            return Err(Box::new(Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "文献引用条目必须以 @key 开头：{trimmed}",
                    "Start each citation entry with @key ({trimmed})",
                    "文献引用の各項目を @key で始めてください（{trimmed}）"
                ),
                Some(span.clone()),
            )));
        };
        let (key_part, locator_part) = match rest.split_once(',') {
            Some((k, loc)) => (k.trim(), Some(loc.trim())),
            None => (rest.trim(), None),
        };
        if key_part.is_empty()
            || key_part
                .bytes()
                .any(|b| b.is_ascii_whitespace() || b == b',' || b == b';')
        {
            return Err(Box::new(Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "无效文献 key：{key_part}",
                    "Invalid citation key {key_part}",
                    "引用キー {key_part} が無効です"
                ),
                Some(span.clone()),
            )));
        }
        let locator = match locator_part {
            None => None,
            Some(loc) => {
                let parsed = if let Some(v) = loc.strip_prefix("pp.") {
                    Some((ParsedLocatorKind::Page, v.trim()))
                } else if let Some(v) = loc.strip_prefix("p.") {
                    Some((ParsedLocatorKind::Page, v.trim()))
                } else {
                    loc.strip_prefix("ch.")
                        .map(|v| (ParsedLocatorKind::Chapter, v.trim()))
                };
                match parsed {
                    Some((kind, val)) if !val.is_empty() => Some((kind, val.to_owned())),
                    _ => {
                        return Err(Box::new(Diagnostic::error(
                            "E0103",
                            tr!(
                                format,
                                "无效文献 locator（仅支持 p.、pp.、ch.）：{loc}",
                                "Invalid locator {loc}. Use p., pp. or ch.",
                                "引用位置 {loc} が無効です。p.、pp.、ch. を使用してください"
                            ),
                            Some(span.clone()),
                        )));
                    }
                }
            }
        };
        items.push(ParsedCitationItem {
            key: key_part.to_owned(),
            locator,
        });
    }
    if items.is_empty() {
        return Err(Box::new(Diagnostic::error(
            "E0103",
            tr!(
                "文献引用不能为空",
                "Citations cannot be empty",
                "文献引用は空にできません"
            ),
            Some(span.clone()),
        )));
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_citation_groups_and_locators() {
        let span = SourceSpan::new("notes/a.md", 0, 20);
        let items = parse_citation("[@zh, pp. 8-10; @rudin1976, ch. 2]", &span).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].key, "zh");
        assert_eq!(
            items[0].locator,
            Some((ParsedLocatorKind::Page, "8-10".into()))
        );
        assert_eq!(items[1].key, "rudin1976");
        assert_eq!(
            items[1].locator,
            Some((ParsedLocatorKind::Chapter, "2".into()))
        );
        assert_eq!(
            parse_citation("[@zh, sec. 1]", &span).unwrap_err().code,
            "E0103"
        );
    }
}
