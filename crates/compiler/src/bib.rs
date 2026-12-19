//! BibTeX loading, duplicate key validation (E0402), and Hayagriva/CSL formatting (T11).

use crate::fs_safe::{read_safe_utf8, sha256_hex};
use hayagriva::archive::{self, ArchivedStyle};
use hayagriva::citationberg::taxonomy::Locator;
use hayagriva::citationberg::{
    FontStyle, FontVariant, FontWeight, IndependentStyle, LocaleCode, Style, VerticalAlign,
};
use hayagriva::io::from_biblatex_str;
use hayagriva::{
    BibliographyDriver, BibliographyRequest, BufWriteFormat, CitationItem, CitationRequest,
    ElemChild, ElemChildren, Formatted, Library, LocatorPayload, SpecificLocator,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use texel_core::ir_v3::{BibliographyEntryV3, CitationLocatorV3, StyledSpanV3};
use texel_core::tr;
use texel_core::*;
use texel_parser::citations::{ParsedCitationItem, ParsedLocatorKind, parse_citation};

pub struct BibResolution {
    pub citations: Vec<ResolvedCitation>,
    pub bibliographies: Vec<BibliographyOutput>,
    pub uses_bundled_csl: bool,
    pub diagnostics: Vec<Diagnostic>,
}

struct RawCiteOccurrence {
    scope_key: String,
    occurrence: String,
    section: String,
    items: Vec<ParsedCitationItem>,
    span: SourceSpan,
}

pub fn resolve_bibliography(
    book: &BookIr,
    config: &Config,
    project_root: &Path,
    canon_root: &Path,
) -> BibResolution {
    let mut diagnostics = Vec::new();

    // Step 1: discover explicit `::: bibliography` blocks and enforce max 1 per scope.
    let mut explicit_bibs: BTreeMap<String, String> = BTreeMap::new(); // scope_key -> section_id
    let mut section_pages = BTreeMap::new();
    let mut occurrences: Vec<RawCiteOccurrence> = Vec::new();
    let mut chapter_ids_by_scope: BTreeMap<String, Option<String>> = BTreeMap::new();

    for part in &book.parts {
        for chapter in &part.chapters {
            for section in &chapter.sections {
                section_pages.insert(
                    &section.id,
                    config.section_page_path(&part.id, &chapter.id, &section.id),
                );
                let scope_key = match config.bibliography.scope {
                    BibliographyScope::Book => "book".to_owned(),
                    BibliographyScope::Chapter => chapter.id.clone(),
                };
                chapter_ids_by_scope
                    .entry(scope_key.clone())
                    .or_insert_with(|| {
                        if config.bibliography.scope == BibliographyScope::Chapter {
                            Some(chapter.id.clone())
                        } else {
                            None
                        }
                    });
                let mut cite_ordinal = 0usize;
                collect_section_cites(
                    &scope_key,
                    &section.id,
                    &section.blocks,
                    &mut explicit_bibs,
                    &mut cite_ordinal,
                    &mut occurrences,
                    &mut diagnostics,
                );
            }
        }
    }

    if occurrences.is_empty() && config.bibliography.sources.is_empty() && explicit_bibs.is_empty()
    {
        return BibResolution {
            citations: Vec::new(),
            bibliographies: Vec::new(),
            uses_bundled_csl: false,
            diagnostics,
        };
    }

    // Step 2: load BibTeX files in config order and detect case-sensitive duplicate keys (E0402).
    let library = match load_bib_library(project_root, canon_root, &config.bibliography.sources) {
        Ok(lib) => lib,
        Err(mut errs) => {
            diagnostics.append(&mut errs);
            return BibResolution {
                citations: Vec::new(),
                bibliographies: Vec::new(),
                uses_bundled_csl: false,
                diagnostics,
            };
        }
    };

    if occurrences.is_empty() {
        return BibResolution {
            citations: Vec::new(),
            bibliographies: Vec::new(),
            uses_bundled_csl: false,
            diagnostics,
        };
    }

    // Step 3: load CSL style (built-in or project-local .csl file).
    let (style, locales) = match load_csl_style(
        project_root,
        canon_root,
        config.bibliography.style.as_deref(),
    )
    .and_then(|style| decode_locales(archive::LOCALES).map(|locales| (style, locales)))
    {
        Ok(s) => s,
        Err(diag) => {
            diagnostics.push(*diag);
            return BibResolution {
                citations: Vec::new(),
                bibliographies: Vec::new(),
                uses_bundled_csl: false,
                diagnostics,
            };
        }
    };

    // Group citation occurrences by scope while preserving book traversal order.
    let mut scope_order: Vec<String> = Vec::new();
    let mut by_scope: BTreeMap<String, Vec<&RawCiteOccurrence>> = BTreeMap::new();
    for occ in &occurrences {
        if !by_scope.contains_key(&occ.scope_key) {
            scope_order.push(occ.scope_key.clone());
        }
        by_scope.entry(occ.scope_key.clone()).or_default().push(occ);
    }

    let mut resolved_citations: Vec<ResolvedCitation> = Vec::new();
    let mut bibliographies: Vec<BibliographyOutput> = Vec::new();

    for scope_key in scope_order {
        let scope_occs = &by_scope[&scope_key];
        let inline_section = explicit_bibs.get(&scope_key).cloned();
        let chapter_id = chapter_ids_by_scope.get(&scope_key).cloned().flatten();
        let target_href = if let Some(sec_id) = &inline_section {
            section_pages[sec_id].clone()
        } else if config.bibliography.scope == BibliographyScope::Chapter {
            format!("chapters/{scope_key}-references.html")
        } else {
            "references.html".to_owned()
        };

        let mut driver = BibliographyDriver::new();
        let mut valid_occs: Vec<(&RawCiteOccurrence, Vec<ResolvedCitationItem>)> = Vec::new();
        let mut missing_in_scope = false;

        for occ in scope_occs {
            let mut hay_items = Vec::with_capacity(occ.items.len());
            let mut res_items = Vec::with_capacity(occ.items.len());
            let mut occ_ok = true;
            for item in &occ.items {
                let Some(entry) = library.get(&item.key) else {
                    diagnostics.push(Diagnostic::error(
                        "E0401",
                        tr!(
                            format,
                            "找不到参考文献条目：{}",
                            "Bibliography entry not found ({})",
                            "参考文献の項目が見つかりません（{}）",
                            item.key
                        ),
                        Some(occ.span.clone()),
                    ));
                    occ_ok = false;
                    missing_in_scope = true;
                    continue;
                };
                let locator = item.locator.as_ref().map(|(kind, payload)| {
                    let loc = match kind {
                        ParsedLocatorKind::Page => Locator::Page,
                        ParsedLocatorKind::Chapter => Locator::Chapter,
                    };
                    SpecificLocator(loc, LocatorPayload::Str(payload.as_str()))
                });
                hay_items.push(CitationItem::with_locator(entry, locator));
                let anchor = bib_anchor(&item.key);
                res_items.push(ResolvedCitationItem {
                    key: item.key.clone(),
                    anchor: anchor.clone(),
                    href: format!("{target_href}#{anchor}"),
                });
            }
            if occ_ok {
                driver.citation(CitationRequest::from_items(hay_items, &style, &locales));
                valid_occs.push((occ, res_items));
            }
        }

        if missing_in_scope || valid_occs.is_empty() {
            continue;
        }

        let rendered = driver.finish(BibliographyRequest {
            style: &style,
            locale: None,
            locale_files: &locales,
        });

        for ((occ, items), formatted) in valid_occs.into_iter().zip(rendered.citations) {
            let mut text = String::new();
            let _ = formatted
                .citation
                .write_buf(&mut text, BufWriteFormat::Plain);
            resolved_citations.push(ResolvedCitation {
                occurrence: occ.occurrence.clone(),
                section: occ.section.clone(),
                text,
                items,
                span: occ.span.clone(),
            });
        }

        let mut entries = Vec::new();
        if let Some(bib) = rendered.bibliography {
            for item in bib.items {
                let mut text = String::new();
                let _ = item.content.write_buf(&mut text, BufWriteFormat::Plain);
                let key = item.key.clone();
                let anchor = bib_anchor(&key);
                entries.push(BibliographyEntry { key, anchor, text });
            }
        }
        bibliographies.push(BibliographyOutput {
            scope_key,
            target_href,
            inline_section,
            chapter_id,
            entries,
        });
    }

    BibResolution {
        citations: resolved_citations,
        bibliographies,
        uses_bundled_csl: true,
        diagnostics,
    }
}

pub fn bib_anchor(key: &str) -> String {
    let hash = sha256_hex(key.as_bytes());
    format!("bib-{}", &hash[..12])
}

/// Resolved citation keys, bibliography anchors, and structured CSL spans.
pub(crate) struct CitationV3Data {
    pub locators: Vec<Option<CitationLocatorV3>>,
    pub keys: Vec<String>,
    pub anchors: Vec<String>,
    pub spans: Vec<StyledSpanV3>,
}

/// Structured v3 bibliography resolution result (zero HTML strings).
pub(crate) struct BibV3Resolution {
    /// Map from occurrence key -> resolved citation data.
    pub citations: BTreeMap<String, CitationV3Data>,
    /// Book-level bibliography entries (when scope == book).
    pub book_entries: Vec<BibliographyEntryV3>,
    /// Per-chapter bibliography entries (when scope == chapter).
    pub chapter_entries: BTreeMap<String, Vec<BibliographyEntryV3>>,
    /// Any BibTeX / CSL diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}

/// Resolve citations and bibliographies for a v2 work into structured `StyledSpanV3` payloads.
pub(crate) fn resolve_bibliography_v3(
    book: &BookIr,
    sources: &[String],
    style_opt: Option<&str>,
    locale_opt: Option<&str>,
    scope: BibliographyScope,
    project_root: &Path,
    canon_root: &Path,
) -> BibV3Resolution {
    let mut diagnostics = Vec::new();
    let mut explicit_bibs: BTreeMap<String, String> = BTreeMap::new();
    let mut occurrences: Vec<RawCiteOccurrence> = Vec::new();

    for part in &book.parts {
        for chapter in &part.chapters {
            for section in &chapter.sections {
                let scope_key = match scope {
                    BibliographyScope::Book => "book".to_owned(),
                    BibliographyScope::Chapter => chapter.id.clone(),
                };
                let mut cite_ordinal = 0usize;
                collect_section_cites(
                    &scope_key,
                    &section.id,
                    &section.blocks,
                    &mut explicit_bibs,
                    &mut cite_ordinal,
                    &mut occurrences,
                    &mut diagnostics,
                );
            }
        }
    }

    if occurrences.is_empty() && sources.is_empty() && explicit_bibs.is_empty() {
        return BibV3Resolution {
            citations: BTreeMap::new(),
            book_entries: Vec::new(),
            chapter_entries: BTreeMap::new(),
            diagnostics,
        };
    }

    let library = match load_bib_library(project_root, canon_root, sources) {
        Ok(lib) => lib,
        Err(mut errs) => {
            diagnostics.append(&mut errs);
            return BibV3Resolution {
                citations: BTreeMap::new(),
                book_entries: Vec::new(),
                chapter_entries: BTreeMap::new(),
                diagnostics,
            };
        }
    };

    if occurrences.is_empty() {
        return BibV3Resolution {
            citations: BTreeMap::new(),
            book_entries: Vec::new(),
            chapter_entries: BTreeMap::new(),
            diagnostics,
        };
    }

    let (style, locales) = match load_csl_style(project_root, canon_root, style_opt)
        .and_then(|style| decode_locales(archive::LOCALES).map(|locales| (style, locales)))
    {
        Ok(s) => s,
        Err(diag) => {
            diagnostics.push(*diag);
            return BibV3Resolution {
                citations: BTreeMap::new(),
                book_entries: Vec::new(),
                chapter_entries: BTreeMap::new(),
                diagnostics,
            };
        }
    };

    let mut scope_order: Vec<String> = Vec::new();
    let mut by_scope: BTreeMap<String, Vec<&RawCiteOccurrence>> = BTreeMap::new();
    for occ in &occurrences {
        if !by_scope.contains_key(&occ.scope_key) {
            scope_order.push(occ.scope_key.clone());
        }
        by_scope.entry(occ.scope_key.clone()).or_default().push(occ);
    }

    let mut citations = BTreeMap::new();
    let mut book_entries = Vec::new();
    let mut chapter_entries: BTreeMap<String, Vec<BibliographyEntryV3>> = BTreeMap::new();
    let locale_code = locale_opt.map(|l| LocaleCode(l.to_owned()));

    for scope_key in scope_order {
        let scope_occs = &by_scope[&scope_key];
        let mut driver = BibliographyDriver::new();
        let mut valid_occs: Vec<(&RawCiteOccurrence, Vec<String>, Vec<String>)> = Vec::new();
        let mut missing_in_scope = false;

        for occ in scope_occs {
            let mut hay_items = Vec::with_capacity(occ.items.len());
            let mut keys = Vec::with_capacity(occ.items.len());
            let mut anchors = Vec::with_capacity(occ.items.len());
            let mut occ_ok = true;
            for item in &occ.items {
                let Some(entry) = library.get(&item.key) else {
                    diagnostics.push(Diagnostic::error(
                        "E0401",
                        format!("Bibliography entry not found: {}", item.key),
                        Some(occ.span.clone()),
                    ));
                    occ_ok = false;
                    missing_in_scope = true;
                    continue;
                };
                let locator = item.locator.as_ref().map(|(kind, payload)| {
                    let loc = match kind {
                        ParsedLocatorKind::Page => Locator::Page,
                        ParsedLocatorKind::Chapter => Locator::Chapter,
                    };
                    SpecificLocator(loc, LocatorPayload::Str(payload.as_str()))
                });
                hay_items.push(CitationItem::with_locator(entry, locator));
                keys.push(item.key.clone());
                anchors.push(bib_anchor(&item.key));
            }
            if occ_ok {
                driver.citation(CitationRequest::from_items(hay_items, &style, &locales));
                valid_occs.push((occ, keys, anchors));
            }
        }

        if missing_in_scope || valid_occs.is_empty() {
            continue;
        }

        let rendered = driver.finish(BibliographyRequest {
            style: &style,
            locale: locale_code.clone(),
            locale_files: &locales,
        });

        for ((occ, keys, anchors), formatted) in valid_occs.into_iter().zip(rendered.citations) {
            let spans = elem_children_to_styled_spans(&formatted.citation);
            citations.insert(
                occ.occurrence.clone(),
                CitationV3Data {
                    locators: if occ.items.iter().any(|i| i.locator.is_some()) {
                        occ.items
                            .iter()
                            .map(|i| {
                                i.locator.as_ref().map(|(kind, value)| match kind {
                                    ParsedLocatorKind::Page => {
                                        CitationLocatorV3::Page(value.clone())
                                    }
                                    ParsedLocatorKind::Chapter => {
                                        CitationLocatorV3::Chapter(value.clone())
                                    }
                                })
                            })
                            .collect()
                    } else {
                        Vec::new()
                    },
                    keys,
                    anchors,
                    spans,
                },
            );
        }

        if let Some(bib) = rendered.bibliography {
            let mut entries = Vec::with_capacity(bib.items.len());
            for item in bib.items {
                let mut plain_text = String::new();
                let _ = item
                    .content
                    .write_buf(&mut plain_text, BufWriteFormat::Plain);
                let spans = elem_children_to_styled_spans(&item.content);
                let key = item.key.clone();
                let anchor = bib_anchor(&key);
                entries.push(BibliographyEntryV3 {
                    key,
                    anchor,
                    plain_text,
                    spans,
                });
            }
            if scope == BibliographyScope::Chapter {
                chapter_entries.insert(scope_key, entries);
            } else {
                book_entries = entries;
            }
        }
    }

    BibV3Resolution {
        citations,
        book_entries,
        chapter_entries,
        diagnostics,
    }
}

fn elem_children_to_styled_spans(children: &ElemChildren) -> Vec<StyledSpanV3> {
    let mut out = Vec::new();
    collect_elem_children(children, &mut out);
    out
}

fn collect_elem_children(children: &ElemChildren, out: &mut Vec<StyledSpanV3>) {
    for child in &children.0 {
        match child {
            ElemChild::Text(formatted) => push_formatted_span(formatted, None, out),
            ElemChild::Elem(elem) => collect_elem_children(&elem.children, out),
            ElemChild::Markup(m) if !m.is_empty() => out.push(StyledSpanV3 {
                text: m.clone(),
                ..StyledSpanV3::default()
            }),
            ElemChild::Link { text, url } => {
                let safe_href = is_safe_csl_url(url).then(|| url.clone());
                push_formatted_span(text, safe_href, out);
            }
            ElemChild::Markup(_) | ElemChild::Transparent { .. } => {}
        }
    }
}

fn push_formatted_span(formatted: &Formatted, href: Option<String>, out: &mut Vec<StyledSpanV3>) {
    if formatted.text.is_empty() {
        return;
    }
    let f = formatted.formatting;
    let span = StyledSpanV3 {
        text: formatted.text.clone(),
        italic: matches!(f.font_style, FontStyle::Italic),
        bold: matches!(f.font_weight, FontWeight::Bold),
        small_caps: matches!(f.font_variant, FontVariant::SmallCaps),
        superscript: matches!(f.vertical_align, VerticalAlign::Sup),
        subscript: matches!(f.vertical_align, VerticalAlign::Sub),
        href,
    };
    if let Some(last) = out.last_mut()
        && last.italic == span.italic
        && last.bold == span.bold
        && last.small_caps == span.small_caps
        && last.superscript == span.superscript
        && last.subscript == span.subscript
        && last.href == span.href
    {
        last.text.push_str(&span.text);
    } else {
        out.push(span);
    }
}

fn is_safe_csl_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:")
}

fn load_bib_library(
    project_root: &Path,
    canon_root: &Path,
    sources: &[String],
) -> Result<Library, Vec<Diagnostic>> {
    let mut combined = String::new();
    let mut seen_keys: BTreeSet<String> = BTreeSet::new();
    let mut diags = Vec::new();

    for src in sources {
        let text = match read_safe_utf8(project_root, canon_root, src) {
            Ok(s) => s,
            Err(d) => {
                diags.push(*d);
                continue;
            }
        };
        for key in scan_bibtex_keys(&text) {
            if !seen_keys.insert(key.clone()) {
                diags.push(Diagnostic::error(
                    "E0402",
                    tr!(
                        format,
                        "BibTeX 文献 key 重复：{key}",
                        "Duplicate BibTeX key {key}",
                        "BibTeX キー {key} が重複しています"
                    ),
                    Some(SourceSpan::new(src, 0, 0)),
                ));
            }
        }
        combined.push_str(&text);
        combined.push('\n');
    }

    if !diags.is_empty() {
        return Err(diags);
    }
    if combined.trim().is_empty() {
        return Ok(Library::new());
    }
    from_biblatex_str(&combined).map_err(|errs| {
        vec![Diagnostic::error(
            "E0002",
            tr!(
                format,
                "BibTeX 解析失败（{} 处语法错误）",
                "Cannot parse BibTeX (syntax error at {})",
                "BibTeX を解析できません（{} で構文エラー）",
                errs.len()
            ),
            sources.first().map(|s| SourceSpan::new(s, 0, 0)),
        )]
    })
}

fn scan_bibtex_keys(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'@' {
            i += 1;
            let kind_start = i;
            while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            let kind = text[kind_start..i].to_ascii_lowercase();
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if !kind.is_empty()
                && !matches!(kind.as_str(), "comment" | "preamble" | "string")
                && matches!(bytes.get(i), Some(b'{' | b'('))
            {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                let key_start = i;
                while i < bytes.len() && !matches!(bytes[i], b',' | b'}' | b')' | b'\r' | b'\n') {
                    i += 1;
                }
                let key = text[key_start..i].trim();
                if !key.is_empty() {
                    keys.push(key.to_owned());
                }
            }
        } else {
            i += 1;
        }
    }
    keys
}

