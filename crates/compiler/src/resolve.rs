//! Global symbol table collection and cross-file reference/relation resolution (REFERENCE_SPEC).

use crate::bib::resolve_bibliography;
use crate::graph::build_graph_and_search;
use crate::lower::plain_inline_text;
use crate::number::assign_numbers;
use std::collections::BTreeMap;
use std::path::Path;
use texel_core::tr;
use texel_core::*;
use texel_parser::refs::parse_reference;

pub struct Index {
    pub symbols: BTreeMap<String, Symbol>,
    numbers: BTreeMap<String, String>,
    diagnostics: Vec<Diagnostic>,
}
pub fn collect(book: &BookIr, config: &Config) -> Index {
    let (numbers, mut diagnostics) = assign_numbers(book, config);
    let mut symbols: BTreeMap<String, Symbol> = BTreeMap::new();

    // Pass 1: collect all structural and explicit-ID block symbols in deterministic book order.
    for part in &book.parts {
        let key = format!("part:{}", part.id);
        insert_symbol(
            &mut symbols,
            config,
            &mut diagnostics,
            Symbol {
                id: part.id.clone(),
                key: key.clone(),
                kind: "part".into(),
                title: Some(part.title.clone()),
                section: None,
                span: Some(SourceSpan::new("book.toml", 0, 0)),
                number: numbers.get(&key).cloned(),
                href: format!("parts/{}.html", part.id),
            },
        );
        for chapter in &part.chapters {
            let key = format!("ch:{}", chapter.id);
            insert_symbol(
                &mut symbols,
                config,
                &mut diagnostics,
                Symbol {
                    id: chapter.id.clone(),
                    key: key.clone(),
                    kind: "chapter".into(),
                    title: Some(chapter.title.clone()),
                    section: None,
                    span: Some(SourceSpan::new("book.toml", 0, 0)),
                    number: numbers.get(&key).cloned(),
                    href: format!("chapters/{}.html", chapter.id),
                },
            );
            for section in &chapter.sections {
                let key = format!("sec:{}", section.id);
                let page = config.section_page_path(&part.id, &chapter.id, &section.id);
                if !section.is_intro() {
                    insert_symbol(
                        &mut symbols,
                        config,
                        &mut diagnostics,
                        Symbol {
                            id: section.id.clone(),
                            key: key.clone(),
                            kind: "section".into(),
                            title: Some(section.title.clone()),
                            section: Some(section.id.clone()),
                            span: Some(
                                section
                                    .heading_span
                                    .clone()
                                    .unwrap_or_else(|| SourceSpan::new("book.toml", 0, 0)),
                            ),
                            number: numbers.get(&key).cloned(),
                            href: if config.chapter_page(&part.id) {
                                format!("{page}#{}", section.id)
                            } else {
                                page.clone()
                            },
                        },
                    );
                }
                collect_block_symbols(
                    &section.id,
                    &page,
                    &section.blocks,
                    &numbers,
                    &mut symbols,
                    config,
                    &mut diagnostics,
                );
            }
        }
    }

    if config
        .publication
        .as_ref()
        .is_some_and(|m| m.is_single_page())
    {
        symbols.remove(POST_PART);
        symbols.remove("ch-texel-post");
        symbols.remove("ch-texel-about");
    }
    if config.publication.is_some() {
        symbols.remove(BODY_PART);
    }
    Index {
        symbols,
        numbers,
        diagnostics,
    }
}
pub fn resolve_indexed(
    book: BookIr,
    config: &Config,
    project_root: &Path,
    canon_root: &Path,
    index: Index,
    external: &BTreeMap<String, Symbol>,
) -> (ResolvedBook, Vec<Diagnostic>) {
    let Index {
        mut symbols,
        numbers,
        mut diagnostics,
    } = index;
    symbols.extend(external.clone());
    // Pass 2: validate relation targets and resolve all cross-references across the entire book.
    let zh = config
        .project
        .language
        .to_ascii_lowercase()
        .starts_with("zh");
    let mut refs: Vec<ResolvedRef> = Vec::new();
    for part in &book.parts {
        for chapter in &part.chapters {
            for section in &chapter.sections {
                let mut ref_ordinal = 0usize;
                resolve_blocks(
                    &section.id,
                    &section.blocks,
                    &symbols,
                    config,
                    zh,
                    &mut ref_ordinal,
                    &mut refs,
                    &mut diagnostics,
                );
            }
        }
    }

    // Pass 3: resolve BibTeX/CSL citations and bibliographies.
    let bib = resolve_bibliography(&book, config, project_root, canon_root);
    diagnostics.extend(bib.diagnostics);

    // Pass 4: build deterministic knowledge graph, Tarjan SCC depends_on cycle warnings (W0601), and offline search index.
    let (mut graph, mut search, graph_diags) = build_graph_and_search(
        &book,
        &symbols,
        &refs,
        &bib.citations,
        &bib.bibliographies,
        config,
    );
    diagnostics.extend(graph_diags);

    if config.publication.is_some() {
        symbols.retain(|id, _| !id.contains("::"));
        let keep = |id: &str| symbols.contains_key(id) || id.starts_with("bib:");
        graph.edges.retain(|e| {
            let ok = |s: &str| keep(s) || external.get(s).is_some_and(|s| !s.href.is_empty());
            ok(&e.from) && ok(&e.to)
        });
        let used: std::collections::BTreeSet<_> =
            graph.edges.iter().flat_map(|e| [&e.from, &e.to]).collect();
        graph.nodes.retain(|n| keep(&n.id) || used.contains(&n.id));
        search.items.retain(|n| keep(&n.id));
    }
    let resolved = ResolvedBook {
        schema_version: 1,
        book,
        symbols,
        numbers,
        refs,
        citations: bib.citations,
        bibliographies: bib.bibliographies,
        graph,
        search,
        uses_bundled_csl: bib.uses_bundled_csl,
        precompiled_math: BTreeMap::new(),
    };
    (resolved, diagnostics)
}

