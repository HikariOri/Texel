//! Knowledge graph construction, Tarjan SCC cycle detection (W0601), backlinks, local BFS, and offline search index.

use crate::lower::inline_text_with_labels;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use texel_core::tr;
use texel_core::*;

type EdgeKey = (String, String, String);

pub fn build_graph_and_search(
    book: &BookIr,
    symbols: &BTreeMap<String, Symbol>,
    refs: &[ResolvedRef],
    citations: &[ResolvedCitation],
    bibliographies: &[BibliographyOutput],
    config: &Config,
) -> (Graph, SearchIndex, Vec<Diagnostic>) {
    let zh = config
        .project
        .language
        .to_ascii_lowercase()
        .starts_with("zh");

    let refs_by_occ: BTreeMap<&str, &ResolvedRef> =
        refs.iter().map(|r| (r.occurrence.as_str(), r)).collect();
    let cites_by_occ: BTreeMap<&str, &ResolvedCitation> = citations
        .iter()
        .map(|c| (c.occurrence.as_str(), c))
        .collect();

    // Search and plain fallback snippets use the labels the reader actually sees.
    // Match by source span to leave identical-looking inline code untouched.
    let sep = if zh { "、" } else { ", " };
    let mut labels = BTreeMap::new();
    for r in refs {
        labels.insert(
            &r.span,
            r.items
                .iter()
                .map(|i| i.label.as_str())
                .collect::<Vec<_>>()
                .join(sep),
        );
    }
    for c in citations {
        labels.insert(&c.span, c.text.clone());
    }
    let text = ReaderText(labels);

    // Map each section -> (part_id, chapter_id) and collect bibliography node info.
    let mut section_parents: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut chapter_part: BTreeMap<String, String> = BTreeMap::new();
    for part in &book.parts {
        for chapter in &part.chapters {
            chapter_part.insert(chapter.id.clone(), part.id.clone());
            for section in &chapter.sections {
                section_parents.insert(section.id.clone(), (part.id.clone(), chapter.id.clone()));
            }
        }
    }

    let mut bib_nodes: BTreeMap<String, (String, String)> = BTreeMap::new(); // key -> (href, text)
    for bib in bibliographies {
        for entry in &bib.entries {
            bib_nodes.entry(entry.key.clone()).or_insert_with(|| {
                (
                    format!("{}#{}", bib.target_href, entry.anchor),
                    entry.text.clone(),
                )
            });
        }
    }

    // Build nodes deterministically sorted by id.
    let mut nodes: Vec<GraphNode> = Vec::with_capacity(symbols.len() + bib_nodes.len());
    for sym in symbols.values() {
        let (part, chapter, section) = match sym.kind.as_str() {
            "part" => (Some(sym.id.clone()), None, None),
            "chapter" => (
                chapter_part.get(&sym.id).cloned(),
                Some(sym.id.clone()),
                None,
            ),
            "section" => {
                let (p, c) = section_parents
                    .get(&sym.id)
                    .map(|(p, c)| (Some(p.clone()), Some(c.clone())))
                    .unwrap_or((None, None));
                (p, c, Some(sym.id.clone()))
            }
            _ => {
                let (p, c) = sym
                    .section
                    .as_deref()
                    .and_then(|sec| section_parents.get(sec))
                    .map(|(p, c)| (Some(p.clone()), Some(c.clone())))
                    .unwrap_or((None, None));
                (p, c, sym.section.clone())
            }
        };
        nodes.push(GraphNode {
            id: sym.id.clone(),
            kind: sym.kind.clone(),
            title: sym.title.clone(),
            number: sym.number.clone(),
            href: sym.href.clone(),
            part,
            chapter,
            section,
        });
    }
    for (key, (href, text)) in &bib_nodes {
        nodes.push(GraphNode {
            id: format!("bib:{key}"),
            kind: "bibliography".into(),
            title: Some(text.clone()),
            number: None,
            href: href.clone(),
            part: None,
            chapter: None,
            section: None,
        });
    }
    nodes.sort_by(|a, b| a.id.cmp(&b.id));

    // Walk book hierarchy to collect edges and searchable text per explicit node ID.
    let mut edge_map: BTreeMap<EdgeKey, Vec<GraphEdgeOccurrence>> = BTreeMap::new();
    let mut text_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut context_by_id: BTreeMap<String, String> = BTreeMap::new();

    for part in &book.parts {
        text_by_id.insert(part.id.clone(), part.title.clone());
        for chapter in &part.chapters {
            text_by_id.insert(chapter.id.clone(), chapter.title.clone());
            push_edge(
                &mut edge_map,
                &part.id,
                &chapter.id,
                "contains",
                GraphEdgeOccurrence {
                    source_id: part.id.clone(),
                    span: SourceSpan::new("book.toml", 0, 0),
                    snippet: Some(chapter.title.clone()),
                },
            );
            for section in &chapter.sections {
                let owner = if section.is_intro() {
                    &chapter.id
                } else {
                    push_edge(
                        &mut edge_map,
                        &chapter.id,
                        &section.id,
                        "contains",
                        GraphEdgeOccurrence {
                            source_id: chapter.id.clone(),
                            span: section
                                .heading_span
                                .clone()
                                .unwrap_or_else(|| SourceSpan::new("book.toml", 0, 0)),
                            snippet: Some(section.title.clone()),
                        },
                    );
                    &section.id
                };
                let sec_label = match symbols.get(&section.id).and_then(|s| s.number.as_deref()) {
                    Some(num) => format!("{num} {}", section.title),
                    None => section.title.clone(),
                };
                let mut ref_ordinal = 0usize;
                let mut cite_ordinal = 0usize;
                let mut walker = GraphWalker {
                    text: &text,
                    section_id: &section.id,
                    section_label: &sec_label,
                    config,
                    zh,
                    symbols,
                    bib_nodes: &bib_nodes,
                    refs_by_occ: &refs_by_occ,
                    cites_by_occ: &cites_by_occ,
                    ref_ordinal: &mut ref_ordinal,
                    cite_ordinal: &mut cite_ordinal,
                    edge_map: &mut edge_map,
                    text_by_id: &mut text_by_id,
                    context_by_id: &mut context_by_id,
                    env_stack: Vec::new(),
                    current_heading: None,
                };
                walker.walk_blocks(&section.blocks, owner);

                let sec_text = text.blocks(&section.blocks);
                if section.is_intro() {
                    text_by_id.insert(chapter.id.clone(), format!("{} {sec_text}", chapter.title));
                } else {
                    text_by_id.insert(section.id.clone(), sec_text);
                }
            }
        }
    }

    for (key, (_, text)) in &bib_nodes {
        text_by_id.insert(format!("bib:{key}"), text.clone());
    }

    let mut edges: Vec<GraphEdge> = Vec::with_capacity(edge_map.len());
    for ((from, to, kind), mut occurrences) in edge_map {
        occurrences.sort_by(|a, b| {
            (
                &a.source_id,
                &a.span.source,
                &a.span.cell,
                a.span.start,
                a.span.end,
            )
                .cmp(&(
                    &b.source_id,
                    &b.span.source,
                    &b.span.cell,
                    b.span.start,
                    b.span.end,
                ))
        });
        let count = occurrences.len();
        edges.push(GraphEdge {
            from,
            to,
            kind,
            count,
            occurrences,
        });
    }
    edges.sort_by(|a, b| (&a.from, &a.to, &a.kind).cmp(&(&b.from, &b.to, &b.kind)));

    // Tarjan SCC on explicit depends_on edges (including self-loops) -> W0601 warnings.
    let diagnostics = detect_depends_on_cycles(&edges, symbols);

    let graph = Graph {
        schema_version: 1,
        max_local_nodes: config.graph.max_local_nodes,
        truncated: false,
        nodes: nodes.clone(),
        edges,
    };

    // Build deterministic offline search index (sorted by id, same order as graph.nodes).
    let mut items = Vec::with_capacity(nodes.len());
    for node in &nodes {
        let context = context_by_id.get(&node.id).cloned();
        let raw_text = text_by_id
            .get(&node.id)
            .cloned()
            .or_else(|| node.title.clone())
            .unwrap_or_default();
        let cleaned = normalize_whitespace(&raw_text);
        let preview = truncate_chars(&cleaned, 240);
        let searchable = match &context {
            Some(ctx) if !ctx.is_empty() => format!("{ctx} {cleaned}"),
            _ => cleaned,
        };
        let text = truncate_chars(&searchable, 2000);
        items.push(SearchItem {
            id: node.id.clone(),
            kind: node.kind.clone(),
            kind_label: kind_display_label(&node.kind, config, zh).to_owned(),
            title: node.title.clone(),
            number: node.number.clone(),
            href: node.href.clone(),
            part: node.part.clone(),
            chapter: node.chapter.clone(),
            section: node.section.clone(),
            context,
            preview,
            text,
        });
    }
    let search = SearchIndex {
        schema_version: 1,
        items,
    };

    (graph, search, diagnostics)
}