fn decode_locales(data: &[&[u8]]) -> DiagResult<Vec<hayagriva::citationberg::Locale>> {
    data.iter()
        .map(|bytes| {
            ciborium::from_reader(*bytes).map_err(|_| {
                Box::new(Diagnostic::error(
                    "E0002",
                    tr!(
                        "无法读取内置 CSL 语言数据，请检查 Texel 安装",
                        "Cannot read bundled CSL locales. Check your Texel installation.",
                        "内蔵 CSL ロケールを読み込めません。Texel のインストールを確認してください"
                    ),
                    None,
                ))
            })
        })
        .collect()
}

#[test]
fn truncated_locale_rejects_the_entire_set() {
    let first = archive::LOCALES[0];
    assert!(decode_locales(&[first, &first[..first.len() / 2]]).is_err());
}

#[test]
fn all_bundled_locales_decode_cleanly() {
    let locales = decode_locales(archive::LOCALES).expect("all bundled locales should decode");
    assert_eq!(locales.len(), archive::LOCALES.len());
}

#[test]
fn bundled_styles_decode_as_independent_without_locales() {
    let cases = [
        (None, "china-national-standard-gb-t-7714-2015-numeric"),
        (
            Some("gb-t-7714-2015-numeric"),
            "china-national-standard-gb-t-7714-2015-numeric",
        ),
        (Some("apa"), "apa"),
        (Some("ieee"), "ieee"),
    ];
    for (configured, expected_id_suffix) in cases {
        let archived = bundled_csl_style(configured).expect("bundled style should resolve");
        match archived.get() {
            Style::Independent(ind) => {
                assert!(
                    ind.info.id.ends_with(expected_id_suffix),
                    "unexpected CSL id {} for {:?}",
                    ind.info.id,
                    configured
                );
            }
            Style::Dependent(_) => panic!("bundled style {:?} must be independent", configured),
        }
    }
    assert!(bundled_csl_style(Some("custom.csl")).is_none());
}