fn suggest_scoped_id(id: &str, section: Option<&str>) -> String {
    let raw_slug = section
        .unwrap_or("alt")
        .strip_prefix("sec-")
        .unwrap_or_else(|| section.unwrap_or("alt"));
    let slug: String = raw_slug
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let slug = if slug.is_empty() {
        "alt"
    } else {
        slug.as_str()
    };
    if let Some((prefix, rest)) = id.split_once('-') {
        format!("{prefix}-{slug}-{rest}")
    } else {
        format!("{id}-{slug}")
    }
}

fn insert_symbol(
    symbols: &mut BTreeMap<String, Symbol>,
    config: &Config,
    diagnostics: &mut Vec<Diagnostic>,
    sym: Symbol,
) {
    if let Some(prev) = symbols.get(&sym.id) {
        let mut diag = Diagnostic::error(
            "E0202",
            tr!(
                format,
                "重复 ID：{}",
                "Duplicate ID {}",
                "ID {} が重複しています",
                sym.id
            ),
            sym.span.clone(),
        );
        if let Some(prev_span) = &prev.span {
            diag.related.push(prev_span.clone());
        }
        let first_loc = prev
            .span
            .as_ref()
            .map(|s| s.source.as_str())
            .or(prev.section.as_deref())
            .unwrap_or("book.toml");
        let suggestion = suggest_scoped_id(&sym.id, sym.section.as_deref());
        diag.hint = Some(tr!(
            format,
            "全局 ID 须在全书唯一（首次定义位于 {first_loc}）；建议按所属主题重命名，例如 `{suggestion}`，若无需被引用可移除该 ID",
            "IDs must be unique throughout the book (first defined at {first_loc}). Rename the ID by topic, for example `{suggestion}`, or remove it if unused.",
            "ID は書籍全体で一意にしてください（最初の定義は {first_loc}）。主題に合わせて `{suggestion}` などに変更するか、参照しない場合は削除してください"
        ));
        diagnostics.push(diag);
        return;
    }
    if let Some(expected_desc) = prefix_mismatch(&sym.id, &sym.kind, config) {
        diagnostics.push(Diagnostic::warning(
            "W0203",
            tr!(format,
                "ID \"{}\" 前缀与对象类型 \"{}\" 不匹配（该前缀通常用于 {expected_desc}）",
                "The prefix of ID \"{}\" does not match type \"{}\" (normally used for {expected_desc})",
                "ID \"{}\" の接頭辞が型 \"{}\" と一致しません（通常は {expected_desc} に使用します）",
                sym.id, sym.kind
            ),
            sym.span.clone(),
        ));
    }
    symbols.insert(sym.id.clone(), sym);
}

