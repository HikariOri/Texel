use std::collections::BTreeMap;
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
                        &format!("自定义环境 {kind} 缺少必填属性：{req_key}"),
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
            vec![err("E0103", "属性必须放在花括号内", i, bytes.len())],
        );
    }
    i += 1;
    loop {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            diagnostics.push(err("E0101", "属性块未闭合", 0, bytes.len()));
            break;
        }
        if bytes[i] == b'}' {
            i += 1;
            if raw[i..].trim().is_empty() {
                if attrs.is_empty() {
                    diagnostics.push(err("E0103", "空属性块", 0, i));
                }
            } else {
                diagnostics.push(err("E0103", "属性块后不能有其他文本", i, bytes.len()));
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
                diagnostics.push(err("E0103", "无效属性名称或缺少等号", start, bytes.len()));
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
                diagnostics.push(err("E0101", "属性字符串未闭合", first, i));
                break;
            }
            match serde_json::from_str::<String>(&raw[first..i]) {
                Ok(value) => AttrValue::String(value),
                Err(_) => {
                    diagnostics.push(err("E0103", "属性字符串必须使用合法 JSON 转义", first, i));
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
                diagnostics.push(err("E0103", "无效裸属性值", first, i));
                break;
            }
        };
        let span = SourceSpan::new(source, base + start, base + i);
        if let Some(previous) = seen.insert(key.clone(), span.clone()) {
            let mut d = err("E0102", "重复属性", start, i);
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
            "table" => {
                ["id", "caption", "numbered"].contains(&key.as_str())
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
                ["id", "title", "numbered"].contains(&key.as_str())
                    || rel_keys.contains(&key.as_str())
                    || (kind == "proof" && key == "of")
                    || custom_attr_cfg.is_some()
            }
        };
        if !known {
            diagnostics.push(err("E0103", "未知属性或该环境不允许此属性", start, i));
        }
        let valid_type = if let Some(cfg) = custom_attr_cfg {
            match cfg.attr_type {
                CustomAttrType::String => matches!(value, AttrValue::String(_)),
                CustomAttrType::Bool => matches!(value, AttrValue::Bool(_)),
                CustomAttrType::Int => matches!(value, AttrValue::Int(_)),
            }
        } else if key == "numbered" {
            matches!(value, AttrValue::Bool(_))
        } else if key == "columns" || key == "layout" {
            matches!(value, AttrValue::Int(_) | AttrValue::String(_))
        } else {
            matches!(value, AttrValue::String(_))
        };
        if !valid_type {
            diagnostics.push(err("E0103", "属性类型错误", start, i));
        }
        if key == "id" && !matches!(&value,AttrValue::String(id) if valid_id(id)) {
            diagnostics.push(err("E0206", "ID 必须小写且不能使用 auto- 前缀", start, i));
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
            diagnostics.push(err("E0206", "关系属性包含无效 ID", start, i));
        }
        attrs.push(Attr { key, value, span });
        if i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'}' {
            diagnostics.push(err("E0103", "属性之间必须有空白", i, bytes.len()));
            break;
        }
    }
    if let Some(env_cfg) = custom_env {
        for (req_key, req_cfg) in &env_cfg.attributes {
            if req_cfg.required && !seen.contains_key(req_key) {
                diagnostics.push(err(
                    "E0103",
                    &format!("自定义环境 {kind} 缺少必填属性：{req_key}"),
                    0,
                    bytes.len(),
                ));
            }
        }
    }
    (attrs, diagnostics)
}