fn bundled_csl_style(configured: Option<&str>) -> Option<ArchivedStyle> {
    match configured {
        None | Some("gb-t-7714-2015-numeric") => Some(ArchivedStyle::Gb77142015Numeric),
        Some("apa") => Some(ArchivedStyle::AmericanPsychologicalAssociation),
        Some("ieee") => Some(ArchivedStyle::InstituteOfElectricalAndElectronicsEngineers),
        Some(_) => None,
    }
}

fn load_csl_style(
    project_root: &Path,
    canon_root: &Path,
    configured: Option<&str>,
) -> DiagResult<IndependentStyle> {
    let style = if let Some(archived) = bundled_csl_style(configured) {
        archived.get()
    } else {
        let rel_path = configured.unwrap_or_default();
        let xml = read_safe_utf8(project_root, canon_root, rel_path)?;
        Style::from_xml(&xml).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0002",
                tr!(
                    format,
                    "CSL 样式文件解析失败：{rel_path}",
                    "Cannot parse CSL style file {rel_path}",
                    "CSL スタイルファイル {rel_path} を解析できません"
                ),
                Some(SourceSpan::new(rel_path, 0, 0)),
            ))
        })?
    };
    match style {
        Style::Independent(ind) => Ok(ind),
        Style::Dependent(_) => Err(Box::new(Diagnostic::error(
            "E0002",
            tr!(
                "暂不支持依赖型（dependent）CSL 样式，请提供独立 CSL 文件",
                "Dependent CSL styles are unsupported. Provide an independent CSL file.",
                "依存型の CSL スタイルには対応していません。独立した CSL ファイルを指定してください"
            ),
            Some(SourceSpan::new("texel.toml", 0, 0)),
        ))),
    }
}

