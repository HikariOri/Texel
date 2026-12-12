//! Normalize v2 book inputs, then partition the cached AST without changing source offsets.
use crate::lower::{extract_id, plain_inline_text};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use texel_core::*;
use toml::Spanned;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PartInput {
    pub id: String,
    pub title: String,
    pub chapters: Vec<ChapterInput>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ChapterInput {
    id: String,
    title: Spanned<String>,
    source: Option<String>,
    sections: Option<Vec<SectionInput>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SectionInput {
    id: String,
    title: Spanned<String>,
    source: String,
}

pub(super) enum Outline {
    Whole(SourceSpan),
    Split(SourceSpan),
}
pub(super) type Outlines = BTreeMap<String, Outline>;

fn span(path: &str, value: &Spanned<String>) -> SourceSpan {
    let range = value.span();
    SourceSpan::new(path, range.start, range.end)
}

pub(super) fn normalize(
    inputs: Vec<PartInput>,
    appendices: &[Section],
    path: &str,
    layout: BookLayout,
) -> DiagResult<(Vec<Part>, Outlines)> {
    // Whole-file slots exist only until parsing. Never reserve one of the author's IDs.
    let mut ids = BTreeSet::new();
    for part in &inputs {
        ids.insert(part.id.clone());
        for ch in &part.chapters {
            ids.insert(ch.id.clone());
            ids.extend(ch.sections.iter().flatten().map(|s| s.id.clone()));
        }
    }
    ids.extend(appendices.iter().map(|s| s.id.clone()));
    let mut parts = Vec::new();
    let mut outlines = Outlines::new();
    for part in inputs {
        let mut chapters = Vec::new();
        for ch in part.chapters {
            let sections = match (ch.source, ch.sections) {
                (Some(source), None) if layout == BookLayout::Chapter => {
                    // One input slot for path/overlap checks. Only the split AST enters IR.
                    let mut id = format!("sec-{}-body", ch.id);
                    while !ids.insert(id.clone()) {
                        id.push('_');
                    }
                    outlines.insert(id.clone(), Outline::Whole(span(path, &ch.title)));
                    vec![Section {
                        id,
                        title: ch.title.get_ref().clone(),
                        source,
                    }]
                }
                (None, Some(rows)) => rows
                    .into_iter()
                    .map(|s| {
                        if layout == BookLayout::Chapter {
                            outlines.insert(s.id.clone(), Outline::Split(span(path, &s.title)));
                        }
                        Section {
                            id: s.id,
                            title: s.title.into_inner(),
                            source: s.source,
                        }
                    })
                    .collect(),
                _ => {
                    return Err(Box::new(Diagnostic::error(
                        "E0002",
                        "章必须列出 sections，或在 chapter 布局下单独指定 source，不能同时使用两者",
                        Some(span(path, &ch.title)),
                    )));
                }
            };
            if layout == BookLayout::Chapter && sections.iter().any(|s| !s.source.ends_with(".md"))
            {
                return Err(Box::new(Diagnostic::error(
                    "E0002",
                    "chapter 布局的正文章节仅接受 Markdown，请使用 .md 或切回 section 布局",
                    Some(span(path, &ch.title)),
                )));
            }
            chapters.push(Chapter {
                id: ch.id,
                title: ch.title.into_inner(),
                sections,
            });
        }
        parts.push(Part {
            id: part.id,
            title: part.title,
            chapters,
        });
    }
    Ok((parts, outlines))
}

fn invalid(span: &SourceSpan, message: impl Into<String>) -> Box<Diagnostic> {
    Box::new(Diagnostic::error("E0105", message, Some(span.clone())))
}

fn require_heading(
    nodes: &[AstNode],
    input: &Section,
    level: u8,
    id: &str,
    declared: &SourceSpan,
) -> DiagResult<()> {
    let Some(first) = nodes.first() else {
        return Err(invalid(
            &SourceSpan::new(&input.source, 0, 0),
            format!("空文件，需以 H{level} 标题开头"),
        ));
    };
    if let Block::Heading {
        level: actual,
        children,
        attrs,
    } = &first.value
        && *actual == level
    {
        let title = plain_inline_text(children);
        if title.trim() != input.title.trim() {
            let mut d = invalid(
                &first.span,
                format!(
                    "H{level} 标题「{}」与清单标题「{}」不一致",
                    title.trim(),
                    input.title
                ),
            );
            d.related.push(declared.clone());
            d.hint = Some(format!("请统一 Markdown 和 {} 中的标题", declared.source));
            return Err(d);
        }
        if let Some((explicit, attr)) = extract_id(attrs)
            && explicit != id
        {
            return Err(invalid(
                &attr,
                format!("H{level} ID 应与清单中的 {id} 一致"),
            ));
        }
        return Ok(());
    }
    Err(invalid(
        &first.span,
        format!("文件首块应为 H{level} 标题「{}」", input.title),
    ))
}

pub(super) struct SectionSlice<'a> {
    pub input: Section,
    pub heading: Option<&'a SourceSpan>,
    pub body: &'a [AstNode],
}

/// Borrow original blocks so diagnostics, assets and reference occurrences retain file offsets.
pub(super) fn split<'a>(
    outline: Option<&Outline>,
    chapter: &Chapter,
    input: &Section,
    nodes: &'a [AstNode],
) -> DiagResult<Vec<SectionSlice<'a>>> {
    let whole = match outline {
        None => {
            return Ok(vec![SectionSlice {
                input: input.clone(),
                heading: None,
                body: nodes,
            }]);
        }
        Some(Outline::Whole(span)) => {
            require_heading(nodes, input, 1, &chapter.id, span)?;
            true
        }
        Some(Outline::Split(span)) => {
            require_heading(nodes, input, 2, &input.id, span)?;
            false
        }
    };
    let mut sections = Vec::new();
    let mut current = if whole {
        Section {
            id: format!("auto-intro-{}", chapter.id),
            ..input.clone()
        }
    } else {
        input.clone()
    };
    let mut begin = 1;
    let mut index = 0;
    for (offset, node) in nodes.iter().enumerate().skip(1) {
        let Block::Heading {
            level,
            children,
            attrs,
        } = &node.value
        else {
            continue;
        };
        match level {
            1 => return Err(invalid(&node.span, "章内不允许再出现 H1，节标题应使用 H2")),
            2 if !whole => {
                return Err(invalid(
                    &node.span,
                    "每个节文件只允许一个 H2，节内标题请使用 H3",
                ));
            }
            2 => {
                if index > 0 || offset > begin {
                    sections.push(SectionSlice {
                        input: current,
                        heading: Some(&nodes[begin - 1].span),
                        body: &nodes[begin..offset],
                    });
                }
                index += 1;
                let title = plain_inline_text(children).trim().to_owned();
                if title.is_empty() {
                    return Err(invalid(&node.span, "节标题不能为空"));
                }
                let id = extract_id(attrs)
                    .map(|a| a.0)
                    .unwrap_or_else(|| format!("sec-{}-{index}", chapter.id));
                if !valid_id(&id) {
                    return Err(invalid(&node.span, "节 ID 无效"));
                }
                current = Section {
                    id,
                    title,
                    source: input.source.clone(),
                };
                begin = offset + 1;
            }
            _ if whole && index == 0 => {
                return Err(invalid(&node.span, "H1 之后的下一层标题必须为 H2"));
            }
            _ => {}
        }
    }
    if !whole || index > 0 || begin < nodes.len() {
        sections.push(SectionSlice {
            input: current,
            heading: Some(&nodes[begin - 1].span),
            body: &nodes[begin..],
        });
    }
    Ok(sections)
}
