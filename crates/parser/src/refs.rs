//! Structured parser for Texel cross-reference expressions:
//! `@id`, `@ref(id, format="number" | text="...")`, and `@refs(id1, id2, ...)`.

use texel_core::tr;
use texel_core::{DiagResult, Diagnostic, RefFormat, SourceSpan, valid_id};

/// A cross-reference before symbol lookup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedReference {
    /// IDs in author order, including any work qualifiers.
    pub targets: Vec<String>,
    /// Requested label format.
    pub format: RefFormat,
    /// Explicit display text, if supplied.
    pub text: Option<String>,
    /// True for the `@refs` form.
    pub multi: bool,
}

/// Parse `raw` as one complete reference expression. The caller supplies its
/// source `span` for diagnostics. This does not check whether targets exist.
///
/// # Errors
/// Returns a diagnostic for malformed syntax, invalid IDs, duplicate parameters
/// or incompatible display options.
///
/// ```
/// use texel_core::SourceSpan;
/// use texel_parser::refs::parse_reference;
/// let raw = "@ref(algebra::thm-spectral)";
/// let span = SourceSpan::new("notes.md", 0, raw.len());
/// assert_eq!(parse_reference(raw, &span).unwrap().targets, ["algebra::thm-spectral"]);
/// let bad = SourceSpan::new("notes.md", 0, 4);
/// assert_eq!(parse_reference("@Bad", &bad).unwrap_err().primary, Some(bad));
/// ```
pub fn parse_reference(raw: &str, span: &SourceSpan) -> DiagResult<ParsedReference> {
    if let Some(inner) = raw.strip_prefix("@ref(").and_then(|s| s.strip_suffix(')')) {
        parse_single_ref(inner, span)
    } else if let Some(inner) = raw.strip_prefix("@refs(").and_then(|s| s.strip_suffix(')')) {
        parse_multi_ref(inner, span)
    } else if let Some(id) = raw.strip_prefix('@') {
        if !valid_id(id) {
            return Err(Box::new(Diagnostic::error(
                "E0206",
                tr!(
                    format,
                    "无效引用目标 ID：{id}",
                    "Invalid reference target ID {id}",
                    "参照先 ID {id} が無効です"
                ),
                Some(span.clone()),
            )));
        }
        Ok(ParsedReference {
            targets: vec![id.to_owned()],
            format: RefFormat::Default,
            text: None,
            multi: false,
        })
    } else {
        Err(Box::new(Diagnostic::error(
            "E0103",
            tr!(
                format,
                "无效引用语法：{raw}",
                "Invalid reference syntax ({raw})",
                "参照の構文が無効です（{raw}）"
            ),
            Some(span.clone()),
        )))
    }
}

fn parse_single_ref(inner: &str, span: &SourceSpan) -> DiagResult<ParsedReference> {
    let args = split_args(inner, span)?;
    if args.is_empty() {
        return Err(Box::new(Diagnostic::error(
            "E0103",
            tr!(
                "@ref(...) 缺少目标 ID",
                "Missing target ID in @ref(...)",
                "@ref(...) に参照先 ID がありません"
            ),
            Some(span.clone()),
        )));
    }
    let target = args[0].trim();
    if !texel_core::valid_target(target) {
        return Err(Box::new(Diagnostic::error(
            "E0206",
            tr!(
                format,
                "@ref 目标 ID 非法：{target}",
                "Invalid @ref target ID {target}",
                "@ref の参照先 ID {target} が無効です"
            ),
            Some(span.clone()),
        )));
    }

    let mut format: Option<RefFormat> = None;
    let mut text: Option<String> = None;

    for raw_arg in &args[1..] {
        let arg = raw_arg.trim();
        let Some((key, val)) = arg.split_once('=') else {
            return Err(Box::new(Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "@ref 参数必须为 key=value 形式：{arg}",
                    "Use key=value for @ref arguments ({arg})",
                    "@ref の引数は key=value 形式で指定してください（{arg}）"
                ),
                Some(span.clone()),
            )));
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "format" => {
                if format.is_some() {
                    return Err(Box::new(Diagnostic::error(
                        "E0102",
                        tr!(
                            "@ref 重复指定 format 参数",
                            "Duplicate @ref format argument",
                            "@ref の format 引数が重複しています"
                        ),
                        Some(span.clone()),
                    )));
                }
                let decoded = decode_string_or_bare(val, span)?;
                let parsed = match decoded.as_str() {
                    "default" => RefFormat::Default,
                    "number" => RefFormat::Number,
                    other => {
                        return Err(Box::new(Diagnostic::error(
                            "E0103",
                            tr!(
                                format,
                                "未知 @ref format 参数：{other}（仅支持 default 或 number）",
                                "Unknown @ref format {other}. Use default or number.",
                                "未知の @ref format 値 {other} です。default または number を指定してください"
                            ),
                            Some(span.clone()),
                        )));
                    }
                };
                format = Some(parsed);
            }
            "text" => {
                if text.is_some() {
                    return Err(Box::new(Diagnostic::error(
                        "E0102",
                        tr!(
                            "@ref 重复指定 text 参数",
                            "Duplicate @ref text argument",
                            "@ref の text 引数が重複しています"
                        ),
                        Some(span.clone()),
                    )));
                }
                if !val.starts_with('"') {
                    return Err(Box::new(Diagnostic::error(
                        "E0103",
                        tr!(
                            "@ref text 参数必须使用双引号字符串",
                            "Enclose @ref text in double quotes",
                            "@ref の text を二重引用符で囲んでください"
                        ),
                        Some(span.clone()),
                    )));
                }
                let decoded: String = serde_json::from_str(val).map_err(|_| {
                    Box::new(Diagnostic::error(
                        "E0103",
                        tr!(
                            "@ref text 字符串必须使用合法 JSON 转义",
                            "Use valid JSON escapes in @ref text",
                            "@ref の text に有効な JSON エスケープを使用してください"
                        ),
                        Some(span.clone()),
                    ))
                })?;
                if decoded.trim().is_empty() {
                    return Err(Box::new(Diagnostic::error(
                        "E0103",
                        tr!(
                            "@ref text 参数不能为空",
                            "@ref text cannot be empty",
                            "@ref の text は空にできません"
                        ),
                        Some(span.clone()),
                    )));
                }
                text = Some(decoded);
            }
            other => {
                return Err(Box::new(Diagnostic::error(
                    "E0103",
                    tr!(
                        format,
                        "未知 @ref 参数：{other}",
                        "Unknown @ref argument {other}",
                        "未知の @ref 引数 {other} です"
                    ),
                    Some(span.clone()),
                )));
            }
        }
    }

    if format.is_some() && text.is_some() {
        return Err(Box::new(Diagnostic::error(
            "E0103",
            tr!(
                "@ref 中 format 与 text 参数互斥，不能同时指定",
                "Specify either format or text in @ref, never both",
                "@ref の format と text は同時に指定できません"
            ),
            Some(span.clone()),
        )));
    }

    Ok(ParsedReference {
        targets: vec![target.to_owned()],
        format: format.unwrap_or(RefFormat::Default),
        text,
        multi: false,
    })
}