fn collect_section_cites(
    scope_key: &str,
    section_id: &str,
    blocks: &[BlockIr],
    explicit_bibs: &mut BTreeMap<String, String>,
    cite_ordinal: &mut usize,
    occurrences: &mut Vec<RawCiteOccurrence>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for block in blocks {
        match &block.value {
            BlockKind::Bibliography => {
                if explicit_bibs.contains_key(scope_key) {
                    diagnostics.push(Diagnostic::error(
                        "E0103",
                        tr!(
                            "同一 bibliography 作用域内最多允许一处显式 ::: bibliography 块",
                            "Only one explicit ::: bibliography block is allowed per bibliography scope",
                            "同じ参考文献の範囲に明示できる ::: bibliography ブロックは 1 つだけです"
                        ),
                        Some(block.meta.span.clone()),
                    ));
                } else {
                    explicit_bibs.insert(scope_key.to_owned(), section_id.to_owned());
                }
            }
            BlockKind::Paragraph { children } | BlockKind::Heading { children, .. } => {
                collect_inline_cites(
                    scope_key,
                    section_id,
                    children,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
            }
            BlockKind::Table {
                caption,
                header,
                rows,
                ..
            } => {
                collect_inline_cites(
                    scope_key,
                    section_id,
                    caption,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
                for cell in header {
                    collect_inline_cites(
                        scope_key,
                        section_id,
                        cell,
                        cite_ordinal,
                        occurrences,
                        diagnostics,
                    );
                }
                for row in rows {
                    for cell in row {
                        collect_inline_cites(
                            scope_key,
                            section_id,
                            cell,
                            cite_ordinal,
                            occurrences,
                            diagnostics,
                        );
                    }
                }
            }
            BlockKind::Figure { caption, .. } => {
                collect_inline_cites(
                    scope_key,
                    section_id,
                    caption,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
            }
            BlockKind::FigureGroup {
                caption, figures, ..
            } => {
                collect_inline_cites(
                    scope_key,
                    section_id,
                    caption,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
                for fig in figures {
                    collect_inline_cites(
                        scope_key,
                        section_id,
                        &fig.caption,
                        cite_ordinal,
                        occurrences,
                        diagnostics,
                    );
                }
            }
            BlockKind::Environment { body, .. } => {
                collect_section_cites(
                    scope_key,
                    section_id,
                    body,
                    explicit_bibs,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
            }
            BlockKind::List { items, .. } => {
                for item in items {
                    collect_section_cites(
                        scope_key,
                        section_id,
                        item,
                        explicit_bibs,
                        cite_ordinal,
                        occurrences,
                        diagnostics,
                    );
                }
            }
            BlockKind::Quote { children } | BlockKind::Footnote { children, .. } => {
                collect_section_cites(
                    scope_key,
                    section_id,
                    children,
                    explicit_bibs,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
            }
            BlockKind::Callout {
                title, children, ..
            } => {
                collect_inline_cites(
                    scope_key,
                    section_id,
                    title,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
                collect_section_cites(
                    scope_key,
                    section_id,
                    children,
                    explicit_bibs,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
            }
            BlockKind::Tabs { items, .. } => {
                for tab in items {
                    collect_inline_cites(
                        scope_key,
                        section_id,
                        &tab.title,
                        cite_ordinal,
                        occurrences,
                        diagnostics,
                    );
                    collect_section_cites(
                        scope_key,
                        section_id,
                        &tab.children,
                        explicit_bibs,
                        cite_ordinal,
                        occurrences,
                        diagnostics,
                    );
                }
            }
            BlockKind::Equation { .. }
            | BlockKind::Code { .. }
            | BlockKind::Output { .. }
            | BlockKind::ThematicBreak => {}
        }
    }
}

fn collect_inline_cites(
    scope_key: &str,
    section_id: &str,
    inlines: &[Inline],
    cite_ordinal: &mut usize,
    occurrences: &mut Vec<RawCiteOccurrence>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for inline in inlines {
        match &inline.value {
            InlineKind::Citation { raw } => {
                let occurrence = format!("{section_id}:cite:{}", *cite_ordinal);
                *cite_ordinal += 1;
                match parse_citation(raw, &inline.span) {
                    Ok(items) => occurrences.push(RawCiteOccurrence {
                        scope_key: scope_key.to_owned(),
                        occurrence,
                        section: section_id.to_owned(),
                        items,
                        span: inline.span.clone(),
                    }),
                    Err(d) => diagnostics.push(*d),
                }
            }
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. } => {
                collect_inline_cites(
                    scope_key,
                    section_id,
                    children,
                    cite_ordinal,
                    occurrences,
                    diagnostics,
                );
            }
            _ => {}
        }
    }
}
