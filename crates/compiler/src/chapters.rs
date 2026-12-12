//! Normalize v2 book inputs, then partition the cached AST without changing source offsets.
use crate::lower::{extract_id, plain_inline_text};
use crate::publication::join;
use crate::{BuildRequest, fs_safe::paths_overlap, read_markdown};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use texel_core::*;
use toml::Spanned;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PartInput {
    pub id: String,
    pub title: Spanned<String>,
    pub source: Option<String>,
    pub chapters: Option<Vec<ChapterInput>>,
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

#[derive(Default)]
pub(super) struct Outlines {
    pub by_source: BTreeMap<String, Outline>,
    pub loaded: BTreeMap<String, (SourceFile, ParseResult)>,
    pub part_paths: Vec<String>,
    pub hits: usize,
}

fn span(path: &str, value: &Spanned<String>) -> SourceSpan {
    let range = value.span();
    SourceSpan::new(path, range.start, range.end)
}

fn conflict(span: SourceSpan, message: &str) -> Box<Diagnostic> {
    Box::new(Diagnostic::error("E0002", message, Some(span)))
}

fn at(file: &SourceFile, span: &SourceSpan, message: impl Into<String>) -> Box<Diagnostic> {
    let mut d = Diagnostic::error("E0106", message, Some(span.clone()));
    d.position = file.position(span.start);
    Box::new(d)
}

struct Reader<'a> {
    manifest: &'a str,
    request: &'a BuildRequest,
    canon: &'a Path,
    config: &'a Config,
    seen: BTreeSet<String>,
    plan: Outlines,
}

pub(super) fn normalize(
    inputs: Vec<PartInput>,
    appendices: &[Section],
    manifest: &str,
    request: &BuildRequest,
    canon: &Path,
    config: &Config,
) -> DiagResult<(Vec<Part>, Outlines)> {
    let mut reader = Reader {
        manifest,
        request,
        canon,
        config,
        seen: BTreeSet::new(),
        plan: Outlines::default(),
    };
    let mut parts = inputs
        .into_iter()
        .map(|part| reader.part(part))
        .collect::<DiagResult<Vec<_>>>()?;
    // A whole file occupies one validation slot even if it defines many H2s.
    // Allocate after expansion so no author's ID can collide with a slot.
    let mut ids = BTreeSet::new();
    for part in &parts {
        ids.insert(part.id.clone());
        for ch in &part.chapters {
            ids.insert(ch.id.clone());
            ids.extend(ch.sections.iter().map(|s| s.id.clone()));
        }
    }
    ids.extend(appendices.iter().map(|s| s.id.clone()));
    for ch in parts.iter_mut().flat_map(|p| &mut p.chapters) {
        if let Some(slot) = ch.sections.first_mut()
            && matches!(
                reader.plan.by_source.get(&join(manifest, &slot.source)),
                Some(Outline::Whole(_))
            )
        {
            slot.id = format!("sec-{}-body", ch.id);
            while !ids.insert(slot.id.clone()) {
                slot.id.push('_');
            }
        }
    }
    Ok((parts, reader.plan))
}