struct GraphWalker<'a> {
    text: &'a ReaderText<'a>,
    section_id: &'a str,
    section_label: &'a str,
    config: &'a Config,
    zh: bool,
    symbols: &'a BTreeMap<String, Symbol>,
    bib_nodes: &'a BTreeMap<String, (String, String)>,
    refs_by_occ: &'a BTreeMap<&'a str, &'a ResolvedRef>,
    cites_by_occ: &'a BTreeMap<&'a str, &'a ResolvedCitation>,
    ref_ordinal: &'a mut usize,
    cite_ordinal: &'a mut usize,
    edge_map: &'a mut BTreeMap<EdgeKey, Vec<GraphEdgeOccurrence>>,
    text_by_id: &'a mut BTreeMap<String, String>,
    context_by_id: &'a mut BTreeMap<String, String>,
    env_stack: Vec<String>,
    current_heading: Option<String>,
}

impl GraphWalker<'_> {
    fn current_context(&self) -> String {
        if let Some(parent_env) = self.env_stack.last() {
            format!("{parent_env} · {}", self.section_label)
        } else if let Some(h) = &self.current_heading {
            format!("{h} · {}", self.section_label)
        } else {
            self.section_label.to_owned()
        }
    }

    fn format_env_label(&self, env: &str, meta: &Meta) -> String {
        let mut parts: Vec<String> = vec![self.config.env_display_label(env, self.zh).to_owned()];
        if let Some(num) = meta
            .id
            .as_deref()
            .and_then(|id| self.symbols.get(id))
            .and_then(|s| s.number.as_deref())
        {
            parts.push(num.to_owned());
        }
        if let Some(title) = &meta.title
            && !title.trim().is_empty()
        {
            parts.push(title.trim().to_owned());
        }
        parts.join(" ")
    }

    fn walk_blocks(&mut self, blocks: &[BlockIr], owner: &str) {
        for block in blocks {
            if let BlockKind::Heading { level, children } = &block.value
                && *level >= 2
            {
                let heading_text = normalize_whitespace(&self.text.inlines(children));
                if !heading_text.is_empty() {
                    self.current_heading = Some(heading_text);
                }
            }
            let block_owner: &str = if let Some(id) = &block.meta.id {
                push_edge(
                    self.edge_map,
                    owner,
                    id,
                    "contains",
                    GraphEdgeOccurrence {
                        source_id: owner.to_owned(),
                        span: block.meta.span.clone(),
                        snippet: block.meta.title.clone(),
                    },
                );
                let plain = self.text.block(block);
                self.text_by_id.insert(id.clone(), plain);
                if !matches!(block.value, BlockKind::Heading { level: 1, .. }) {
                    let ctx = if matches!(block.value, BlockKind::Heading { .. }) {
                        self.section_label.to_owned()
                    } else {
                        self.current_context()
                    };
                    self.context_by_id.insert(id.clone(), ctx);
                }
                id.as_str()
            } else {
                owner
            };

            let block_snippet = block
                .meta
                .title
                .as_deref()
                .filter(|t| !t.trim().is_empty())
                .map(|t| truncate_chars(&normalize_whitespace(t), 140))
                .or_else(|| {
                    let s = normalize_whitespace(&self.text.block(block));
                    (!s.is_empty()).then(|| truncate_chars(&s, 140))
                });

            self.record_relations(
                block_owner,
                &block.meta.relations,
                &block.meta.span,
                block_snippet.as_deref(),
            );

            match &block.value {
                BlockKind::Paragraph { children } | BlockKind::Heading { children, .. } => {
                    let snip =
                        truncate_chars(&normalize_whitespace(&self.text.inlines(children)), 140);
                    self.walk_inlines(
                        children,
                        block_owner,
                        (!snip.is_empty()).then_some(snip.as_str()),
                    );
                }
                BlockKind::Table {
                    caption,
                    header,
                    rows,
                    ..
                } => {
                    let cap_snip =
                        truncate_chars(&normalize_whitespace(&self.text.inlines(caption)), 140);
                    self.walk_inlines(
                        caption,
                        block_owner,
                        (!cap_snip.is_empty()).then_some(cap_snip.as_str()),
                    );
                    for cell in header {
                        let s =
                            truncate_chars(&normalize_whitespace(&self.text.inlines(cell)), 140);
                        self.walk_inlines(cell, block_owner, (!s.is_empty()).then_some(s.as_str()));
                    }
                    for row in rows {
                        for cell in row {
                            let s = truncate_chars(
                                &normalize_whitespace(&self.text.inlines(cell)),
                                140,
                            );
                            self.walk_inlines(
                                cell,
                                block_owner,
                                (!s.is_empty()).then_some(s.as_str()),
                            );
                        }
                    }
                }
                BlockKind::Figure { caption, .. } => {
                    let snip =
                        truncate_chars(&normalize_whitespace(&self.text.inlines(caption)), 140);
                    self.walk_inlines(
                        caption,
                        block_owner,
                        (!snip.is_empty()).then_some(snip.as_str()),
                    );
                }
                BlockKind::FigureGroup {
                    caption, figures, ..
                } => {
                    let snip =
                        truncate_chars(&normalize_whitespace(&self.text.inlines(caption)), 140);
                    self.walk_inlines(
                        caption,
                        block_owner,
                        (!snip.is_empty()).then_some(snip.as_str()),
                    );
                    for fig in figures {
                        let fig_owner = if let Some(fid) = &fig.meta.id {
                            push_edge(
                                self.edge_map,
                                block_owner,
                                fid,
                                "contains",
                                GraphEdgeOccurrence {
                                    source_id: block_owner.to_owned(),
                                    span: fig.meta.span.clone(),
                                    snippet: fig.meta.title.clone(),
                                },
                            );
                            let txt = normalize_whitespace(&self.text.inlines(&fig.caption));
                            self.text_by_id.insert(
                                fid.clone(),
                                if txt.is_empty() { fig.alt.clone() } else { txt },
                            );
                            self.context_by_id
                                .insert(fid.clone(), self.current_context());
                            fid.as_str()
                        } else {
                            block_owner
                        };
                        let fig_snip = truncate_chars(
                            &normalize_whitespace(&self.text.inlines(&fig.caption)),
                            140,
                        );
                        self.record_relations(
                            fig_owner,
                            &fig.meta.relations,
                            &fig.meta.span,
                            (!fig_snip.is_empty()).then_some(fig_snip.as_str()),
                        );
                        self.walk_inlines(
                            &fig.caption,
                            fig_owner,
                            (!fig_snip.is_empty()).then_some(fig_snip.as_str()),
                        );
                    }
                }
                BlockKind::Environment { env, body, .. } => {
                    let label = self.format_env_label(env, &block.meta);
                    self.env_stack.push(label);
                    self.walk_blocks(body, block_owner);
                    self.env_stack.pop();
                }
                BlockKind::List { items, .. } => {
                    for item in items {
                        self.walk_blocks(item, block_owner);
                    }
                }
                BlockKind::Quote { children } | BlockKind::Footnote { children, .. } => {
                    self.walk_blocks(children, block_owner);
                }
                BlockKind::Callout {
                    title, children, ..
                } => {
                    let title_snip =
                        truncate_chars(&normalize_whitespace(&self.text.inlines(title)), 140);
                    self.walk_inlines(
                        title,
                        block_owner,
                        (!title_snip.is_empty()).then_some(title_snip.as_str()),
                    );
                    self.walk_blocks(children, block_owner);
                }
                BlockKind::Tabs { items, .. } => {
                    for tab in items {
                        let title_snip = truncate_chars(
                            &normalize_whitespace(&self.text.inlines(&tab.title)),
                            140,
                        );
                        self.walk_inlines(
                            &tab.title,
                            block_owner,
                            (!title_snip.is_empty()).then_some(title_snip.as_str()),
                        );
                        self.walk_blocks(&tab.children, block_owner);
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

    fn record_relations(
        &mut self,
        owner: &str,
        relations: &[Relation],
        span: &SourceSpan,
        snippet: Option<&str>,
    ) {
        for rel in relations {
            if !self.symbols.contains_key(&rel.target) {
                continue;
            }
            let Some(edge_kind) = normalize_relation_kind(&rel.kind) else {
                continue;
            };
            let (from, to) = if edge_kind == "related_to" {
                if owner <= rel.target.as_str() {
                    (owner, rel.target.as_str())
                } else {
                    (rel.target.as_str(), owner)
                }
            } else {
                (owner, rel.target.as_str())
            };
            push_edge(
                self.edge_map,
                from,
                to,
                edge_kind,
                GraphEdgeOccurrence {
                    source_id: owner.to_owned(),
                    span: span.clone(),
                    snippet: snippet.map(str::to_owned),
                },
            );
        }
    }

    fn walk_inlines(&mut self, inlines: &[Inline], owner: &str, snippet: Option<&str>) {
        for inline in inlines {
            match &inline.value {
                InlineKind::Reference { .. } => {
                    let occ = format!("{}:ref:{}", self.section_id, *self.ref_ordinal);
                    *self.ref_ordinal += 1;
                    if let Some(resolved) = self.refs_by_occ.get(occ.as_str()) {
                        for item in &resolved.items {
                            if self.symbols.contains_key(&item.target) {
                                push_edge(
                                    self.edge_map,
                                    owner,
                                    &item.target,
                                    "references",
                                    GraphEdgeOccurrence {
                                        source_id: owner.to_owned(),
                                        span: resolved.span.clone(),
                                        snippet: snippet.map(str::to_owned),
                                    },
                                );
                            }
                        }
                    }
                }
                InlineKind::Citation { .. } => {
                    let occ = format!("{}:cite:{}", self.section_id, *self.cite_ordinal);
                    *self.cite_ordinal += 1;
                    if let Some(resolved) = self.cites_by_occ.get(occ.as_str()) {
                        for item in &resolved.items {
                            if self.bib_nodes.contains_key(&item.key) {
                                let target = format!("bib:{}", item.key);
                                push_edge(
                                    self.edge_map,
                                    owner,
                                    &target,
                                    "cites",
                                    GraphEdgeOccurrence {
                                        source_id: owner.to_owned(),
                                        span: resolved.span.clone(),
                                        snippet: snippet.map(str::to_owned),
                                    },
                                );
                            }
                        }
                    }
                }
                InlineKind::Emphasis { children }
                | InlineKind::Strong { children }
                | InlineKind::Strike { children }
                | InlineKind::Link { children, .. }
                | InlineKind::Image { children, .. } => {
                    self.walk_inlines(children, owner, snippet);
                }
                InlineKind::Text { .. }
                | InlineKind::Markup { .. }
                | InlineKind::Code { .. }
                | InlineKind::Math { .. }
                | InlineKind::FootnoteRef { .. }
                | InlineKind::TaskMarker { .. }
                | InlineKind::SoftBreak
                | InlineKind::HardBreak => {}
            }
        }
    }
}

fn push_edge(
    map: &mut BTreeMap<EdgeKey, Vec<GraphEdgeOccurrence>>,
    from: &str,
    to: &str,
    kind: &str,
    occ: GraphEdgeOccurrence,
) {
    map.entry((from.to_owned(), to.to_owned(), kind.to_owned()))
        .or_default()
        .push(occ);
}

fn normalize_relation_kind(attr_key: &str) -> Option<&'static str> {
    match attr_key {
        "depends_on" | "depends-on" => Some("depends_on"),
        "related_to" | "related-to" => Some("related_to"),
        "derives_from" | "derives-from" => Some("derives_from"),
        "generalizes" => Some("generalizes"),
        "specializes" => Some("specializes"),
        "illustrates" => Some("illustrates"),
        "contradicts" => Some("contradicts"),
        "of" | "proves" => Some("proves"),
        _ => None,
    }
}

/// Iterative Tarjan SCC over explicit `depends_on` edges (self-loops included).
fn detect_depends_on_cycles(
    edges: &[GraphEdge],
    symbols: &BTreeMap<String, Symbol>,
) -> Vec<Diagnostic> {
    let mut node_set: BTreeSet<&str> = BTreeSet::new();
    let mut adj_names: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut edge_spans: BTreeMap<(&str, &str), SourceSpan> = BTreeMap::new();

    for e in edges {
        if e.kind != "depends_on" {
            continue;
        }
        node_set.insert(e.from.as_str());
        node_set.insert(e.to.as_str());
        adj_names
            .entry(e.from.as_str())
            .or_default()
            .insert(e.to.as_str());
        if let Some(first) = e.occurrences.first() {
            edge_spans
                .entry((e.from.as_str(), e.to.as_str()))
                .or_insert_with(|| first.span.clone());
        }
    }
    if node_set.is_empty() {
        return Vec::new();
    }

    let nodes: Vec<&str> = node_set.into_iter().collect();
    let id_to_idx: BTreeMap<&str, usize> =
        nodes.iter().enumerate().map(|(i, &id)| (id, i)).collect();
    let n = nodes.len();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (from, targets) in &adj_names {
        let u = id_to_idx[from];
        for to in targets {
            adj[u].push(id_to_idx[to]);
        }
    }

    let mut index = 0usize;
    let mut indices: Vec<Option<usize>> = vec![None; n];
    let mut lowlink: Vec<usize> = vec![0; n];
    let mut on_stack: Vec<bool> = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut sccs: Vec<Vec<usize>> = Vec::new();

    // Iterative DFS call stack: (node, next_edge_idx)
    let mut call_stack: Vec<(usize, usize)> = Vec::new();

    for start in 0..n {
        if indices[start].is_some() {
            continue;
        }
        indices[start] = Some(index);
        lowlink[start] = index;
        index += 1;
        stack.push(start);
        on_stack[start] = true;
        call_stack.push((start, 0));

        while let Some((v, ei)) = call_stack.last_mut() {
            let v = *v;
            if *ei < adj[v].len() {
                let w = adj[v][*ei];
                *ei += 1;
                if indices[w].is_none() {
                    indices[w] = Some(index);
                    lowlink[w] = index;
                    index += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    call_stack.push((w, 0));
                } else if on_stack[w] {
                    lowlink[v] = lowlink[v].min(indices[w].unwrap_or(usize::MAX));
                }
            } else {
                call_stack.pop();
                if let Some(&(parent, _)) = call_stack.last() {
                    lowlink[parent] = lowlink[parent].min(lowlink[v]);
                }
                if Some(lowlink[v]) == indices[v] {
                    let mut comp = Vec::new();
                    while let Some(w) = stack.pop() {
                        on_stack[w] = false;
                        comp.push(w);
                        if w == v {
                            break;
                        }
                    }
                    sccs.push(comp);
                }
            }
        }
    }

    let mut cyclic_sccs: Vec<Vec<&str>> = Vec::new();
    for comp in sccs {
        let is_cycle = comp.len() > 1 || (comp.len() == 1 && adj[comp[0]].contains(&comp[0]));
        if is_cycle {
            let mut names: Vec<&str> = comp.into_iter().map(|i| nodes[i]).collect();
            names.sort();
            cyclic_sccs.push(names);
        }
    }
    cyclic_sccs.sort();

    let mut diagnostics = Vec::with_capacity(cyclic_sccs.len());
    for members in cyclic_sccs {
        let member_set: BTreeSet<&str> = members.iter().copied().collect();
        let mut spans: Vec<SourceSpan> = Vec::new();
        for &from in &members {
            if let Some(targets) = adj_names.get(from) {
                for &to in targets {
                    if member_set.contains(to)
                        && let Some(sp) = edge_spans.get(&(from, to))
                    {
                        spans.push(sp.clone());
                    }
                }
            }
        }
        let primary = spans.first().cloned().or_else(|| {
            members
                .first()
                .and_then(|id| symbols.get(*id)?.span.clone())
        });
        let mut diag = Diagnostic::warning(
            "W0601",
            tr!(
                format,
                "检测到显式 depends_on 依赖环：{}",
                "Explicit depends_on cycle detected ({})",
                "明示的な depends_on に循環があります（{}）",
                members.join(" <-> ")
            ),
            primary,
        );
        for extra in spans.into_iter().skip(1).take(16) {
            diag.related.push(extra);
        }
        diagnostics.push(diag);
    }
    diagnostics
}

/// Return a breadth-first neighborhood up to `depth` hops in either direction.
/// The `max_nodes` budget includes the focus. Check [`Graph::truncated`] for overflow.
///
/// Traverse from `focus` across allowed edge kinds, omitting containment unless
/// `include_contains` is set. `node_kinds` filters results after traversal, so the
/// limit counts visited nodes even if the filter later hides them.
///
/// # Errors
/// Returns `E0002` for a depth outside `1..=3` or zero capacity, and `E0201` if
/// `focus` is absent from `graph`.
///
/// # Example
///
/// Query a 1-hop neighborhood and backlinks in a [`Graph`].
///
/// ```
/// use texel_compiler::{query_backlinks, query_local_graph};
/// use texel_core::{Graph, GraphEdge, GraphNode};
///
/// let graph = Graph {
///     schema_version: 1,
///     max_local_nodes: 300,
///     nodes: vec![
///         GraphNode {
///             id: "ch-intro".into(),
///             kind: "chapter".into(),
///             title: Some("Intro".into()),
///             number: Some("1".into()),
///             href: "ch-intro".into(),
///             part: None,
///             chapter: Some("ch-intro".into()),
///             section: None,
///         },
///         GraphNode {
///             id: "sec-intro".into(),
///             kind: "section".into(),
///             title: Some("Basics".into()),
///             number: Some("1.1".into()),
///             href: "ch-intro#sec-intro".into(),
///             part: None,
///             chapter: Some("ch-intro".into()),
///             section: Some("sec-intro".into()),
///         },
///     ],
///     edges: vec![GraphEdge {
///         from: "ch-intro".into(),
///         to: "sec-intro".into(),
///         kind: "contains".into(),
///         count: 1,
///         occurrences: Vec::new(),
///     }],
///     truncated: false,
/// };
/// let local = query_local_graph(&graph, "sec-intro", 1, 10, None, None, true).unwrap();
/// assert!(local.nodes.iter().any(|n| n.id == "ch-intro"));
/// let links = query_backlinks(&local, "sec-intro", true).unwrap();
/// assert!(links.iter().any(|b| b.from == "ch-intro" && b.kind == "contains"));
/// assert_eq!(query_backlinks(&local, "missing", false).unwrap_err().code, "E0201");
/// ```
pub fn query_local_graph(
    graph: &Graph,
    focus: &str,
    depth: usize,
    max_nodes: usize,
    node_kinds: Option<&BTreeSet<String>>,
    edge_kinds: Option<&BTreeSet<String>>,
    include_contains: bool,
) -> DiagResult<Graph> {
    if !(1..=3).contains(&depth) {
        return Err(Box::new(Diagnostic::error(
            "E0002",
            tr!(
                format,
                "局部图谱深度 depth 必须位于 1..=3（收到 {depth}）",
                "Local graph depth must be 1 to 3 (received {depth})",
                "局所グラフの depth は 1～3 にしてください（指定値 {depth}）"
            ),
            None,
        )));
    }
    if max_nodes == 0 {
        return Err(Box::new(Diagnostic::error(
            "E0002",
            tr!(
                "局部图谱 max_nodes 必须大于 0",
                "Local graph max_nodes must be positive",
                "局所グラフの max_nodes は 0 より大きくしてください"
            ),
            None,
        )));
    }
    let nodes_by_id: BTreeMap<&str, &GraphNode> =
        graph.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    if !nodes_by_id.contains_key(focus) {
        return Err(Box::new(Diagnostic::error(
            "E0201",
            tr!(
                format,
                "图谱中不存在节点 ID：{focus}",
                "Graph node ID not found ({focus})",
                "グラフにノード ID {focus} がありません"
            ),
            None,
        )));
    }

    let edge_allowed = |e: &GraphEdge| -> bool {
        if !include_contains && e.kind == "contains" {
            return false;
        }
        if let Some(ek) = edge_kinds {
            return ek.contains(&e.kind);
        }
        true
    };

    // Build deterministic bidirectional adjacency list over eligible edges.
    let mut neighbors: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for e in &graph.edges {
        if !edge_allowed(e) {
            continue;
        }
        neighbors
            .entry(e.from.as_str())
            .or_default()
            .insert(e.to.as_str());
        neighbors
            .entry(e.to.as_str())
            .or_default()
            .insert(e.from.as_str());
    }

    let mut visited: BTreeSet<&str> = BTreeSet::new();
    let mut queue: VecDeque<(&str, usize)> = VecDeque::new();
    visited.insert(focus);
    queue.push_back((focus, 0));
    let mut truncated = false;

    while let Some((curr, dist)) = queue.pop_front() {
        if dist >= depth {
            continue;
        }
        if let Some(adj) = neighbors.get(curr) {
            for &peer in adj {
                if visited.contains(peer) {
                    continue;
                }
                if visited.len() >= max_nodes {
                    truncated = true;
                    continue;
                }
                visited.insert(peer);
                queue.push_back((peer, dist + 1));
            }
        }
    }

    let selected_nodes: Vec<GraphNode> = visited
        .iter()
        .filter_map(|id| nodes_by_id.get(id).copied())
        .filter(|n| {
            node_kinds
                .map(|kinds| kinds.contains(&n.kind))
                .unwrap_or(true)
        })
        .cloned()
        .collect();
    let selected_ids: BTreeSet<&str> = selected_nodes.iter().map(|n| n.id.as_str()).collect();
    let selected_edges: Vec<GraphEdge> = graph
        .edges
        .iter()
        .filter(|e| {
            edge_allowed(e)
                && selected_ids.contains(e.from.as_str())
                && selected_ids.contains(e.to.as_str())
        })
        .cloned()
        .collect();

    Ok(Graph {
        schema_version: graph.schema_version,
        max_local_nodes: max_nodes,
        truncated,
        nodes: selected_nodes,
        edges: selected_edges,
    })
}

/// Return sorted incoming links for `target`, excluding self-edges.
/// Set `include_contains` to include incoming containment edges. An existing
/// node with no matching edges yields an empty list.
///
/// # Errors
/// Returns `E0201` when `target` is absent from `graph`.
pub fn query_backlinks(
    graph: &Graph,
    target: &str,
    include_contains: bool,
) -> DiagResult<Vec<Backlink>> {
    if !graph.nodes.iter().any(|n| n.id == target) {
        return Err(Box::new(Diagnostic::error(
            "E0201",
            tr!(
                format,
                "图谱中不存在节点 ID：{target}",
                "Graph node ID not found ({target})",
                "グラフにノード ID {target} がありません"
            ),
            None,
        )));
    }
    let map = all_backlinks_by_target(graph, include_contains);
    Ok(map.get(target).cloned().unwrap_or_default())
}

/// Build incoming backlink index for all nodes in the graph, deterministically sorted.
/// Self-edges are skipped, `related_to` contributes in both directions and
/// `include_contains` controls structural links. Targets with no entries are omitted.
pub fn all_backlinks_by_target(
    graph: &Graph,
    include_contains: bool,
) -> BTreeMap<String, Vec<Backlink>> {
    let nodes_by_id: BTreeMap<&str, &GraphNode> =
        graph.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut out: BTreeMap<String, Vec<Backlink>> = BTreeMap::new();

    for edge in &graph.edges {
        if !include_contains && edge.kind == "contains" {
            continue;
        }
        if edge.from == edge.to {
            continue;
        }
        if let Some(src) = nodes_by_id.get(edge.from.as_str()) {
            out.entry(edge.to.clone()).or_default().push(Backlink {
                target: edge.to.clone(),
                from: src.id.clone(),
                from_kind: src.kind.clone(),
                from_title: src.title.clone(),
                from_number: src.number.clone(),
                from_href: src.href.clone(),
                kind: edge.kind.clone(),
                count: edge.count,
                occurrences: edge.occurrences.clone(),
            });
        }
        // Undirected `related_to` is canonicalized lexicographically, so index both directions.
        if edge.kind == "related_to"
            && let Some(other) = nodes_by_id.get(edge.to.as_str())
        {
            out.entry(edge.from.clone()).or_default().push(Backlink {
                target: edge.from.clone(),
                from: other.id.clone(),
                from_kind: other.kind.clone(),
                from_title: other.title.clone(),
                from_number: other.number.clone(),
                from_href: other.href.clone(),
                kind: edge.kind.clone(),
                count: edge.count,
                occurrences: edge.occurrences.clone(),
            });
        }
    }

    for list in out.values_mut() {
        list.sort_by(|a, b| (&a.from, &a.kind).cmp(&(&b.from, &b.kind)));
    }
    out
}

fn kind_display_label<'a>(kind: &'a str, config: &'a Config, zh: bool) -> &'a str {
    match kind {
        "part" => {
            if zh {
                "部分"
            } else {
                "Part"
            }
        }
        "chapter" => {
            if zh {
                "章"
            } else {
                "Chapter"
            }
        }
        "section" | "heading" => {
            if zh {
                "节"
            } else {
                "Section"
            }
        }
        "equation" => {
            if zh {
                "公式"
            } else {
                "Equation"
            }
        }
        "figure" | "figure-group" => {
            if zh {
                "图"
            } else {
                "Figure"
            }
        }
        "table" => {
            if zh {
                "表"
            } else {
                "Table"
            }
        }
        "bibliography" => {
            if zh {
                "参考文献"
            } else {
                "Bibliography"
            }
        }
        other => config.env_display_label(other, zh),
    }
}

struct ReaderText<'a>(BTreeMap<&'a SourceSpan, String>);
impl ReaderText<'_> {
    fn inlines(&self, items: &[Inline]) -> String {
        inline_text_with_labels(items, &self.0)
    }
    fn blocks(&self, blocks: &[BlockIr]) -> String {
        let mut parts = Vec::new();
        for b in blocks {
            let s = self.block(b);
            if !s.trim().is_empty() {
                parts.push(s);
            }
        }
        parts.join(" ")
    }

    fn block(&self, block: &BlockIr) -> String {
        match &block.value {
            BlockKind::Paragraph { children } | BlockKind::Heading { children, .. } => {
                self.inlines(children)
            }
            BlockKind::Environment { body, .. } => {
                let mut buf = String::new();
                if let Some(t) = &block.meta.title {
                    buf.push_str(t);
                    buf.push(' ');
                }
                buf.push_str(&self.blocks(body));
                buf
            }
            BlockKind::Equation { tex, .. } => tex.trim().to_owned(),
            BlockKind::Figure { alt, caption, .. } => {
                let cap = self.inlines(caption);
                if cap.trim().is_empty() {
                    alt.clone()
                } else {
                    cap
                }
            }
            BlockKind::FigureGroup {
                caption, figures, ..
            } => {
                let mut parts = vec![self.inlines(caption)];
                for f in figures {
                    let c = self.inlines(&f.caption);
                    parts.push(if c.trim().is_empty() {
                        f.alt.clone()
                    } else {
                        c
                    });
                }
                parts.join(" ")
            }
            BlockKind::Table {
                caption,
                header,
                rows,
                ..
            } => {
                let mut parts = vec![self.inlines(caption)];
                for c in header {
                    parts.push(self.inlines(c));
                }
                for r in rows {
                    for c in r {
                        parts.push(self.inlines(c));
                    }
                }
                parts.join(" ")
            }
            BlockKind::Code { text, .. } | BlockKind::Output { text, .. } => text.clone(),
            BlockKind::List { items, .. } => items
                .iter()
                .map(|i| self.blocks(i))
                .collect::<Vec<_>>()
                .join(" "),
            BlockKind::Quote { children } | BlockKind::Footnote { children, .. } => {
                self.blocks(children)
            }
            BlockKind::Callout {
                title, children, ..
            } => {
                let mut parts = Vec::new();
                let t = self.inlines(title);
                if !t.is_empty() {
                    parts.push(t);
                }
                let body = self.blocks(children);
                if !body.is_empty() {
                    parts.push(body);
                }
                parts.join(" ")
            }
            BlockKind::Tabs { items, .. } => {
                let mut parts = Vec::new();
                for tab in items {
                    let t = self.inlines(&tab.title);
                    if !t.is_empty() {
                        parts.push(t);
                    }
                    let body = self.blocks(&tab.children);
                    if !body.is_empty() {
                        parts.push(body);
                    }
                }
                parts.join(" ")
            }
            BlockKind::Bibliography | BlockKind::ThematicBreak => String::new(),
        }
    }
}
fn normalize_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
}