fn parse_multi_ref(inner: &str, span: &SourceSpan) -> DiagResult<ParsedReference> {
    let args = split_args(inner, span)?;
    if args.is_empty() {
        return Err(Box::new(Diagnostic::error(
            "E0103",
            tr!(
                "@refs(...) 至少需要一个目标 ID",
                "@refs(...) requires at least one target ID",
                "@refs(...) には少なくとも 1 つの参照先 ID が必要です"
            ),
            Some(span.clone()),
        )));
    }
    let mut targets = Vec::with_capacity(args.len());
    for raw_arg in args {
        let item = raw_arg.trim();
        if item.contains('=') {
            return Err(Box::new(Diagnostic::error(
                "E0103",
                tr!(
                    "@refs(...) 仅接受逗号分隔的目标 ID",
                    "@refs(...) accepts only comma-separated target IDs",
                    "@refs(...) には参照先 ID のみをカンマ区切りで指定してください"
                ),
                Some(span.clone()),
            )));
        }
        if !texel_core::valid_target(item) {
            return Err(Box::new(Diagnostic::error(
                "E0206",
                tr!(
                    format,
                    "@refs 目标 ID 非法：{item}",
                    "Invalid @refs target ID {item}",
                    "@refs の参照先 ID {item} が無効です"
                ),
                Some(span.clone()),
            )));
        }
        targets.push(item.to_owned());
    }
    Ok(ParsedReference {
        targets,
        format: RefFormat::Default,
        text: None,
        multi: true,
    })
}

fn decode_string_or_bare(val: &str, span: &SourceSpan) -> DiagResult<String> {
    if val.starts_with('"') {
        serde_json::from_str::<String>(val).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0103",
                tr!(
                    "引用参数字符串必须使用合法 JSON 转义",
                    "Use valid JSON escapes in reference argument strings",
                    "参照の引数文字列に有効な JSON エスケープを使用してください"
                ),
                Some(span.clone()),
            ))
        })
    } else if !val.is_empty() && val.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        Ok(val.to_owned())
    } else {
        Err(Box::new(Diagnostic::error(
            "E0103",
            tr!(
                format,
                "无效引用参数值：{val}",
                "Invalid reference argument value {val}",
                "参照の引数値 {val} が無効です"
            ),
            Some(span.clone()),
        )))
    }
}

fn split_args<'a>(inner: &'a str, span: &SourceSpan) -> DiagResult<Vec<&'a str>> {
    if inner.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut args = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    let mut escaped = false;
    for (idx, ch) in inner.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && ch == ',' {
            args.push(&inner[start..idx]);
            start = idx + 1;
        }
    }
    if quoted {
        return Err(Box::new(Diagnostic::error(
            "E0101",
            tr!(
                "引用参数字符串未闭合",
                "Unclosed string in reference arguments",
                "参照の引数文字列が閉じていません"
            ),
            Some(span.clone()),
        )));
    }
    args.push(&inner[start..]);
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shorthand_explicit_and_multi_refs() {
        let span = SourceSpan::new("notes/a.md", 0, 10);
        let r1 = parse_reference("@thm-ftc", &span).unwrap();
        assert_eq!(r1.targets, vec!["thm-ftc"]);
        assert_eq!(r1.format, RefFormat::Default);

        let r2 = parse_reference(r#"@ref(eq-ftc, format="number")"#, &span).unwrap();
        assert_eq!(r2.targets, vec!["eq-ftc"]);
        assert_eq!(r2.format, RefFormat::Number);

        let r3 = parse_reference(r#"@ref(thm-ftc, text="牛顿, 莱布尼茨")"#, &span).unwrap();
        assert_eq!(r3.text.as_deref(), Some("牛顿, 莱布尼茨"));

        let r4 = parse_reference("@refs(thm-ftc, def-continuity)", &span).unwrap();
        assert_eq!(r4.targets, vec!["thm-ftc", "def-continuity"]);
        assert!(r4.multi);

        // Mutually exclusive format + text -> E0103.
        let err =
            parse_reference(r#"@ref(thm-ftc, format="number", text="x")"#, &span).unwrap_err();
        assert_eq!(err.code, "E0103");
    }
}