impl Reader<'_> {
    fn part(&mut self, part: PartInput) -> DiagResult<Part> {
        let declared = span(self.manifest, &part.title);
        let mut chapters = Vec::new();
        match (part.source, part.chapters) {
            (Some(src), None) => {
                let (file, parsed) = self.read(&src, &declared, None)?;
                self.plan.part_paths.push(file.id.clone());
                let mut nodes = parsed.ast.blocks.as_slice();
                if let Some(AstNode {
                    value: Block::Heading { .. },
                    ..
                }) = nodes.first()
                {
                    let input = Section {
                        id: part.id.clone(),
                        title: part.title.get_ref().clone(),
                        source: file.id.clone(),
                    };
                    require_heading(nodes, &input, 1, &part.id, &declared).map_err(|mut d| {
                        d.position = d.primary.as_ref().and_then(|s| file.position(s.start));
                        d
                    })?;
                    nodes = &nodes[1..];
                }
                if nodes.is_empty() {
                    return Err(at(
                        &file,
                        &SourceSpan::new(&file.id, 0, 0),
                        "Part 文件必须引入至少一章",
                    ));
                }
                for node in nodes {
                    let child = target(&src, &file, node, &[&src])?;
                    let (sf, chapter) = self.read(&child, &node.span, Some(&file))?;
                    let (id, title) = heading(
                        &sf,
                        &chapter.ast.blocks,
                        1,
                        format!("ch-{}-{}", part.id, chapters.len() + 1),
                    )?;
                    chapters.push(self.chapter(
                        Chapter {
                            id,
                            title,
                            sections: vec![],
                        },
                        child,
                        node.span.clone(),
                        (sf, chapter),
                        Some(&src),
                    )?);
                }
            }
            (None, Some(rows)) => {
                for row in rows {
                    chapters.push(self.manifest_chapter(row)?);
                }
            }
            _ => {
                return Err(conflict(
                    declared,
                    "每个 Part 只能选择 source 或 chapters，且必须提供其中一项",
                ));
            }
        }
        Ok(Part {
            id: part.id,
            title: part.title.into_inner(),
            chapters,
        })
    }

    fn manifest_chapter(&mut self, row: ChapterInput) -> DiagResult<Chapter> {
        let declared = span(self.manifest, &row.title);
        let mut ch = Chapter {
            id: row.id,
            title: row.title.into_inner(),
            sections: vec![],
        };
        match (row.source, row.sections) {
            (Some(src), None) => {
                let file = self.read(&src, &declared, None)?;
                ch = self.chapter(ch, src, declared, file, None)?;
            }
            (None, Some(sections)) => {
                for s in sections {
                    let path = join(self.manifest, &s.source);
                    self.plan
                        .by_source
                        .insert(path, Outline::Split(span(self.manifest, &s.title)));
                    ch.sections.push(Section {
                        id: s.id,
                        title: s.title.into_inner(),
                        source: s.source,
                    });
                }
            }
            _ => {
                return Err(conflict(
                    declared,
                    "每章只能选择 source 或 sections，且必须提供其中一项",
                ));
            }
        }
        Ok(ch)
    }

    fn read(
        &mut self,
        src: &str,
        origin: &SourceSpan,
        parent: Option<&SourceFile>,
    ) -> DiagResult<(SourceFile, ParseResult)> {
        let fail = |message: &str| match parent {
            Some(file) => at(file, origin, message),
            None => conflict(origin.clone(), message),
        };
        validate_rel_posix_path(src).map_err(fail)?;
        let path = join(self.manifest, src);
        if !src.ends_with(".md")
            || paths_overlap(
                &self.config.project.output.to_lowercase(),
                &path.to_lowercase(),
            )
        {
            return Err(fail("编排文件必须为输出目录之外的 Markdown 文件"));
        }
        if !self.seen.insert(path.to_lowercase()) {
            return Err(fail("同一源文件不能重复引入"));
        }
        let (sf, parsed) = read_markdown(
            self.request,
            self.canon,
            self.config,
            &path,
            &mut self.plan.hits,
        )
        .map_err(|d| {
            if parent.is_some() {
                fail(&d.message)
            } else {
                d
            }
        })?;
        if let Some(d) = parsed
            .diagnostics
            .iter()
            .find(|d| d.severity == Severity::Error)
        {
            return Err(Box::new(d.clone()));
        }
        Ok((sf, parsed))
    }

    fn chapter(
        &mut self,
        mut chapter: Chapter,
        src: String,
        declared: SourceSpan,
        (file, mut parsed): (SourceFile, ParseResult),
        part: Option<&str>,
    ) -> DiagResult<Chapter> {
        self.plan
            .by_source
            .insert(file.id.clone(), Outline::Whole(declared));
        chapter.sections.push(Section {
            id: String::new(),
            title: chapter.title.clone(),
            source: src.clone(),
        });
        let nodes = &mut parsed.ast.blocks;
        if let Some(start) = nodes
            .iter()
            .position(|n| matches!(n.value, Block::Include { .. }))
        {
            if nodes[..start]
                .iter()
                .any(|n| matches!(n.value, Block::Heading { level: 2, .. }))
            {
                return Err(at(
                    &file,
                    &nodes[start].span,
                    "章内请统一使用 H2 或引入节文件",
                ));
            }
            let mut ancestors = vec![src.as_str()];
            ancestors.extend(part);
            for node in &nodes[start..] {
                let child = target(&src, &file, node, &ancestors)?;
                let (sf, parsed) = self.read(&child, &node.span, Some(&file))?;
                let (id, title) = heading(
                    &sf,
                    &parsed.ast.blocks,
                    2,
                    format!("sec-{}-{}", chapter.id, chapter.sections.len()),
                )?;
                if let Some(extra) = parsed
                    .ast
                    .blocks
                    .iter()
                    .find(|n| matches!(n.value, Block::Include { .. }))
                {
                    ancestors.push(&child);
                    target(&child, &sf, extra, &ancestors)?;
                    return Err(at(&sf, &extra.span, "节文件不能继续引入文件"));
                }
                self.plan
                    .by_source
                    .insert(sf.id.clone(), Outline::Split(node.span.clone()));
                self.plan.loaded.insert(sf.id.clone(), (sf, parsed));
                chapter.sections.push(Section {
                    id,
                    title,
                    source: child,
                });
            }
            // Only truncate our in-memory AST, never the cached parse or the file.
            nodes.truncate(start);
        }
        self.plan.loaded.insert(file.id.clone(), (file, parsed));
        Ok(chapter)
    }
}

fn target(
    parent: &str,
    file: &SourceFile,
    node: &AstNode,
    ancestors: &[&str],
) -> DiagResult<String> {
    let Block::Include { path } = &node.value else {
        return Err(at(file, &node.span, "编排列表中只能写独占一行的引入指令"));
    };
    validate_rel_posix_path(path).map_err(|reason| at(file, &node.span, reason))?;
    let child = join(parent, path);
    if ancestors
        .iter()
        .any(|p| p.to_lowercase() == child.to_lowercase())
    {
        return Err(at(
            file,
            &node.span,
            "检测到循环引入，请移除指向当前文件或上级的指令",
        ));
    }
    Ok(child)
}

fn heading(
    file: &SourceFile,
    nodes: &[AstNode],
    level: u8,
    fallback: String,
) -> DiagResult<(String, String)> {
    if let Some(AstNode {
        value:
            Block::Heading {
                level: actual,
                children,
                attrs,
            },
        ..
    }) = nodes.first()
        && *actual == level
    {
        let title = plain_inline_text(children).trim().to_owned();
        let id = extract_id(attrs).map(|(id, _)| id).unwrap_or(fallback);
        if valid_id(&id) && !title.is_empty() {
            return Ok((id, title));
        }
    }
    let span = nodes
        .first()
        .map(|n| n.span.clone())
        .unwrap_or_else(|| SourceSpan::new(&file.id, 0, 0));
    let mut d = invalid(
        &span,
        format!("引入的文件必须以非空 H{level} 标题开头，请检查标题和 ID"),
    );
    d.position = file.position(span.start);
    Err(d)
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