fn prefix_mismatch(id: &str, kind: &str, config: &Config) -> Option<&'static str> {
    let check = |expected: &[&str], desc: &'static str| -> Option<&'static str> {
        if expected.contains(&kind) {
            None
        } else {
            Some(desc)
        }
    };
    if id.starts_with("thm-") {
        if config.is_provable_env(kind) {
            None
        } else {
            check(
                &[
                    "theorem",
                    "lemma",
                    "corollary",
                    "proposition",
                    "axiom",
                    "conjecture",
                    "property",
                    "identity",
                ],
                tr!(
                    "theorem 类环境",
                    "theorem-like environments",
                    "定理系の環境"
                ),
            )
        }
    } else if id.starts_with("def-") {
        check(&["definition"], "definition")
    } else if id.starts_with("eq-") {
        check(&["equation"], "equation")
    } else if id.starts_with("fig-") {
        check(
            &["figure", "figure-group", "model", "video"],
            "figure/figure-group/model/video",
        )
    } else if id.starts_with("tbl-") {
        check(&["table"], "table")
    } else if id.starts_with("part-") {
        check(&["part"], "part")
    } else if id.starts_with("ch-") {
        check(&["chapter"], "chapter")
    } else if id.starts_with("sec-") {
        check(&["section", "heading"], "section/heading")
    } else {
        None
    }
}

