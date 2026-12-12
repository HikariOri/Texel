//! Source-relative image asset loading, SHA-256 content hashing, and structured SVG sanitization.

use crate::fs_safe::{is_symlink_or_reparse, resolve_no_symlink, sha256_hex};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, Writer};
use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::Path;
use texel_core::{Artifact, DiagResult, Diagnostic, SourceSpan, validate_rel_posix_path};

const ALLOWED_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "svg", "gif"];

const FORBIDDEN_SVG_TAGS: &[&str] = &[
    "script",
    "foreignobject",
    "iframe",
    "object",
    "embed",
    "applet",
    "audio",
    "video",
    "meta",
    "link",
    "base",
    "form",
    "input",
    "button",
    "textarea",
    "select",
    "animate",
    "set",
    "animatetransform",
    "animatemotion",
];

#[derive(Default)]
pub struct AssetStore {
    pub(super) files: BTreeMap<String, Vec<u8>>,
}

impl AssetStore {
    pub fn load_image(
        &mut self,
        project_root: &Path,
        canon_root: &Path,
        source_rel: &str,
        raw_dest: &str,
        span: &SourceSpan,
    ) -> DiagResult<String> {
        if let Some(id) = raw_dest.strip_prefix("texel-asset:") {
            if self.files.contains_key(id) {
                return Ok(id.to_owned());
            }
            return Err(Box::new(Diagnostic::error(
                "E0702",
                format!("找不到内置附件资源：{raw_dest}"),
                Some(span.clone()),
            )));
        }
        let rel_posix = resolve_source_relative_posix(source_rel, raw_dest).map_err(|msg| {
            Box::new(Diagnostic::error(
                "E0702",
                format!("图片路径非法（{raw_dest}）：{msg}"),
                Some(span.clone()),
            ))
        })?;
        let ext = rel_posix
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();
        if !ALLOWED_EXTS.contains(&ext.as_str()) {
            return Err(Box::new(Diagnostic::error(
                "E0702",
                format!("不支持的图片格式：{raw_dest}（仅允许 png/jpg/jpeg/webp/svg/gif）"),
                Some(span.clone()),
            )));
        }
        let path = resolve_no_symlink(project_root, &rel_posix).map_err(|d| {
            Box::new(Diagnostic::error(
                "E0702",
                format!("图片路径拒绝访问（{raw_dest}）：{}", d.message),
                Some(span.clone()),
            ))
        })?;
        let meta = fs::symlink_metadata(&path).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0702",
                format!("找不到图片文件：{raw_dest}"),
                Some(span.clone()),
            ))
        })?;
        if is_symlink_or_reparse(&meta) || !meta.is_file() {
            return Err(Box::new(Diagnostic::error(
                "E0702",
                format!("图片目标不是普通文件或包含符号链接：{raw_dest}"),
                Some(span.clone()),
            )));
        }
        let canon = fs::canonicalize(&path).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0702",
                format!("无法规范化图片路径：{raw_dest}"),
                Some(span.clone()),
            ))
        })?;
        if !canon.starts_with(canon_root) {
            return Err(Box::new(Diagnostic::error(
                "E0702",
                format!("图片路径越出项目根：{raw_dest}"),
                Some(span.clone()),
            )));
        }
        let raw_bytes = fs::read(&path).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0702",
                format!("读取图片文件失败：{raw_dest}"),
                Some(span.clone()),
            ))
        })?;
        let final_bytes = if ext == "svg" {
            let text = String::from_utf8(raw_bytes).map_err(|_| {
                Box::new(Diagnostic::error(
                    "E0702",
                    format!("SVG 文件不是合法 UTF-8：{raw_dest}"),
                    Some(span.clone()),
                ))
            })?;
            sanitize_svg(&text, span)?.into_bytes()
        } else {
            raw_bytes
        };
        let asset_id = format!("{}.{ext}", sha256_hex(&final_bytes));
        self.files.entry(asset_id.clone()).or_insert(final_bytes);
        Ok(asset_id)
    }

    pub fn store_bytes(&mut self, ext: &str, bytes: Vec<u8>) -> String {
        let asset_id = format!("{}.{ext}", sha256_hex(&bytes));
        self.files.entry(asset_id.clone()).or_insert(bytes);
        asset_id
    }

    pub fn into_artifacts(self) -> Vec<Artifact> {
        self.files
            .into_iter()
            .map(|(id, bytes)| Artifact {
                path: format!("assets/{id}"),
                bytes,
            })
            .collect()
    }
}

