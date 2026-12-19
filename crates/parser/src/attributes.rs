use std::collections::BTreeMap;
use texel_core::tr;
use texel_core::*;

pub fn parse(source: &str, raw: &str, base: usize, kind: &str) -> (Vec<Attr>, Vec<Diagnostic>) {
    parse_with_custom(source, raw, base, kind, None)
}

pub fn parse_with_custom(
    source: &str,
    raw: &str,
    base: usize,
    kind: &str,
    custom_env: Option<&EnvironmentConfig>,
) -> (Vec<Attr>, Vec<Diagnostic>) {
    let mut attrs = Vec::new();
    let mut diagnostics = Vec::new();
    let mut seen = BTreeMap::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    let err = |code, message: &str, start, end| {
        Diagnostic::error(
            code,
            message,
            Some(SourceSpan::new(source, base + start, base + end)),
        )
    };
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i == bytes.len() {
        if let Some(env_cfg) = custom_env {
            for (req_key, req_cfg) in &env_cfg.attributes {
                if req_cfg.required {
                    diagnostics.push(err(
                        "E0103",
                        &tr!(
                            format,
                            "自定义环境 {kind} 缺少必填属性：{req_key}",
                            "Missing required attribute {req_key} on custom environment {kind}",
                            "カスタム環境 {kind} に必須属性 {req_key} がありません"
                        ),
                        0,
                        bytes.len(),
                    ));
                }
            }
        }
        return (attrs, diagnostics);
    }
    if bytes[i] != b'{' {
        return (
            attrs,
            vec![err(
                "E0103",
                tr!(
                    "属性必须放在花括号内",
                    "Enclose attributes in braces",
                    "属性を波括弧で囲んでください"
                ),
                i,
                bytes.len(),
            )],
        );
    }
    i += 1;
    loop {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            diagnostics.push(err(
                "E0101",
                tr!(
                    "属性块未闭合",
                    "Unclosed attribute block",
                    "属性ブロックが閉じていません"
                ),
                0,
                bytes.len(),
            ));
            break;
        }
        if bytes[i] == b'}' {
            i += 1;
            if raw[i..].trim().is_empty() {
                if attrs.is_empty() {
                    diagnostics.push(err(
                        "E0103",
                        tr!("空属性块", "Empty attribute block", "属性ブロックが空です"),
                        0,
                        i,
                    ));
                }
            } else {
                diagnostics.push(err(
                    "E0103",
                    tr!(
                        "属性块后不能有其他文本",
                        "Unexpected text after the attribute block",
                        "属性ブロックの後に余分なテキストがあります"
                    ),
                    i,
                    bytes.len(),
                ));
            }
            break;
        }
        let start = i;
        let short_id = bytes[i] == b'#';
        let key;
        if short_id {
            key = "id".to_owned();
            i += 1;
        } else {
            let first = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-' || bytes[i] == b'_')
            {
                i += 1;
            }
            if first == i || bytes.get(i) != Some(&b'=') {
                diagnostics.push(err(
                    "E0103",
                    tr!(
                        "无效属性名称或缺少等号",
                        "Invalid attribute name or missing equals sign",
                        "属性名が無効か、等号がありません"
                    ),
                    start,
                    bytes.len(),
                ));
                break;
            }
            key = raw[first..i].to_owned();
            i += 1;
        }
        let first = i;
        let value = if !short_id && bytes.get(i) == Some(&b'"') {
            i += 1;
            let mut escaped = false;
            let mut closed = false;
            while i < bytes.len() {
                let byte = bytes[i];
                i += 1;
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    closed = true;
                    break;
                }
            }
            if !closed {
                diagnostics.push(err(
                    "E0101",
                    tr!(
                        "属性字符串未闭合",
                        "Unclosed attribute string",
                        "属性の文字列が閉じていません"
                    ),
                    first,
                    i,
                ));
                break;
            }
            match serde_json::from_str::<String>(&raw[first..i]) {
                Ok(value) => AttrValue::String(value),
                Err(_) => {
                    diagnostics.push(err(
                        "E0103",
                        tr!(
                            "属性字符串必须使用合法 JSON 转义",
                            "Use valid JSON escapes in attribute strings",
                            "属性の文字列には有効な JSON エスケープを使用してください"
                        ),
                        first,
                        i,
                    ));
                    break;
                }
            }
        } else {
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'}' {
                i += 1;
            }
            let token = &raw[first..i];
            if short_id {
                AttrValue::String(token.into())
            } else if token == "true" {
                AttrValue::Bool(true)
            } else if token == "false" {
                AttrValue::Bool(false)
            } else if let Ok(n) = token.parse::<i64>() {
                AttrValue::Int(n)
            } else if token
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic)
                && token
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                AttrValue::String(token.into())
            } else {
                diagnostics.push(err(
                    "E0103",
                    tr!(
                        "无效裸属性值",
                        "Invalid unquoted attribute value",
                        "引用符のない属性値が無効です"
                    ),
                    first,
                    i,
                ));
                break;
            }
        };
        let span = SourceSpan::new(source, base + start, base + i);
        if let Some(previous) = seen.insert(key.clone(), span.clone()) {
            let mut d = err(
                "E0102",
                tr!("重复属性", "Duplicate attribute", "属性が重複しています"),
                start,
                i,
            );
            d.related.push(previous);
            diagnostics.push(d);
        }
        let rel_keys = [
            "depends-on",
            "related-to",
            "derives-from",
            "generalizes",
            "specializes",
            "illustrates",
            "contradicts",
        ];
        let custom_attr_cfg = custom_env.and_then(|c| c.attributes.get(&key));
        let known = match kind {
            "equation" => ["id", "title", "numbered"].contains(&key.as_str()),
            "heading" => key == "id",
            "bibliography" => false,
            "embed" => {
                [
                    "id", "type", "src", "poster", "title", "width", "align", "caption", "numbered",
                ]
                .contains(&key.as_str())
                    || rel_keys.contains(&key.as_str())
            }
            "callout" => {
                ["id", "type", "title", "fold"].contains(&key.as_str())
                    || rel_keys.contains(&key.as_str())
            }
            "tabs" => {
                ["id", "sync", "default"].contains(&key.as_str())
                    || rel_keys.contains(&key.as_str())
            }
            "tab" => ["title", "key"].contains(&key.as_str()),
            "table" => {
                ["id", "caption", "numbered", "style"].contains(&key.as_str())
                    || rel_keys.contains(&key.as_str())
            }
            "figure" => {
                ["id", "width", "align", "caption", "numbered", "area"].contains(&key.as_str())
                    || rel_keys.contains(&key.as_str())
            }
            "figure-group" => {
                [
                    "id", "columns", "layout", "areas", "gap", "caption", "numbered",
                ]
                .contains(&key.as_str())
                    || rel_keys.contains(&key.as_str())
            }
            _ => {
                ["id", "title", "numbered", "fold"].contains(&key.as_str())
                    || rel_keys.contains(&key.as_str())
                    || (kind == "proof" && key == "of")
                    || custom_attr_cfg.is_some()
            }
        };
        if !known {
            diagnostics.push(err(
                "E0103",
                tr!(
                    "未知属性或该环境不允许此属性",
                    "Unknown attribute or attribute disallowed in this environment",
                    "未知の属性か、この環境では使えない属性です"
                ),
                start,
                i,
            ));
        }
        let valid_type = if let Some(cfg) = custom_attr_cfg {
            match cfg.attr_type {
                CustomAttrType::String => matches!(value, AttrValue::String(_)),
                CustomAttrType::Bool => matches!(value, AttrValue::Bool(_)),
                CustomAttrType::Int => matches!(value, AttrValue::Int(_)),
            }
        } else if key == "numbered" {
            matches!(value, AttrValue::Bool(_))
        } else if key == "columns" || key == "layout" || (kind == "tabs" && key == "default") {
            matches!(value, AttrValue::Int(_) | AttrValue::String(_))
        } else {
            matches!(value, AttrValue::String(_))
        };
        if !valid_type {
            diagnostics.push(err(
                "E0103",
                tr!(
                    "属性类型错误",
                    "Wrong attribute type",
                    "属性の型が正しくありません"
                ),
                start,
                i,
            ));
        }
        if key == "id" && !matches!(&value,AttrValue::String(id) if valid_id(id)) {
            diagnostics.push(err(
                "E0206",
                tr!(
                    "ID 必须小写且不能使用 auto- 前缀",
                    "IDs must be lowercase and cannot start with auto-",
                    "ID は小文字で指定し、先頭に auto- を付けないでください"
                ),
                start,
                i,
            ));
        }
        if [
            "depends-on",
            "related-to",
            "derives-from",
            "generalizes",
            "specializes",
            "illustrates",
            "contradicts",
            "of",
        ]
        .contains(&key.as_str())
            && let AttrValue::String(ids) = &value
            && (ids
                .split(',')
                .any(|id| !texel_core::valid_target(id.trim()))
                || (key == "of" && ids.contains(',')))
        {
            diagnostics.push(err(
                "E0206",
                tr!(
                    "关系属性包含无效 ID",
                    "Invalid ID in relationship attribute",
                    "関係属性に無効な ID があります"
                ),
                start,
                i,
            ));
        }
        attrs.push(Attr { key, value, span });
        if i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'}' {
            diagnostics.push(err(
                "E0103",
                tr!(
                    "属性之间必须有空白",
                    "Separate attributes with whitespace",
                    "属性の間に空白を入れてください"
                ),
                i,
                bytes.len(),
            ));
            break;
        }
    }
    if let Some(env_cfg) = custom_env {
        for (req_key, req_cfg) in &env_cfg.attributes {
            if req_cfg.required && !seen.contains_key(req_key) {
                diagnostics.push(err(
                    "E0103",
                    &tr!(
                        format,
                        "自定义环境 {kind} 缺少必填属性：{req_key}",
                        "Missing required attribute {req_key} on custom environment {kind}",
                        "カスタム環境 {kind} に必須属性 {req_key} がありません"
                    ),
                    0,
                    bytes.len(),
                ));
            }
        }
    }
    (attrs, diagnostics)
}