fn collect_block_symbols(
    section_id: &str,
    page: &str,
    blocks: &[BlockIr],
    numbers: &BTreeMap<String, String>,
    symbols: &mut BTreeMap<String, Symbol>,
    config: &Config,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for block in blocks {
        if let Some(id) = &block.meta.id {
            let (kind, title) = match &block.value {
                BlockKind::Heading { children, .. } => {
                    ("heading".to_owned(), Some(plain_inline_text(children)))
                }
                BlockKind::Environment { env, .. } => (env.clone(), block.meta.title.clone()),
                BlockKind::Equation { .. } => ("equation".to_owned(), block.meta.title.clone()),
                BlockKind::Table { .. } => ("table".to_owned(), block.meta.title.clone()),
                BlockKind::Figure { embed, .. } => (
                    Embed::counter_kind(embed.as_ref()).to_owned(),
                    block.meta.title.clone(),
                ),
                BlockKind::FigureGroup { .. } => {
                    ("figure-group".to_owned(), block.meta.title.clone())
                }
                BlockKind::Callout { .. } => ("callout".to_owned(), block.meta.title.clone()),
                BlockKind::Tabs { .. } => ("tabs".to_owned(), block.meta.title.clone()),
                _ => ("block".to_owned(), block.meta.title.clone()),
            };
            insert_symbol(
                symbols,
                config,
                diagnostics,
                Symbol {
                    id: id.clone(),
                    key: block.meta.key.clone(),
                    kind,
                    title,
                    section: Some(section_id.to_owned()),
                    span: Some(block.meta.span.clone()),
                    number: numbers.get(&block.meta.key).cloned(),
                    href: format!("{page}#{id}"),
                },
            );
        }
        match &block.value {
            BlockKind::Environment { body, .. } => {
                collect_block_symbols(
                    section_id,
                    page,
                    body,
                    numbers,
                    symbols,
                    config,
                    diagnostics,
                );
            }
            BlockKind::FigureGroup { figures, .. } => {
                for fig in figures {
                    if let Some(id) = &fig.meta.id {
                        insert_symbol(
                            symbols,
                            config,
                            diagnostics,
                            Symbol {
                                id: id.clone(),
                                key: fig.meta.key.clone(),
                                kind: "figure".into(),
                                title: fig.meta.title.clone(),
                                section: Some(section_id.to_owned()),
                                span: Some(fig.meta.span.clone()),
                                number: numbers.get(&fig.meta.key).cloned(),
                                href: format!("{page}#{id}"),
                            },
                        );
                    }
                }
            }
            BlockKind::List { items, .. } => {
                for item in items {
                    collect_block_symbols(
                        section_id,
                        page,
                        item,
                        numbers,
                        symbols,
                        config,
                        diagnostics,
                    );
                }
            }
            BlockKind::Quote { children }
            | BlockKind::Footnote { children, .. }
            | BlockKind::Callout { children, .. } => {
                collect_block_symbols(
                    section_id,
                    page,
                    children,
                    numbers,
                    symbols,
                    config,
                    diagnostics,
                );
            }
            BlockKind::Tabs { items, .. } => {
                for tab in items {
                    collect_block_symbols(
                        section_id,
                        page,
                        &tab.children,
                        numbers,
                        symbols,
                        config,
                        diagnostics,
                    );
                }
            }
            BlockKind::Paragraph { .. }
            | BlockKind::Heading { .. }
            | BlockKind::Equation { .. }
            | BlockKind::Figure { .. }
            | BlockKind::Code { .. }
            | BlockKind::Output { .. }
            | BlockKind::Table { .. }
            | BlockKind::Bibliography
            | BlockKind::ThematicBreak => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_blocks(
    section_id: &str,
    blocks: &[BlockIr],
    symbols: &BTreeMap<String, Symbol>,
    config: &Config,
    zh: bool,
    ref_ordinal: &mut usize,
    refs: &mut Vec<ResolvedRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for block in blocks {
        for rel in &block.meta.relations {
            match symbols.get(&rel.target) {
                None => {
                    diagnostics.push(missing_target_diag(&rel.target, &block.meta.span, symbols));
                }
                Some(sym) => {
                    if rel.kind == "of" && !config.is_provable_env(&sym.kind) {
                        diagnostics.push(Diagnostic::error(
                            "E0204",
                            tr!(format,
                                "proof 的 of 属性目标 \"{}\" 的类型为 \"{}\"，必须指向定理类对象",
                                "The proof target \"{}\" specified by of has type \"{}\". Use a theorem-like object.",
                                "proof の of が指す \"{}\" の型は \"{}\" です。定理系の対象を指定してください",
                                rel.target, sym.kind
                            ),
                            Some(block.meta.span.clone()),
                        ));
                    }
                }
            }
        }

        match &block.value {
            BlockKind::Paragraph { children } | BlockKind::Heading { children, .. } => {
                resolve_inlines(
                    section_id,
                    children,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
            }
            BlockKind::Table {
                caption,
                header,
                rows,
                ..
            } => {
                resolve_inlines(
                    section_id,
                    caption,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
                for cell in header {
                    resolve_inlines(
                        section_id,
                        cell,
                        symbols,
                        config,
                        zh,
                        ref_ordinal,
                        refs,
                        diagnostics,
                    );
                }
                for row in rows {
                    for cell in row {
                        resolve_inlines(
                            section_id,
                            cell,
                            symbols,
                            config,
                            zh,
                            ref_ordinal,
                            refs,
                            diagnostics,
                        );
                    }
                }
            }
            BlockKind::Figure { caption, .. } => {
                resolve_inlines(
                    section_id,
                    caption,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
            }
            BlockKind::FigureGroup {
                caption, figures, ..
            } => {
                resolve_inlines(
                    section_id,
                    caption,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
                for fig in figures {
                    for rel in &fig.meta.relations {
                        if symbols.get(&rel.target).is_none() {
                            diagnostics.push(missing_target_diag(
                                &rel.target,
                                &fig.meta.span,
                                symbols,
                            ));
                        }
                    }
                    resolve_inlines(
                        section_id,
                        &fig.caption,
                        symbols,
                        config,
                        zh,
                        ref_ordinal,
                        refs,
                        diagnostics,
                    );
                }
            }
            BlockKind::Environment { body, .. } => {
                resolve_blocks(
                    section_id,
                    body,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
            }
            BlockKind::List { items, .. } => {
                for item in items {
                    resolve_blocks(
                        section_id,
                        item,
                        symbols,
                        config,
                        zh,
                        ref_ordinal,
                        refs,
                        diagnostics,
                    );
                }
            }
            BlockKind::Quote { children } | BlockKind::Footnote { children, .. } => {
                resolve_blocks(
                    section_id,
                    children,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
            }
            BlockKind::Callout {
                title, children, ..
            } => {
                resolve_inlines(
                    section_id,
                    title,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
                resolve_blocks(
                    section_id,
                    children,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
            }
            BlockKind::Tabs { items, .. } => {
                for tab in items {
                    resolve_inlines(
                        section_id,
                        &tab.title,
                        symbols,
                        config,
                        zh,
                        ref_ordinal,
                        refs,
                        diagnostics,
                    );
                    resolve_blocks(
                        section_id,
                        &tab.children,
                        symbols,
                        config,
                        zh,
                        ref_ordinal,
                        refs,
                        diagnostics,
                    );
                }
            }
            BlockKind::Equation { .. }
            | BlockKind::Code { .. }
            | BlockKind::Output { .. }
            | BlockKind::Bibliography
            | BlockKind::ThematicBreak => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_inlines(
    section_id: &str,
    inlines: &[Inline],
    symbols: &BTreeMap<String, Symbol>,
    config: &Config,
    zh: bool,
    ref_ordinal: &mut usize,
    refs: &mut Vec<ResolvedRef>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for inline in inlines {
        match &inline.value {
            InlineKind::Reference { raw } => {
                let occurrence = format!("{section_id}:ref:{}", *ref_ordinal);
                *ref_ordinal += 1;
                let Ok(parsed) = parse_reference(raw, &inline.span) else {
                    // Syntax error was already reported during lowering.
                    continue;
                };
                let mut items = Vec::with_capacity(parsed.targets.len());
                for target in &parsed.targets {
                    let Some(sym) = symbols.get(target) else {
                        diagnostics.push(missing_target_diag(target, &inline.span, symbols));
                        continue;
                    };
                    if parsed.format == RefFormat::Number && sym.number.is_none() {
                        diagnostics.push(Diagnostic::error(
                            "E0205",
                            tr!(
                                format,
                                "目标 \"{target}\" 无编号，不能使用 format=\"number\"",
                                "Target \"{target}\" has no number and cannot use format=\"number\"",
                                "参照先 \"{target}\" には番号がないため format=\"number\" を使用できません"
                            ),
                            Some(inline.span.clone()),
                        ));
                    }
                    let label =
                        format_ref_label(sym, parsed.format, parsed.text.as_deref(), config, zh);
                    items.push(ResolvedRefItem {
                        availability: if sym.href.is_empty() {
                            Availability::PreviewOnly
                        } else {
                            Availability::Published
                        },
                        target: target.clone(),
                        label,
                        href: sym.href.clone(),
                    });
                }
                refs.push(ResolvedRef {
                    occurrence,
                    section: section_id.to_owned(),
                    format: parsed.format,
                    text: parsed.text,
                    items,
                    span: inline.span.clone(),
                });
            }
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. } => {
                resolve_inlines(
                    section_id,
                    children,
                    symbols,
                    config,
                    zh,
                    ref_ordinal,
                    refs,
                    diagnostics,
                );
            }
            InlineKind::Text { .. }
            | InlineKind::Markup { .. }
            | InlineKind::Code { .. }
            | InlineKind::Math { .. }
            | InlineKind::Image { .. }
            | InlineKind::Citation { .. }
            | InlineKind::FootnoteRef { .. }
            | InlineKind::TaskMarker { .. }
            | InlineKind::SoftBreak
            | InlineKind::HardBreak => {}
        }
    }
}

fn format_ref_label(
    sym: &Symbol,
    format: RefFormat,
    custom_text: Option<&str>,
    config: &Config,
    zh: bool,
) -> String {
    if let Some(text) = custom_text {
        return text.to_owned();
    }
    if format == RefFormat::Number {
        return sym.number.clone().unwrap_or_else(|| sym.id.clone());
    }
    match sym.kind.as_str() {
        "part" => match &sym.number {
            Some(n) if zh => format!("第 {n} 部分"),
            Some(n) => format!("Part {n}"),
            None => sym.title.clone().unwrap_or_else(|| sym.id.clone()),
        },
        "chapter" => match &sym.number {
            Some(n) if zh => format!("第 {n} 章"),
            Some(n) => format!("Chapter {n}"),
            None => sym.title.clone().unwrap_or_else(|| sym.id.clone()),
        },
        "section" | "heading" => match &sym.number {
            Some(n) if n.bytes().all(|c| c.is_ascii_uppercase()) => {
                if zh {
                    format!("附录 {n}")
                } else {
                    format!("Appendix {n}")
                }
            }
            Some(n) if zh => format!("第 {n} 节"),
            Some(n) => format!("Section {n}"),
            None => sym.title.clone().unwrap_or_else(|| sym.id.clone()),
        },
        "equation" => match &sym.number {
            Some(n) if zh => format!("公式 ({n})"),
            Some(n) => format!("Equation ({n})"),
            None => sym.id.clone(),
        },
        "table" => {
            let prefix = if zh { "表" } else { "Table" };
            if let Some(n) = &sym.number {
                format!("{prefix} {n}")
            } else if let Some(title) = &sym.title {
                format!("{prefix} {title}")
            } else {
                sym.id.clone()
            }
        }
        "figure" | "figure-group" => {
            let prefix = if zh { "图" } else { "Figure" };
            if let Some(n) = &sym.number {
                format!("{prefix} {n}")
            } else if let Some(title) = &sym.title {
                format!("{prefix} {title}")
            } else {
                sym.id.clone()
            }
        }
        "callout" => sym
            .title
            .clone()
            .unwrap_or_else(|| if zh { "提示" } else { "Callout" }.to_owned()),
        env => {
            let kind_label = config.env_display_label(env, zh);
            if let Some(n) = &sym.number {
                format!("{kind_label} {n}")
            } else if let Some(title) = &sym.title {
                format!("{kind_label} {title}")
            } else {
                sym.id.clone()
            }
        }
    }
}

fn missing_target_diag(
    target: &str,
    span: &SourceSpan,
    symbols: &BTreeMap<String, Symbol>,
) -> Diagnostic {
    let mut diag = Diagnostic::error(
        "E0201",
        tr!(
            format,
            "找不到引用目标 ID：{target}",
            "Reference target ID not found ({target})",
            "参照先 ID {target} が見つかりません"
        ),
        Some(span.clone()),
    );
    diag.target = Some(target.to_owned());
    let mut candidates: Vec<(usize, &str)> = symbols
        .keys()
        .map(|k| (levenshtein(target, k), k.as_str()))
        .filter(|(dist, _)| *dist <= 4)
        .collect();
    candidates.sort();
    let top: Vec<&str> = candidates.into_iter().take(3).map(|(_, id)| id).collect();
    if !top.is_empty() {
        diag.hint = Some(tr!(
            format,
            "相近候选 ID：{}",
            "Similar IDs include {}",
            "類似の ID 候補は {} です",
            top.join(", ")
        ));
    }
    diag
}

pub(super) fn levenshtein(a: &str, b: &str) -> usize {
    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();
    let mut prev: Vec<usize> = (0..=b_bytes.len()).collect();
    let mut curr = vec![0; b_bytes.len() + 1];
    for (i, &ca) in a_bytes.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b_bytes.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_bytes.len()]
}