pub fn resolve_source_relative_posix(
    source_posix: &str,
    rel_target: &str,
) -> Result<String, &'static str> {
    if rel_target.is_empty() {
        return Err("图片路径不能为空");
    }
    if rel_target.starts_with('/')
        || rel_target.contains('\\')
        || rel_target.contains(':')
        || rel_target.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return Err("图片必须使用项目根内相对 POSIX 路径");
    }
    let mut parts: Vec<&str> = source_posix.split('/').collect();
    parts.pop(); // remove source filename
    for seg in rel_target.split('/') {
        match seg {
            "" => return Err("路径包含空段"),
            "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err("相对路径越出项目根目录");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    validate_rel_posix_path(&joined)?;
    Ok(joined)
}

pub fn sanitize_svg(input: &str, span: &SourceSpan) -> DiagResult<String> {
    let mut reader = Reader::from_str(input);
    reader.config_mut().trim_text(false);
    let mut writer = Writer::new(Cursor::new(Vec::new()));
    let mut skip_depth: usize = 0;

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::DocType(_)) => {
                return Err(Box::new(Diagnostic::error(
                    "E0702",
                    "SVG 不允许包含 DOCTYPE/ENTITY 声明",
                    Some(span.clone()),
                )));
            }
            Ok(Event::Start(e)) => {
                let tag = local_name_lower(e.name().as_ref());
                if skip_depth > 0 || FORBIDDEN_SVG_TAGS.contains(&tag.as_str()) {
                    skip_depth += 1;
                    continue;
                }
                let clean = filter_svg_attrs(&e, span)?;
                writer.write_event(Event::Start(clean)).map_err(|_| {
                    Box::new(Diagnostic::error(
                        "E0702",
                        "SVG 净化输出失败",
                        Some(span.clone()),
                    ))
                })?;
            }
            Ok(Event::Empty(e)) => {
                let tag = local_name_lower(e.name().as_ref());
                if skip_depth > 0 || FORBIDDEN_SVG_TAGS.contains(&tag.as_str()) {
                    continue;
                }
                let clean = filter_svg_attrs(&e, span)?;
                writer.write_event(Event::Empty(clean)).map_err(|_| {
                    Box::new(Diagnostic::error(
                        "E0702",
                        "SVG 净化输出失败",
                        Some(span.clone()),
                    ))
                })?;
            }
            Ok(Event::End(e)) => {
                if skip_depth > 0 {
                    skip_depth -= 1;
                    continue;
                }
                writer.write_event(Event::End(e)).map_err(|_| {
                    Box::new(Diagnostic::error(
                        "E0702",
                        "SVG 净化输出失败",
                        Some(span.clone()),
                    ))
                })?;
            }
            Ok(Event::Text(t)) => {
                if skip_depth == 0 {
                    writer.write_event(Event::Text(t)).map_err(|_| {
                        Box::new(Diagnostic::error(
                            "E0702",
                            "SVG 净化输出失败",
                            Some(span.clone()),
                        ))
                    })?;
                }
            }
            Ok(Event::CData(_)) | Ok(Event::Comment(_)) | Ok(Event::PI(_)) | Ok(Event::Decl(_)) => {
            }
            Ok(Event::GeneralRef(_)) => {
                return Err(Box::new(Diagnostic::error(
                    "E0702",
                    "SVG 包含不允许的实体引用",
                    Some(span.clone()),
                )));
            }
            Err(_) => {
                return Err(Box::new(Diagnostic::error(
                    "E0702",
                    "SVG XML 格式非法",
                    Some(span.clone()),
                )));
            }
        }
    }

    let bytes = writer.into_inner().into_inner();
    String::from_utf8(bytes).map_err(|_| {
        Box::new(Diagnostic::error(
            "E0702",
            "SVG 净化后非合法 UTF-8",
            Some(span.clone()),
        ))
    })
}

fn local_name_lower(raw: &str) -> String {
    let local = raw.rsplit_once(':').map_or(raw, |(_, l)| l);
    local.to_ascii_lowercase()
}

fn filter_svg_attrs<'a>(e: &BytesStart<'a>, span: &SourceSpan) -> DiagResult<BytesStart<'static>> {
    let tag_name = e.name().as_ref().to_owned();
    let mut clean = BytesStart::new(tag_name);
    for attr_res in e.attributes() {
        let attr = attr_res.map_err(|_| {
            Box::new(Diagnostic::error(
                "E0702",
                "SVG 属性格式非法",
                Some(span.clone()),
            ))
        })?;
        let key_str: &str = attr.key.as_ref();
        let local = local_name_lower(key_str);
        if local.starts_with("on") {
            continue;
        }
        let val_cow = attr
            .normalized_value(quick_xml::XmlVersion::default())
            .map_err(|_| {
                Box::new(Diagnostic::error(
                    "E0702",
                    "SVG 属性转义非法",
                    Some(span.clone()),
                ))
            })?;
        let val_lower = val_cow
            .chars()
            .filter(|c| !c.is_ascii_control() && !c.is_ascii_whitespace())
            .collect::<String>()
            .to_ascii_lowercase();
        if matches!(local.as_str(), "href" | "src" | "action" | "formaction") {
            if !val_lower.starts_with('#') {
                continue;
            }
        } else if (local == "style"
            && (val_lower.contains("javascript:")
                || val_lower.contains("expression(")
                || val_lower.contains("url(")
                || val_lower.contains("@import")))
            || val_lower.contains("javascript:")
            || val_lower.contains("vbscript:")
        {
            continue;
        }
        clean.push_attribute((key_str, val_cow.as_ref()));
    }
    Ok(clean)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_sanitizer_removes_scripts_events_and_external_hrefs() {
        let span = SourceSpan::new("notes/a.md", 0, 10);
        let evil = r##"<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"><script>alert(2)</script><foreignObject><div>x</div></foreignObject><a href="javascript:alert(3)"><rect width="10" height="10"/></a><use href="#ok"/><use href="https://evil.example/a.svg#x"/></svg>"##;
        let clean = sanitize_svg(evil, &span).unwrap();
        assert!(!clean.contains("script"));
        assert!(!clean.contains("onload"));
        assert!(!clean.contains("foreignObject"));
        assert!(!clean.contains("javascript:"));
        assert!(!clean.contains("evil.example"));
        assert!(clean.contains("href=\"#ok\""));
        assert!(clean.contains("<rect"));

        let doctype = "<!DOCTYPE svg [<!ENTITY x \"a\">]><svg/>";
        assert_eq!(sanitize_svg(doctype, &span).unwrap_err().code, "E0702");
    }
}
