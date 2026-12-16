//! Render a resolved publication as HTML with [`HtmlBackend`].
//!
//! The compiler supplies numbering, graph data and root-relative links.
//! [`relative_href`] converts those links for the current page. Static MathJax
//! embeds formulas as SVG for offline reading.

mod assets;
mod highlight;
mod publication;

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use texel_core::tr;
use texel_core::*;

const CSP_SELF: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:; connect-src 'none'";
const CSP_MATH_CDN: &str = "default-src 'self'; script-src 'self' https://cdn.jsdelivr.net; style-src 'self' 'unsafe-inline' https://cdn.jsdelivr.net; font-src 'self' https://cdn.jsdelivr.net; img-src 'self' data:; connect-src 'none'";

/// Stateless [`OutputBackend`] for HTML pages, previews and reader assets.
/// Pass `&HtmlBackend` to the compiler, which supplies the resolved work and
/// publishes the resulting files. Dynamic math and static KaTeX use CDN assets.
pub struct HtmlBackend;

impl OutputBackend for HtmlBackend {
    fn previews(&self, c: &Config, b: &ResolvedBook, at_root: bool) -> PreviewIndex {
        let refs = b.refs.iter().map(|x| (x.occurrence.as_str(), x)).collect();
        let cites = b
            .citations
            .iter()
            .map(|x| (x.occurrence.as_str(), x))
            .collect();
        let bibs = b
            .bibliographies
            .iter()
            .filter_map(|x| Some((x.inline_section.as_deref()?, x)))
            .collect();
        build_previews_map(
            c,
            b,
            &refs,
            &cites,
            &build_backlinks_map(&b.graph),
            &bibs,
            c.project.language.starts_with("zh"),
            at_root,
        )
    }
    fn landing(
        &self,
        c: &Config,
        w: &[Publication],
        g: &Graph,
        s: &SearchIndex,
    ) -> DiagResult<Vec<Artifact>> {
        publication::landing(c, w, g, s)
    }
    fn render(&self, resolved: &ResolvedBook, config: &Config) -> DiagResult<Vec<Artifact>> {
        let out = self.render_incremental(resolved, config, &BTreeMap::new(), &BTreeMap::new())?;
        Ok(out.artifacts)
    }

    fn render_incremental(
        &self,
        resolved: &ResolvedBook,
        config: &Config,
        prev_hashes: &BTreeMap<String, String>,
        cached_bytes: &BTreeMap<String, Vec<u8>>,
    ) -> DiagResult<IncrementalRenderOutput> {
        let book = &resolved.book;
        if book.parts.is_empty() && config.publication.is_none() {
            return Err(Box::new(Diagnostic::error(
                "E0002",
                tr!(
                    "BookIr 缺少 Part",
                    "Missing part in BookIr",
                    "BookIr に部がありません"
                ),
                None,
            )));
        }

        let refs_by_occ: BTreeMap<&str, &ResolvedRef> = resolved
            .refs
            .iter()
            .map(|r| (r.occurrence.as_str(), r))
            .collect();
        let cites_by_occ: BTreeMap<&str, &ResolvedCitation> = resolved
            .citations
            .iter()
            .map(|c| (c.occurrence.as_str(), c))
            .collect();
        let inline_bibs: BTreeMap<&str, &BibliographyOutput> = resolved
            .bibliographies
            .iter()
            .filter_map(|b| b.inline_section.as_deref().map(|sec| (sec, b)))
            .collect();

        let mut flat_sections: Vec<(&PartIr, &ChapterIr, &SectionIr)> = Vec::new();
        for part in &book.parts {
            if config.chapter_page(&part.id) {
                continue;
            }
            for chapter in &part.chapters {
                for section in &chapter.sections {
                    flat_sections.push((part, chapter, section));
                }
            }
        }

        let zh = config
            .project
            .language
            .to_ascii_lowercase()
            .starts_with("zh");

        let backlinks_by_target = build_backlinks_map(&resolved.graph);
        let global_render_hash = compute_global_render_hash(config, resolved);

        let mut artifacts = assets::static_assets(resolved.uses_bundled_csl);
        let graph_json = serde_json::to_string(&resolved.graph).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0003",
                tr!(
                    "序列化图谱数据失败",
                    "Cannot serialize graph data",
                    "グラフデータをシリアライズできません"
                ),
                None,
            ))
        })?;
        let search_json = serde_json::to_string(&resolved.search).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0003",
                tr!(
                    "序列化搜索索引失败",
                    "Cannot serialize the search index",
                    "検索インデックスをシリアライズできません"
                ),
                None,
            ))
        })?;
        let macros_json = serde_json::to_string(&config.math.macros).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0003",
                tr!(
                    "序列化数学宏失败",
                    "Cannot serialize math macros",
                    "数式マクロをシリアライズできません"
                ),
                None,
            ))
        })?;
        let page_math = MathPageMeta {
            font: config.math.font,
            icon: config
                .publication
                .as_ref()
                .and_then(|m| m.appearance.favicon.as_deref()),
            renderer: &config.math.renderer,
            mode: config.math.mode,
            strict: config.math.strict,
            macros_json: &macros_json,
        };
        let mut previews = build_previews_map(
            config,
            resolved,
            &refs_by_occ,
            &cites_by_occ,
            &backlinks_by_target,
            &inline_bibs,
            zh,
            config
                .publication
                .as_ref()
                .is_some_and(|m| m.is_single_page()),
        );
        if let Some(m) = &config.publication {
            previews.by_span.extend(m.backlink_html.iter().cloned());
            previews.by_id.extend(m.preview_html.clone())
        }
        let previews_json = serde_json::to_string(&previews.by_id).map_err(|_| {
            Box::new(Diagnostic::error(
                "E0003",
                tr!(
                    "序列化悬浮预览数据失败",
                    "Cannot serialize hover preview data",
                    "ホバープレビューのデータをシリアライズできません"
                ),
                None,
            ))
        })?;
        artifacts.push(Artifact {
            path: "assets/graph-data.js".into(),
            bytes: js_global_bytes("TEXEL_GRAPH", &graph_json),
        });
        let mut search_and_previews = js_global_bytes("TEXEL_SEARCH", &search_json);
        if let Some(m) = &config.publication {
            search_and_previews.extend(js_global_bytes(
                "TEXEL_EXTERNAL",
                &serde_json::json!(m.preview_items).to_string(),
            ))
        }
        search_and_previews.extend_from_slice(&js_global_bytes("TEXEL_PREVIEWS", &previews_json));
        artifacts.push(Artifact {
            path: "assets/search-data.js".into(),
            bytes: search_and_previews,
        });
        let article = config
            .publication
            .as_ref()
            .is_some_and(|m| m.is_single_page());
        if !article {
            artifacts.push(Artifact {
                path: "index.html".into(),
                bytes: render_index(config, resolved, &page_math, zh).into_bytes(),
            });
            if config
                .publication
                .as_ref()
                .is_some_and(|m| m.prefix.is_empty() && m.has_tags)
            {
                artifacts.push(Artifact {
                    path: "tags.html".into(),
                    bytes: render_book_tags_page(config, resolved, &page_math, zh).into_bytes(),
                });
            }
        }
        let site_member = config
            .publication
            .as_ref()
            .is_some_and(|m| !m.prefix.is_empty());
        artifacts.push(Artifact {
            path: "graph.html".into(),
            bytes: render_graph_page(config, &page_math, site_member, zh).into_bytes(),
        });

        let flat_chapters: Vec<(&PartIr, &ChapterIr)> = book
            .parts
            .iter()
            .filter(|_| !article)
            .flat_map(|part| {
                part.chapters
                    .iter()
                    .filter(|_| config.chapter_page(&part.id))
                    .map(move |chapter| (part, chapter))
            })
            .collect();
        let chapter_neighbors: BTreeMap<&str, (Option<&ChapterIr>, Option<&ChapterIr>)> =
            flat_chapters
                .iter()
                .enumerate()
                .map(|(idx, (_, ch))| {
                    let prev = idx.checked_sub(1).map(|i| flat_chapters[i].1);
                    let next = flat_chapters.get(idx + 1).map(|(_, c)| *c);
                    (ch.id.as_str(), (prev, next))
                })
                .collect();

        let mut page_hashes = BTreeMap::new();
        let mut reused_pages = 0usize;
        let mut rendered_pages = 0usize;
        for part in &book.parts {
            if article {
                continue;
            }
            if config.publication.is_none() || part.id != BODY_PART {
                artifacts.push(Artifact {
                    path: format!("parts/{}.html", part.id),
                    bytes: render_part_toc(config, resolved, part, &page_math, zh).into_bytes(),
                });
            }
            for chapter in &part.chapters {
                let path = format!("chapters/{}.html", chapter.id);
                let chapter_layout = config.chapter_page(&part.id);
                let (prev_ch, next_ch) = chapter_neighbors
                    .get(chapter.id.as_str())
                    .copied()
                    .unwrap_or((None, None));
                if chapter_layout {
                    let sections: Vec<_> = chapter
                        .sections
                        .iter()
                        .map(|s| {
                            compute_section_render_hash(
                                &global_render_hash,
                                part,
                                chapter,
                                s,
                                None,
                                None,
                                resolved,
                                inline_bibs.get(s.id.as_str()).copied(),
                                &backlinks_by_target,
                                &previews,
                            )
                        })
                        .collect();
                    let hash = sha256_str(
                        serde_json::json!([
                            global_render_hash,
                            part.id,
                            part.title,
                            chapter.id,
                            chapter.title,
                            resolved.numbers.get(&format!("part:{}", part.id)),
                            resolved.numbers.get(&format!("ch:{}", chapter.id)),
                            prev_ch.map(|c| (&c.id, &c.title)),
                            next_ch.map(|c| (&c.id, &c.title)),
                            sections,
                            resolved
                                .bibliographies
                                .iter()
                                .any(|b| b.inline_section.is_none()
                                    && b.chapter_id.as_ref() == Some(&chapter.id))
                        ])
                        .to_string()
                        .as_bytes(),
                    );
                    let hit = prev_hashes.get(&path) == Some(&hash);
                    page_hashes.insert(path.clone(), hash);
                    if hit && let Some(bytes) = cached_bytes.get(&path) {
                        reused_pages += 1;
                        artifacts.push(Artifact {
                            path,
                            bytes: bytes.clone(),
                        });
                        continue;
                    }
                    rendered_pages += 1;
                }
                let html = render_chapter(
                    config,
                    resolved,
                    part,
                    chapter,
                    prev_ch,
                    next_ch,
                    &page_math,
                    zh,
                    |w| {
                        if !chapter_layout {
                            return;
                        }
                        w.raw("<article>\n");
                        for section in &chapter.sections {
                            let number = resolved.numbers.get(&format!("sec:{}", section.id));
                            w.raw("<section data-section-id=\"");
                            w.attr_val(&section.id);
                            if section.is_intro() {
                                w.raw("\" id=\"");
                                w.attr_val(&section.id);
                                w.raw("\">\n");
                            } else {
                                w.raw("\">\n<h2 id=\"");
                                w.attr_val(&section.id);
                                w.raw("\">");
                                if let Some(num) = number {
                                    w.raw("<span class=\"tx-heading-num\">");
                                    w.text(num);
                                    w.raw("</span>");
                                }
                                w.text(&section.title);
                                w.raw("</h2>\n");
                            }
                            let mut ctx = RenderCtx {
                                config,
                                section_id: &section.id,
                                section_number: number.map(String::as_str),
                                page_path: &path,
                                numbers: &resolved.numbers,
                                refs_by_occ: &refs_by_occ,
                                cites_by_occ: &cites_by_occ,
                                backlinks_by_target: &backlinks_by_target,
                                inline_bib: inline_bibs.get(section.id.as_str()).copied(),
                                precompiled_math: &resolved.precompiled_math,
                                ref_ordinal: 0,
                                cite_ordinal: 0,
                                zh,
                                preview_mode: false,
                            };
                            for block in &section.blocks {
                                render_block(w, block, &mut ctx);
                            }
                            w.raw("</section>\n");
                        }
                        w.raw("</article>\n");
                        let owners: Vec<&str> = std::iter::once(chapter.id.as_str())
                            .chain(chapter.sections.iter().map(|s| s.id.as_str()))
                            .collect();
                        render_page_backlinks(
                            w,
                            config,
                            resolved,
                            &owners,
                            &chapter.id,
                            &path,
                            &backlinks_by_target,
                            &previews,
                            zh,
                        );
                    },
                );
                artifacts.push(Artifact {
                    path,
                    bytes: html.into_bytes(),
                });
            }
        }

        for (idx, &(part, chapter, section)) in flat_sections.iter().enumerate() {
            let prev = idx.checked_sub(1).map(|i| flat_sections[i].2);
            let next = flat_sections.get(idx + 1).map(|t| t.2);
            let page_path = config.section_page_path(&part.id, &chapter.id, &section.id);
            let inline_bib = inline_bibs.get(section.id.as_str()).copied();
            let page_hash = compute_section_render_hash(
                &global_render_hash,
                part,
                chapter,
                section,
                prev,
                next,
                resolved,
                inline_bib,
                &backlinks_by_target,
                &previews,
            );
            page_hashes.insert(page_path.clone(), page_hash.clone());

            let bytes = if prev_hashes.get(&page_path).map(String::as_str)
                == Some(page_hash.as_str())
                && let Some(cached) = cached_bytes.get(&page_path)
            {
                reused_pages += 1;
                cached.clone()
            } else {
                rendered_pages += 1;
                render_section(
                    config,
                    resolved,
                    &refs_by_occ,
                    &cites_by_occ,
                    &backlinks_by_target,
                    &previews,
                    inline_bib,
                    part,
                    chapter,
                    section,
                    &page_path,
                    prev,
                    next,
                    zh,
                )
                .into_bytes()
            };

            artifacts.push(Artifact {
                path: page_path,
                bytes,
            });
        }

        // Emit standalone bibliography pages for scopes without explicit `::: bibliography`.
        for bib in &resolved.bibliographies {
            if bib.inline_section.is_none() {
                artifacts.push(Artifact {
                    path: bib.target_href.clone(),
                    bytes: render_bibliography_page(
                        config,
                        resolved,
                        bib,
                        &backlinks_by_target,
                        &page_math,
                        zh,
                    )
                    .into_bytes(),
                });
            }
        }

        artifacts.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(IncrementalRenderOutput {
            artifacts,
            page_hashes,
            reused_pages,
            rendered_pages,
        })
    }
}

fn sha256_str(input: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(input);
    let digest = h.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn compute_global_render_hash(config: &Config, resolved: &ResolvedBook) -> String {
    let mut pre_hasher = Sha256::new();
    for (k, v) in &resolved.precompiled_math {
        pre_hasher.update(k.as_bytes());
        pre_hasher.update([0u8]);
        pre_hasher.update(v.as_bytes());
        pre_hasher.update([0u8]);
    }
    let precompiled_digest: String = pre_hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let book_outline: Vec<_> = resolved
        .book
        .parts
        .iter()
        .map(|p| {
            let p_num = resolved.numbers.get(&format!("part:{}", p.id));
            let chs: Vec<_> = p
                .chapters
                .iter()
                .map(|c| {
                    let c_num = resolved.numbers.get(&format!("ch:{}", c.id));
                    let secs: Vec<_> = c
                        .sections
                        .iter()
                        .map(|s| {
                            let s_num = resolved.numbers.get(&format!("sec:{}", s.id));
                            let href = resolved.symbols.get(&s.id).map(|sym| sym.href.as_str());
                            (&s.id, &s.title, s.is_intro(), s_num, href)
                        })
                        .collect();
                    (&c.id, &c.title, c_num, &c.tags, secs)
                })
                .collect();
            (&p.id, &p.title, p_num, chs)
        })
        .collect();
    let has_book_refs = resolved
        .bibliographies
        .iter()
        .any(|b| b.inline_section.is_none() && b.target_href == "references.html");
    let payload = serde_json::json!({
        "schema": 15,
        "publication": &config.publication,
        "title": &config.project.title,
        "language": &config.project.language,
        "renderer": &config.math.renderer,
        "math_font":config.math.font,
        "math_mode": config.math.mode.as_str(),
        "precompiled_math": precompiled_digest,
        "strict": config.math.strict,
        "macros": &config.math.macros,
        "theme": &config.theme.name,
        "table_style": config.table.style.as_str(),
        "environments": &config.environments,
        "uses_bundled_csl": resolved.uses_bundled_csl,
        "book_outline": book_outline,
        "has_book_refs": has_book_refs,
    });
    sha256_str(payload.to_string().as_bytes())
}

#[allow(clippy::too_many_arguments)]
fn compute_section_render_hash(
    global_hash: &str,
    part: &PartIr,
    chapter: &ChapterIr,
    section: &SectionIr,
    prev: Option<&SectionIr>,
    next: Option<&SectionIr>,
    resolved: &ResolvedBook,
    inline_bib: Option<&BibliographyOutput>,
    backlinks_by_target: &BTreeMap<String, Vec<Backlink>>,
    previews: &PreviewIndex,
) -> String {
    let p_num = resolved.numbers.get(&format!("part:{}", part.id));
    let c_num = resolved.numbers.get(&format!("ch:{}", chapter.id));
    let s_num = resolved.numbers.get(&format!("sec:{}", section.id));
    let sec_prefix = format!("{}:", section.id);
    let sec_numbers: BTreeMap<&str, &str> = resolved
        .numbers
        .iter()
        .filter(|(k, _)| k.starts_with(&sec_prefix))
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let sec_refs: Vec<&ResolvedRef> = resolved
        .refs
        .iter()
        .filter(|r| r.section == section.id)
        .collect();
    let sec_cites: Vec<&ResolvedCitation> = resolved
        .citations
        .iter()
        .filter(|c| c.section == section.id)
        .collect();
    let mut bl_targets: Vec<&str> = vec![section.id.as_str()];
    for sym in resolved.symbols.values() {
        if sym.section.as_deref() == Some(section.id.as_str()) && sym.id != section.id {
            bl_targets.push(sym.id.as_str());
        }
    }
    bl_targets.sort();
    bl_targets.dedup();
    let sec_backlinks: Vec<&Backlink> = bl_targets
        .into_iter()
        .filter_map(|t| backlinks_by_target.get(t))
        .flatten()
        .collect();
    // Byte offsets locate the preview but are never printed. Moving the same
    // paragraph in another chapter should not invalidate this page.
    let cards: Vec<_> = sec_backlinks
        .iter()
        .map(|bl| {
            (
                &bl.target,
                &bl.from,
                &bl.from_title,
                &bl.from_number,
                &bl.from_href,
                &bl.kind,
                bl.occurrences
                    .first()
                    .map(|occ| (&occ.span.source, &occ.span.cell, &occ.snippet)),
                resolve_backlink_html(bl, previews),
            )
        })
        .collect();

    let payload = serde_json::json!({
        "global": global_hash,
        "part": (&part.id, &part.title, p_num),
        "chapter": (&chapter.id, &chapter.title, c_num, &chapter.tags),
        "section_num": s_num,
        "prev": prev.map(|s| (&s.id, &s.title)),
        "next": next.map(|s| (&s.id, &s.title)),
        "section": section,
        "numbers": sec_numbers,
        "refs": sec_refs,
        "cites": sec_cites,
        "inline_bib": inline_bib,
        "backlinks": cards,
    });
    sha256_str(payload.to_string().as_bytes())
}

fn sidebar_href(from_page: &str, target_root_href: &str) -> String {
    if target_root_href == from_page && !target_root_href.contains('#') {
        from_page
            .rsplit('/')
            .next()
            .unwrap_or(from_page)
            .to_string()
    } else {
        relative_href(from_page, target_root_href)
    }
}

#[allow(clippy::too_many_arguments)]
fn write_book_sidebar(
    w: &mut HtmlWriter,
    config: &Config,
    resolved: &ResolvedBook,
    page_path: &str,
    active_part: Option<&str>,
    active_chapter: Option<&str>,
    active_section: Option<&str>,
    zh: bool,
) {
    let ja = config.project.language.starts_with("ja");
    let nav_label = if zh {
        "书籍目录"
    } else if ja {
        "書籍目次"
    } else {
        "Book Navigation"
    };
    let resize_label = if zh {
        "调整目录宽度"
    } else if ja {
        "サイドバー幅を調整"
    } else {
        "Resize sidebar"
    };
    w.raw("<aside class=\"tx-book-sidebar\" id=\"tx-book-sidebar\" aria-label=\"");
    w.attr_val(nav_label);
    w.raw("\">\n<div class=\"tx-sidebar-inner\">\n<div class=\"tx-sidebar-head\"><a class=\"tx-sidebar-book-title");
    if page_path == "index.html" {
        w.raw(" is-active");
    }
    w.raw("\" href=\"");
    w.attr_val(&sidebar_href(page_path, "index.html"));
    w.raw("\"");
    if page_path == "index.html" {
        w.raw(" aria-current=\"page\"");
    }
    w.raw(">");
    w.text(&config.project.title);
    w.raw("</a></div>\n<ol class=\"tx-sidebar-tree\">\n");

    let references = resolved
        .bibliographies
        .iter()
        .any(|b| b.inline_section.is_none() && b.target_href == "references.html");
    let write_refs = |w: &mut HtmlWriter| {
        if references {
            let active = page_path == "references.html";
            w.raw("<li class=\"tx-sidebar-item\"><a class=\"tx-sidebar-link");
            if active {
                w.raw(" is-active");
            }
            w.raw("\" href=\"");
            w.attr_val(&sidebar_href(page_path, "references.html"));
            w.raw("\"");
            if active {
                w.raw(" aria-current=\"page\"");
            }
            w.raw(">");
            w.text(if zh || ja {
                "参考文献"
            } else {
                "References"
            });
            w.raw("</a></li>\n");
        }
    };

    let mut back_matter = false;
    for part in &resolved.book.parts {
        if config.publication.is_some() && part.id == BACK_PART {
            back_matter = true;
            write_refs(w);
            for chapter in &part.chapters {
                if let Some(section) = chapter.sections.first() {
                    let target = format!("pages/{}.html", section.id);
                    let active = active_section == Some(section.id.as_str());
                    w.raw("<li class=\"tx-sidebar-item\"><a class=\"tx-sidebar-link");
                    if active {
                        w.raw(" is-active");
                    }
                    w.raw("\" href=\"");
                    w.attr_val(&sidebar_href(page_path, &target));
                    w.raw("\"");
                    if active {
                        w.raw(" aria-current=\"page\"");
                    }
                    w.raw(">");
                    write_chapter_heading(
                        w,
                        resolved
                            .numbers
                            .get(&format!("ch:{}", chapter.id))
                            .map(String::as_str),
                        &chapter.title,
                        zh,
                    );
                    w.raw("</a></li>\n");
                }
            }
            continue;
        }
        let flat = config.publication.is_some() && part.id == BODY_PART;
        if !flat {
            let p_num = resolved.numbers.get(&format!("part:{}", part.id));
            let target = format!("parts/{}.html", part.id);
            let active = active_part == Some(part.id.as_str())
                && active_chapter.is_none()
                && active_section.is_none();
            w.raw("<li class=\"tx-sidebar-part\"><a class=\"tx-sidebar-part-link");
            if active {
                w.raw(" is-active");
            }
            w.raw("\" href=\"");
            w.attr_val(&sidebar_href(page_path, &target));
            w.raw("\"");
            if active {
                w.raw(" aria-current=\"page\"");
            }
            w.raw(">");
            write_part_heading(w, p_num.map(String::as_str), &part.title, zh);
            w.raw("</a>\n<ol class=\"tx-sidebar-chapters\">\n");
        }
        for chapter in &part.chapters {
            let c_num = resolved.numbers.get(&format!("ch:{}", chapter.id));
            let target = format!("chapters/{}.html", chapter.id);
            let is_active_ch = active_chapter == Some(chapter.id.as_str());
            let ch_current = is_active_ch && active_section.is_none();
            w.raw("<li class=\"tx-sidebar-chapter\"><a class=\"tx-sidebar-link");
            if ch_current {
                w.raw(" is-active");
            }
            w.raw("\" href=\"");
            w.attr_val(&sidebar_href(page_path, &target));
            w.raw("\"");
            if ch_current {
                w.raw(" aria-current=\"page\"");
            }
            w.raw(">");
            write_chapter_heading(w, c_num.map(String::as_str), &chapter.title, zh);
            w.raw("</a>");
            if is_active_ch {
                let visible_secs: Vec<_> = chapter
                    .sections
                    .iter()
                    .filter(|s| !s.is_intro())
                    .filter_map(|s| resolved.symbols.get(&s.id).map(|sym| (s, sym)))
                    .collect();
                let ch_bib = resolved.bibliographies.iter().find(|b| {
                    b.inline_section.is_none()
                        && b.chapter_id.as_deref() == Some(chapter.id.as_str())
                });
                if !visible_secs.is_empty() || ch_bib.is_some() {
                    w.raw("\n<ol class=\"tx-sidebar-sections\">\n");
                    for (section, sym) in visible_secs {
                        let sec_active = active_section == Some(section.id.as_str());
                        w.raw("<li><a class=\"tx-sidebar-sec-link");
                        if sec_active {
                            w.raw(" is-active");
                        }
                        w.raw("\" href=\"");
                        w.attr_val(&sidebar_href(page_path, &sym.href));
                        w.raw("\"");
                        if sec_active {
                            w.raw(" aria-current=\"page\"");
                        }
                        w.raw(">");
                        if let Some(num) = &sym.number {
                            w.raw("<span class=\"tx-sidebar-num\">");
                            w.text(num);
                            w.raw("</span>");
                        }
                        w.text(&section.title);
                        w.raw("</a></li>\n");
                    }
                    if let Some(bib) = ch_bib {
                        w.raw("<li><a class=\"tx-sidebar-sec-link\" href=\"");
                        w.attr_val(&sidebar_href(page_path, &bib.target_href));
                        w.raw("\">");
                        w.text(if zh {
                            "本章参考文献"
                        } else if ja {
                            "章末参考文献"
                        } else {
                            "Chapter References"
                        });
                        w.raw("</a></li>\n");
                    }
                    w.raw("</ol>\n");
                }
            }
            w.raw("</li>\n");
        }
        if !flat {
            w.raw("</ol>\n</li>\n");
        }
    }
    if !back_matter {
        write_refs(w);
    }
    w.raw("</ol>\n<div class=\"tx-sidebar-foot\">");
    if let Some(m) = &config.publication
        && let Some(tags_href) =
            publication::tags_page_href_for_work(m, if page_path.contains('/') { 1 } else { 0 })
    {
        let tags_active = m.prefix.is_empty() && page_path == "tags.html";
        w.raw("<a class=\"tx-sidebar-link");
        if tags_active {
            w.raw(" is-active");
        }
        w.raw("\" href=\"");
        w.attr_val(&tags_href);
        w.raw("\"");
        if tags_active {
            w.raw(" aria-current=\"page\"");
        }
        w.raw(">");
        w.text(if zh {
            "标签"
        } else if ja {
            "タグ"
        } else {
            "Tags"
        });
        w.raw("</a>");
    }
    w.raw("<a class=\"tx-sidebar-link\" href=\"");
    w.attr_val(&sidebar_href(page_path, "graph.html"));
    w.raw("\">");
    w.text(if zh {
        "知识图谱"
    } else if ja {
        "ナレッジグラフ"
    } else {
        "Knowledge Graph"
    });
    w.raw("</a></div>\n</div>\n<div class=\"tx-sidebar-resizer\" role=\"separator\" aria-orientation=\"vertical\" aria-label=\"");
    w.attr_val(resize_label);
    w.raw("\" tabindex=\"0\"></div>\n</aside>\n<div class=\"tx-sidebar-backdrop\" hidden></div>\n");
}

fn write_sidebar_toggle_button(w: &mut HtmlWriter, lang: &str) {
    let label = if lang.starts_with("zh") {
        "切换目录侧栏"
    } else if lang.starts_with("ja") {
        "目次サイドバーを切り替え"
    } else {
        "Toggle table of contents"
    };
    w.raw("<button type=\"button\" class=\"tx-sidebar-toggle\" aria-controls=\"tx-book-sidebar\" aria-expanded=\"true\" aria-label=\"");
    w.attr_val(label);
    w.raw("\"><svg width=\"18\" height=\"18\" viewBox=\"0 0 18 18\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M2.5 4.5h13M2.5 9h13M2.5 13.5h13\"/></svg></button>");
}

fn render_index(
    config: &Config,
    resolved: &ResolvedBook,
    page_math: &MathPageMeta<'_>,
    zh: bool,
) -> String {
    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &config.project.language,
        &config.project.title,
        "assets",
        ".",
        Some(*page_math),
        false,
        "tx-shell-book",
    );
    if let Some(meta) = &config.publication
        && !meta.prefix.is_empty()
    {
        let site_page = format!("{}index.html", meta.prefix);
        publication::write_site_topbar(
            &mut w, config, meta, &site_page, ".", "assets/", None, true, zh,
        );
        w.raw("<div class=\"tx-book-shell\">\n");
    } else {
        w.raw("<header class=\"tx-topbar tx-book-topbar\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-topbar-left\">");
        write_sidebar_toggle_button(&mut w, &config.project.language);
        w.raw("<span class=\"tx-breadcrumb\">");
        publication::home(&mut w, config, ".");
        w.text(&config.project.title);
        w.raw("</span></span>");
        write_nav_tools(&mut w, ".", None, zh);
        w.raw("</nav><div class=\"tx-reading-progress\" aria-hidden=\"true\"></div></header>\n<div class=\"tx-book-shell\">\n");
    }
    write_book_sidebar(&mut w, config, resolved, "index.html", None, None, None, zh);
    w.raw("<div class=\"tx-book-content\">\n<main class=\"tx-book-main\">\n<h1>");
    w.text(&config.project.title);
    w.raw("</h1>");
    if let Some(m) = &config.publication {
        publication::details(&mut w, m, &config.project.language);
    }
    w.raw("\n<nav class=\"tx-toc\" aria-label=\"Table of Contents\">\n<ul>\n");
    let references = resolved
        .bibliographies
        .iter()
        .any(|b| b.inline_section.is_none() && b.target_href == "references.html");
    let write_bib = |w: &mut HtmlWriter| {
        if references {
            w.raw("<li><a href=\"references.html\">");
            w.text(if zh { "参考文献" } else { "References" });
            w.raw("</a></li>\n");
        }
    };
    let mut back_matter = false;
    for part in &resolved.book.parts {
        if config.publication.is_some() && part.id == BACK_PART {
            back_matter = true;
            write_bib(&mut w);
            for chapter in &part.chapters {
                if let Some(section) = chapter.sections.first() {
                    w.raw("<li><a href=\"pages/");
                    w.attr_val(&section.id);
                    w.raw(".html\">");
                    write_chapter_heading(
                        &mut w,
                        resolved
                            .numbers
                            .get(&format!("ch:{}", chapter.id))
                            .map(String::as_str),
                        &chapter.title,
                        zh,
                    );
                    w.raw("</a></li>\n");
                }
            }
            continue;
        }
        let flat = config.publication.is_some() && part.id == BODY_PART;
        if !flat {
            let p_num = resolved.numbers.get(&format!("part:{}", part.id));
            w.raw("<li><a href=\"parts/");
            w.attr_val(&part.id);
            w.raw(".html\">");
            write_part_heading(&mut w, p_num.map(String::as_str), &part.title, zh);
            w.raw("</a>\n<ul>\n");
        }
        for chapter in &part.chapters {
            let c_num = resolved.numbers.get(&format!("ch:{}", chapter.id));
            w.raw("<li><a href=\"chapters/");
            w.attr_val(&chapter.id);
            w.raw(".html\">");
            write_chapter_heading(&mut w, c_num.map(String::as_str), &chapter.title, zh);
            w.raw("</a>\n<ul>\n");
            write_section_links(&mut w, resolved, chapter, "index.html");
            w.raw("</ul>\n</li>\n");
        }
        if !flat {
            w.raw("</ul>\n</li>\n");
        }
    }
    if !back_matter {
        write_bib(&mut w);
    }
    w.raw("<li><a href=\"graph.html\">");
    w.text(if zh {
        "知识图谱"
    } else {
        "Knowledge Graph"
    });
    w.raw("</a></li>\n</ul>\n</nav>\n</main>\n</div>\n</div>\n");
    publication::close_page(&mut w, config);
    w.finish()
}

fn render_book_tags_page(
    config: &Config,
    resolved: &ResolvedBook,
    page_math: &MathPageMeta<'_>,
    zh: bool,
) -> String {
    let ja = config.project.language.starts_with("ja");
    let heading = if zh {
        "标签"
    } else if ja {
        "タグ"
    } else {
        "Tags"
    };
    let book_label = if zh {
        "书籍"
    } else if ja {
        "書籍"
    } else {
        "Book"
    };
    let chapter_label = if zh {
        "章节"
    } else if ja {
        "章"
    } else {
        "Chapter"
    };
    let title = format!("{heading} — {}", config.project.title);
    let mut by_tag: BTreeMap<String, Vec<(&str, &str, String, String)>> = BTreeMap::new();
    if let Some(m) = &config.publication {
        for tag in &m.tags {
            by_tag.entry(tag.clone()).or_default().push((
                "tx-tag-kind-book",
                book_label,
                "index.html".into(),
                m.title.clone(),
            ));
        }
    }
    for part in &resolved.book.parts {
        if config.publication.is_some() && part.id == BACK_PART {
            continue;
        }
        for chapter in &part.chapters {
            if chapter.tags.is_empty() {
                continue;
            }
            let c_num = resolved
                .numbers
                .get(&format!("ch:{}", chapter.id))
                .map(String::as_str);
            let label = match c_num {
                Some(n) if zh || ja => format!("第 {n} 章 {}", chapter.title),
                Some(n) => format!("Chapter {n} {}", chapter.title),
                None => chapter.title.clone(),
            };
            let href = format!("chapters/{}.html", chapter.id);
            for tag in &chapter.tags {
                by_tag.entry(tag.clone()).or_default().push((
                    "tx-tag-kind-chapter",
                    chapter_label,
                    href.clone(),
                    label.clone(),
                ));
            }
        }
    }

    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &config.project.language,
        &title,
        "assets",
        ".",
        Some(*page_math),
        false,
        "tx-shell-book",
    );
    if let Some(meta) = &config.publication
        && !meta.prefix.is_empty()
    {
        let site_page = format!("{}tags.html", meta.prefix);
        publication::write_site_topbar(
            &mut w, config, meta, &site_page, ".", "assets/", None, true, zh,
        );
        w.raw("<div class=\"tx-book-shell\">\n");
    } else {
        w.raw("<header class=\"tx-topbar tx-book-topbar\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-topbar-left\">");
        write_sidebar_toggle_button(&mut w, &config.project.language);
        w.raw("<span class=\"tx-breadcrumb\">");
        publication::home(&mut w, config, ".");
        w.raw("<a href=\"index.html\">");
        w.text(&config.project.title);
        w.raw("</a> / ");
        w.text(heading);
        w.raw("</span></span>");
        write_nav_tools(&mut w, ".", None, zh);
        w.raw("</nav><div class=\"tx-reading-progress\" aria-hidden=\"true\"></div></header>\n<div class=\"tx-book-shell\">\n");
    }
    write_book_sidebar(&mut w, config, resolved, "tags.html", None, None, None, zh);
    w.raw("<div class=\"tx-book-content\">\n<main class=\"tx-book-main\">\n<h1>");
    w.text(heading);
    w.raw("</h1>\n");
    w.raw("<nav class=\"tx-tag-cloud\" aria-label=\"");
    w.attr_val(heading);
    w.raw("\">");
    for (tag, items) in &by_tag {
        let slug = publication::tag_slug(tag);
        w.raw("<a class=\"tx-tag-pill\" href=\"#");
        w.attr_val(&slug);
        w.raw("\"><span>");
        w.text(tag);
        w.raw("</span><span class=\"tx-tag-count\">");
        w.text(&items.len().to_string());
        w.raw("</span></a>");
    }
    w.raw("</nav>\n");
    for (tag, items) in &by_tag {
        let slug = publication::tag_slug(tag);
        w.raw("<section class=\"tx-tag-section\" id=\"");
        w.attr_val(&slug);
        w.raw("\"><h2>");
        w.text(tag);
        w.raw("</h2><ul class=\"tx-archive-list\">");
        for (kind_cls, kind_label, href, label) in items {
            w.raw("<li class=\"tx-archive-row\"><span class=\"tx-archive-date\"><span class=\"tx-tag-kind ");
            w.raw(kind_cls);
            w.raw("\">");
            w.text(kind_label);
            w.raw("</span></span><div class=\"tx-archive-body\"><a class=\"tx-entry\" href=\"");
            w.attr_val(href);
            w.raw("\">");
            w.text(label);
            w.raw("</a></div></li>");
        }
        w.raw("</ul></section>\n");
    }
    w.raw("</main>\n</div>\n</div>\n");
    publication::close_page(&mut w, config);
    w.finish()
}

fn render_graph_page(
    config: &Config,
    page_math: &MathPageMeta<'_>,
    site_shell: bool,
    zh: bool,
) -> String {
    let heading = if zh {
        "知识图谱"
    } else {
        "Knowledge Graph"
    };
    let title = format!("{heading} — {}", config.project.title);
    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &config.project.language,
        &title,
        "assets",
        ".",
        Some(*page_math),
        true,
        "tx-shell-graph",
    );
    if site_shell && let Some(meta) = &config.publication {
        let site_page = format!("{}graph.html", meta.prefix);
        publication::write_site_topbar(
            &mut w, config, meta, &site_page, ".", "assets/", None, false, zh,
        );
    } else {
        w.raw("<header class=\"tx-topbar\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-topbar-left\"><span class=\"tx-breadcrumb\"><a href=\"index.html\">");
        w.text(&config.project.title);
        w.raw("</a> / ");
        w.text(heading);
        w.raw("</span></span>");
        write_nav_tools(&mut w, ".", None, zh);
        w.raw("</nav><div class=\"tx-reading-progress\" aria-hidden=\"true\"></div></header>\n");
    }
    w.raw("<main class=\"tx-graph-main\">\n<h1>");
    w.text(heading);
    w.raw("</h1>\n<div class=\"tx-graph-toolbar\" role=\"region\" aria-label=\"Graph Controls\">\n<label>");
    w.text(if zh { "视图" } else { "Mode" });
    w.raw("<select id=\"tx-graph-mode\"><option value=\"local\" selected>");
    w.text(if zh { "局部图" } else { "Local" });
    w.raw("</option><option value=\"global\">");
    w.text(if zh { "全局聚类图" } else { "Global" });
    w.raw("</option></select></label>\n<label>");
    w.text(if zh { "中心节点" } else { "Focus" });
    w.raw("<select id=\"tx-graph-focus\"></select></label>\n<label>");
    w.text(if zh { "深度" } else { "Depth" });
    w.raw("<select id=\"tx-graph-depth\"><option value=\"1\">1</option><option value=\"2\" selected>2</option><option value=\"3\">3</option></select></label>\n<label>");
    w.text(if zh { "节点类型" } else { "Kind" });
    w.raw("<select id=\"tx-graph-kind\"><option value=\"all\">");
    w.text(if zh { "全部" } else { "All" });
    w.raw("</option></select></label>\n<label>");
    w.text(if zh { "关系" } else { "Relation" });
    w.raw("<select id=\"tx-graph-relation\"><option value=\"all\">");
    w.text(if zh { "全部" } else { "All" });
    w.raw("</option></select></label>\n<label>");
    w.text(if zh { "部分" } else { "Part" });
    w.raw("<select id=\"tx-graph-part\"><option value=\"all\">");
    w.text(if zh { "全部" } else { "All" });
    w.raw("</option></select></label>\n<label>");
    w.text(if zh { "筛选" } else { "Filter" });
    w.raw("<input id=\"tx-graph-search\" type=\"search\" placeholder=\"");
    w.attr_val(if zh {
        "ID 或标题…"
    } else {
        "ID or title..."
    });
    w.raw("\"></label>\n<label><input id=\"tx-graph-contains\" type=\"checkbox\">");
    w.text(if zh {
        "显示 contains"
    } else {
        "Show contains"
    });
    w.raw("</label>\n<button type=\"button\" id=\"tx-graph-zoom-in\">+</button>\n<button type=\"button\" id=\"tx-graph-zoom-out\">-</button>\n<button type=\"button\" id=\"tx-graph-fit\">");
    w.text(if zh { "适配" } else { "Fit" });
    w.raw("</button>\n</div>\n<div id=\"tx-graph-status\" class=\"tx-graph-status\" aria-live=\"polite\"></div>\n<div class=\"tx-graph-layout\">\n<div id=\"tx-graph-canvas\" role=\"region\" aria-label=\"Knowledge Graph Canvas\"></div>\n<aside class=\"tx-graph-sidebar\">\n<details id=\"tx-graph-settings\" class=\"tx-graph-card tx-graph-settings\">\n<summary>");
    w.text(if zh {
        "布局参数"
    } else {
        "Forces & Display"
    });
    w.raw("</summary>\n<div class=\"tx-graph-controls\">\n<label><span>");
    w.text(if zh { "中心引力" } else { "Center force" });
    w.raw(" <output id=\"tx-graph-center-val\" for=\"tx-graph-center\">1.0</output></span><input id=\"tx-graph-center\" type=\"range\" min=\"0.1\" max=\"2.5\" step=\"0.1\" value=\"1.0\"></label>\n<label><span>");
    w.text(if zh { "节点斥力" } else { "Repel force" });
    w.raw(" <output id=\"tx-graph-repel-val\" for=\"tx-graph-repel\">1.0</output></span><input id=\"tx-graph-repel\" type=\"range\" min=\"0.2\" max=\"3.0\" step=\"0.1\" value=\"1.0\"></label>\n<label><span>");
    w.text(if zh { "连接拉力" } else { "Link force" });
    w.raw(" <output id=\"tx-graph-link-val\" for=\"tx-graph-link\">1.0</output></span><input id=\"tx-graph-link\" type=\"range\" min=\"0.2\" max=\"3.0\" step=\"0.1\" value=\"1.0\"></label>\n<label><span>");
    w.text(if zh { "连接距离" } else { "Link distance" });
    w.raw(" <output id=\"tx-graph-distance-val\" for=\"tx-graph-distance\">100</output></span><input id=\"tx-graph-distance\" type=\"range\" min=\"40\" max=\"240\" step=\"10\" value=\"100\"></label>\n<label class=\"tx-graph-toggle\"><input id=\"tx-graph-arrows\" type=\"checkbox\" checked><span>");
    w.text(if zh { "显示箭头" } else { "Show arrows" });
    w.raw("</span></label>\n<button type=\"button\" id=\"tx-graph-reset\" class=\"tx-graph-reset-btn\">");
    w.text(if zh { "重置布局" } else { "Reset layout" });
    w.raw("</button>\n</div>\n</details>\n<section id=\"tx-graph-preview\" class=\"tx-graph-card\" aria-live=\"polite\"></section>\n<section class=\"tx-graph-card\" aria-label=\"Accessible Node List\">\n<h2>");
    w.text(if zh {
        "节点列表（键盘可访问）"
    } else {
        "Node List (Keyboard Accessible)"
    });
    w.raw("</h2>\n<ul id=\"tx-graph-list\" class=\"tx-graph-node-list\"></ul>\n</section>\n</aside>\n</div>\n</main>\n");
    publication::close_page(&mut w, config);
    w.finish()
}

fn render_part_toc(
    config: &Config,
    resolved: &ResolvedBook,
    part: &PartIr,
    page_math: &MathPageMeta<'_>,
    zh: bool,
) -> String {
    let p_num = resolved.numbers.get(&format!("part:{}", part.id));
    let title = format!("{} — {}", part.title, config.project.title);
    let page_path = format!("parts/{}.html", part.id);
    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &config.project.language,
        &title,
        "../assets",
        "..",
        Some(*page_math),
        false,
        "tx-shell-book",
    );
    if let Some(meta) = &config.publication
        && !meta.prefix.is_empty()
    {
        let site_page = format!("{}{page_path}", meta.prefix);
        publication::write_site_topbar(
            &mut w,
            config,
            meta,
            &site_page,
            "..",
            "../assets/",
            Some(&part.id),
            true,
            zh,
        );
        w.raw("<div class=\"tx-book-shell\">\n");
    } else {
        w.raw("<header class=\"tx-topbar tx-book-topbar\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-topbar-left\">");
        write_sidebar_toggle_button(&mut w, &config.project.language);
        w.raw("<span class=\"tx-breadcrumb\">");
        publication::home(&mut w, config, "..");
        w.raw("<a href=\"../index.html\">");
        w.text(&config.project.title);
        w.raw("</a></span></span>");
        write_nav_tools(&mut w, "..", Some(&part.id), zh);
        w.raw("</nav><div class=\"tx-reading-progress\" aria-hidden=\"true\"></div></header>\n<div class=\"tx-book-shell\">\n");
    }
    write_book_sidebar(
        &mut w,
        config,
        resolved,
        &page_path,
        Some(&part.id),
        None,
        None,
        zh,
    );
    w.raw("<div class=\"tx-book-content\">\n<main class=\"tx-book-main\">\n<h1>");
    write_part_heading(&mut w, p_num.map(String::as_str), &part.title, zh);
    w.raw("</h1>");
    w.raw("\n<nav class=\"tx-toc\" aria-label=\"Part Contents\">\n<ul>\n");
    for chapter in &part.chapters {
        let c_num = resolved.numbers.get(&format!("ch:{}", chapter.id));
        w.raw("<li><a href=\"../chapters/");
        w.attr_val(&chapter.id);
        w.raw(".html\">");
        write_chapter_heading(&mut w, c_num.map(String::as_str), &chapter.title, zh);
        w.raw("</a>\n<ul>\n");
        write_section_links(&mut w, resolved, chapter, &page_path);
        w.raw("</ul>\n</li>\n");
    }
    w.raw("</ul>\n</nav>\n</main>\n</div>\n</div>\n");
    publication::close_page(&mut w, config);
    w.finish()
}

fn write_section_links(
    w: &mut HtmlWriter,
    resolved: &ResolvedBook,
    chapter: &ChapterIr,
    page: &str,
) {
    for section in chapter.sections.iter().filter(|s| !s.is_intro()) {
        if let Some(sym) = resolved.symbols.get(&section.id) {
            w.raw("<li><a href=\"");
            w.attr_val(&relative_href(page, &sym.href));
            w.raw("\">");
            if let Some(num) = &sym.number {
                w.text(num);
                w.raw(" ");
            }
            w.text(&section.title);
            w.raw("</a></li>\n");
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_chapter(
    config: &Config,
    resolved: &ResolvedBook,
    part: &PartIr,
    chapter: &ChapterIr,
    prev_chapter: Option<&ChapterIr>,
    next_chapter: Option<&ChapterIr>,
    page_math: &MathPageMeta<'_>,
    zh: bool,
    body: impl FnOnce(&mut HtmlWriter),
) -> String {
    let p_num = resolved.numbers.get(&format!("part:{}", part.id));
    let c_num = resolved.numbers.get(&format!("ch:{}", chapter.id));
    let title = format!("{} — {}", chapter.title, config.project.title);
    let page_path = format!("chapters/{}.html", chapter.id);
    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &config.project.language,
        &title,
        "../assets",
        "..",
        Some(*page_math),
        false,
        "tx-shell-book",
    );
    if let Some(meta) = &config.publication
        && !meta.prefix.is_empty()
    {
        let site_page = format!("{}{page_path}", meta.prefix);
        publication::write_site_topbar(
            &mut w,
            config,
            meta,
            &site_page,
            "..",
            "../assets/",
            Some(&chapter.id),
            true,
            zh,
        );
        w.raw("<div class=\"tx-book-shell\">\n");
    } else {
        w.raw("<header class=\"tx-topbar tx-book-topbar\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-topbar-left\">");
        write_sidebar_toggle_button(&mut w, &config.project.language);
        w.raw("<span class=\"tx-breadcrumb\">");
        if config.chapter_page(&part.id) {
            publication::home(&mut w, config, "..");
        }
        w.raw("<a href=\"../index.html\">");
        w.text(&config.project.title);
        if config.publication.is_none() || part.id != BODY_PART {
            w.raw("</a> / <a href=\"../parts/");
            w.attr_val(&part.id);
            w.raw(".html\">");
            write_part_heading(&mut w, p_num.map(String::as_str), &part.title, zh);
        }
        w.raw("</a></span></span>");
        write_nav_tools(&mut w, "..", Some(&chapter.id), zh);
        w.raw("</nav><div class=\"tx-reading-progress\" aria-hidden=\"true\"></div></header>\n<div class=\"tx-book-shell\">\n");
    }
    write_book_sidebar(
        &mut w,
        config,
        resolved,
        &page_path,
        Some(&part.id),
        Some(&chapter.id),
        None,
        zh,
    );
    w.raw("<div class=\"tx-book-content\">\n<main class=\"tx-book-main\">\n<h1>");
    write_chapter_heading(&mut w, c_num.map(String::as_str), &chapter.title, zh);
    w.raw("</h1>\n");
    if !chapter.tags.is_empty() {
        let tags_href = config
            .publication
            .as_ref()
            .and_then(|m| publication::tags_page_href_for_work(m, 1));
        publication::render_tag_list(
            &mut w,
            &chapter.tags,
            tags_href.as_deref(),
            Some("tx-chapter-tags"),
        );
        w.raw("\n");
    }
    if !config.chapter_page(&part.id) {
        w.raw("<nav class=\"tx-toc tx-chapter-toc\" aria-label=\"Chapter Contents\">\n<ul>\n");
        write_section_links(&mut w, resolved, chapter, &page_path);
        if let Some(ch_bib) = resolved.bibliographies.iter().find(|b| {
            b.inline_section.is_none() && b.chapter_id.as_deref() == Some(chapter.id.as_str())
        }) {
            let href = relative_href(&page_path, &ch_bib.target_href);
            w.raw("<li><a href=\"");
            w.attr_val(&href);
            w.raw("\">");
            w.text(if zh {
                "本章参考文献"
            } else {
                "Chapter References"
            });
            w.raw("</a></li>\n");
        }
        w.raw("</ul>\n</nav>\n");
    }
    body(&mut w);
    if prev_chapter.is_some() || next_chapter.is_some() {
        w.raw("<nav class=\"tx-pager\" aria-label=\"Chapter Navigation\">\n");
        if let Some(prev) = prev_chapter {
            w.raw("<a class=\"tx-prev\" href=\"");
            w.attr_val(&format!("{}.html", prev.id));
            w.raw("\"><span class=\"tx-pager-arrow\" aria-hidden=\"true\">‹</span><span class=\"tx-pager-label\">");
            w.text(&prev.title);
            w.raw("</span></a>");
        } else {
            w.raw("<span></span>");
        }
        if let Some(next) = next_chapter {
            w.raw("<a class=\"tx-next\" href=\"");
            w.attr_val(&format!("{}.html", next.id));
            w.raw("\"><span class=\"tx-pager-label\">");
            w.text(&next.title);
            w.raw("</span><span class=\"tx-pager-arrow\" aria-hidden=\"true\">›</span></a>");
        }
        w.raw("\n</nav>\n");
    }
    w.raw("</main>\n</div>\n");
    if config.chapter_page(&part.id) {
        let mut ch_outline: Vec<(u8, String, Option<String>, String)> = Vec::new();
        for sec in &chapter.sections {
            if sec.id.starts_with("auto-intro-") {
                continue;
            }
            let s_num = resolved.numbers.get(&format!("sec:{}", sec.id)).cloned();
            ch_outline.push((2, sec.id.clone(), s_num, sec.title.clone()));
            for item in collect_outline(&sec.blocks, &resolved.numbers) {
                if item.level == 3 {
                    ch_outline.push((3, item.anchor, item.number, item.text));
                }
            }
        }
        if ch_outline.len() >= 2 {
            let ja = config.project.language.starts_with("ja");
            let aside_label = if zh {
                "本页目录"
            } else if ja {
                "このページの目次"
            } else {
                "On this page"
            };
            w.raw("<aside class=\"tx-book-aside\" aria-label=\"");
            w.attr_val(aside_label);
            w.raw("\"><nav class=\"tx-outline\"><div class=\"tx-outline-title\">");
            w.text(aside_label);
            w.raw("</div><ul>\n");
            for (lvl, anchor, num, text) in ch_outline {
                w.raw("<li data-level=\"");
                w.raw(&lvl.to_string());
                w.raw("\"><a href=\"#");
                w.attr_val(&anchor);
                w.raw("\">");
                if let Some(n) = num {
                    w.text(&n);
                    w.raw(" ");
                }
                w.text(&text);
                w.raw("</a></li>\n");
            }
            w.raw("</ul></nav></aside>\n");
        }
    }
    w.raw("</div>\n");
    publication::close_page(&mut w, config);
    w.finish()
}

fn render_bibliography_page(
    config: &Config,
    resolved: &ResolvedBook,
    bib: &BibliographyOutput,
    backlinks_by_target: &BTreeMap<String, Vec<Backlink>>,
    page_math: &MathPageMeta<'_>,
    zh: bool,
) -> String {
    let post = config
        .publication
        .as_ref()
        .is_some_and(|m| m.is_single_page());
    let (assets_prefix, root_prefix) = if bib.target_href.contains('/') {
        ("../assets", "..")
    } else {
        ("assets", ".")
    };
    let index_href = relative_href(&bib.target_href, "index.html");
    let heading = if zh { "参考文献" } else { "References" };
    let title = format!("{heading} — {}", config.project.title);
    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &config.project.language,
        &title,
        assets_prefix,
        root_prefix,
        Some(*page_math),
        false,
        if post {
            "tx-shell-post"
        } else {
            "tx-shell-book"
        },
    );
    if let Some(meta) = &config.publication
        && !meta.prefix.is_empty()
    {
        let site_page = format!("{}{}", meta.prefix, bib.target_href);
        let assets_dir = if bib.target_href.contains('/') {
            "../assets/"
        } else {
            "assets/"
        };
        publication::write_site_topbar(
            &mut w,
            config,
            meta,
            &site_page,
            root_prefix,
            assets_dir,
            None,
            !post,
            zh,
        );
    } else {
        w.raw("<header class=\"tx-topbar");
        if !post {
            w.raw(" tx-book-topbar");
        }
        w.raw("\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-topbar-left\">");
        if !post {
            write_sidebar_toggle_button(&mut w, &config.project.language);
        }
        w.raw("<span class=\"tx-breadcrumb\"><a href=\"");
        w.attr_val(&index_href);
        w.raw("\">");
        w.text(&config.project.title);
        w.raw("</a>");
        if let Some(ch_id) = &bib.chapter_id
            && let Some(sym) = resolved.symbols.get(ch_id)
        {
            let ch_href = relative_href(&bib.target_href, &sym.href);
            w.raw(" / <a href=\"");
            w.attr_val(&ch_href);
            w.raw("\">");
            write_chapter_heading(
                &mut w,
                sym.number.as_deref(),
                sym.title.as_deref().unwrap_or(ch_id),
                zh,
            );
            w.raw("</a>");
        }
        w.raw("</span></span>");
        write_nav_tools(&mut w, root_prefix, None, zh);
        w.raw("</nav><div class=\"tx-reading-progress\" aria-hidden=\"true\"></div></header>\n");
    }
    if !post {
        w.raw("<div class=\"tx-book-shell\">\n");
        write_book_sidebar(
            &mut w,
            config,
            resolved,
            &bib.target_href,
            None,
            bib.chapter_id.as_deref(),
            None,
            zh,
        );
        w.raw("<div class=\"tx-book-content\">\n<main class=\"tx-book-main\">\n");
    } else {
        w.raw("<main class=\"tx-post-main tx-post-bib-main\">\n<article class=\"tx-post-card\">\n");
    }
    w.raw("<h1>");
    w.text(heading);
    w.raw("</h1>\n");
    render_bib_list(&mut w, bib, &bib.target_href, backlinks_by_target, zh);
    if !post {
        w.raw("</main>\n</div>\n</div>\n");
    } else {
        w.raw("</article>\n</main>\n");
    }
    publication::close_page(&mut w, config);
    w.finish()
}

fn render_bib_list(
    w: &mut HtmlWriter,
    bib: &BibliographyOutput,
    page_path: &str,
    backlinks_by_target: &BTreeMap<String, Vec<Backlink>>,
    zh: bool,
) {
    w.raw("<ol class=\"tx-bib-list\">\n");
    for entry in &bib.entries {
        w.raw("<li id=\"");
        w.attr_val(&entry.anchor);
        w.raw("\" data-bib-key=\"");
        w.attr_val(&entry.key);
        w.raw("\">");
        w.text(&entry.text);
        let bib_node_id = format!("bib:{}", entry.key);
        if let Some(links) = backlinks_by_target.get(&bib_node_id)
            && !links.is_empty()
        {
            w.raw("<span class=\"tx-bib-backlinks\">(");
            w.text(if zh { "被引用：" } else { "Cited by: " });
            for (idx, bl) in links.iter().enumerate() {
                if idx > 0 {
                    w.text(", ");
                }
                let href = relative_href(page_path, &bl.from_href);
                w.raw("<a href=\"");
                w.attr_val(&href);
                w.raw("\">");
                w.text(bl.from_title.as_deref().unwrap_or(&bl.from));
                w.raw("</a>");
            }
            w.raw(")</span>");
        }
        w.raw("</li>\n");
    }
    w.raw("</ol>\n");
}

#[allow(clippy::too_many_arguments)]
fn render_section(
    config: &Config,
    resolved: &ResolvedBook,
    refs_by_occ: &BTreeMap<&str, &ResolvedRef>,
    cites_by_occ: &BTreeMap<&str, &ResolvedCitation>,
    backlinks_by_target: &BTreeMap<String, Vec<Backlink>>,
    previews: &PreviewIndex,
    inline_bib: Option<&BibliographyOutput>,
    part: &PartIr,
    chapter: &ChapterIr,
    section: &SectionIr,
    page_path: &str,
    prev: Option<&SectionIr>,
    next: Option<&SectionIr>,
    zh: bool,
) -> String {
    let macros_json = serde_json::to_string(&config.math.macros).unwrap_or_else(|_| "{}".into());
    let post = config.publication.as_ref().is_some_and(|m| m.article);
    let about = config.publication.as_ref().is_some_and(|m| m.about);
    let single = post || about;
    let root = if single { "." } else { ".." };
    let title = if about {
        let site_name = config
            .publication
            .as_ref()
            .filter(|m| !m.site_title.is_empty())
            .map_or(config.project.title.as_str(), |m| m.site_title.as_str());
        format!("{} — {site_name}", section.title)
    } else {
        format!("{} — {}", section.title, config.project.title)
    };
    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &config.project.language,
        &title,
        if single { "assets" } else { "../assets" },
        root,
        Some(MathPageMeta {
            font: config.math.font,
            icon: config
                .publication
                .as_ref()
                .and_then(|m| m.appearance.favicon.as_deref()),
            renderer: &config.math.renderer,
            mode: config.math.mode,
            strict: config.math.strict,
            macros_json: &macros_json,
        }),
        false,
        if about {
            "tx-shell-home"
        } else if post {
            "tx-shell-post"
        } else {
            "tx-shell-book"
        },
    );

    let p_num = resolved.numbers.get(&format!("part:{}", part.id));
    let c_num = resolved.numbers.get(&format!("ch:{}", chapter.id));
    let s_num = resolved.numbers.get(&format!("sec:{}", section.id));
    let outline = collect_outline(&section.blocks, &resolved.numbers);

    if let Some(meta) = &config.publication
        && (about || !meta.prefix.is_empty())
    {
        let site_page = if about {
            "about/index.html".to_string()
        } else {
            format!("{}{page_path}", meta.prefix)
        };
        let assets_dir = if single { "assets/" } else { "../assets/" };
        let focus = (!about).then_some(section.id.as_str());
        publication::write_site_topbar(
            &mut w,
            config,
            meta,
            &site_page,
            if about { ".." } else { root },
            assets_dir,
            focus,
            !single,
            zh,
        );
    } else {
        w.raw("<header class=\"tx-topbar");
        if post {
            w.raw(" tx-post-topbar");
        } else {
            w.raw(" tx-book-topbar");
        }
        w.raw("\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-topbar-left\">");
        if !post {
            write_sidebar_toggle_button(&mut w, &config.project.language);
        }
        w.raw("<span class=\"tx-breadcrumb\">");
        publication::home(&mut w, config, root);
        if post {
            w.text(&config.project.title);
        } else {
            w.raw("<a href=\"../index.html\">");
            w.text(&config.project.title);
            w.raw("</a>");
            if config.publication.is_none() || !matches!(part.id.as_str(), BODY_PART | BACK_PART) {
                w.raw(" / <a href=\"../parts/");
                w.attr_val(&part.id);
                w.raw(".html\">");
                write_part_heading(&mut w, p_num.map(String::as_str), &part.title, zh);
                w.raw("</a>");
            }
            w.raw(" / <a href=\"../chapters/");
            w.attr_val(&chapter.id);
            w.raw(".html\">");
            write_chapter_heading(&mut w, c_num.map(String::as_str), &chapter.title, zh);
            w.raw("</a>");
        }
        w.raw("</span></span>");
        write_nav_tools(&mut w, root, Some(&section.id), zh);
        w.raw("</nav><div class=\"tx-reading-progress\" aria-hidden=\"true\"></div></header>\n");
    }

    if about {
        w.raw("<main class=\"tx-home tx-about-page\">\n<article class=\"tx-about-article\" data-section-id=\"");
        w.attr_val(&section.id);
        w.raw("\">\n");
    } else if post {
        w.raw("<main class=\"tx-post-main\">\n<article class=\"tx-post-card\" data-section-id=\"");
        w.attr_val(&section.id);
        w.raw("\">\n");
    } else {
        w.raw("<div class=\"tx-book-shell\">\n");
        write_book_sidebar(
            &mut w,
            config,
            resolved,
            page_path,
            Some(&part.id),
            Some(&chapter.id),
            Some(&section.id),
            zh,
        );
        w.raw("<div class=\"tx-book-content\">\n<main class=\"tx-book-main\">\n<article data-section-id=\"");
        w.attr_val(&section.id);
        w.raw("\">\n");
    }

    let has_h1 = section
        .blocks
        .iter()
        .any(|b| matches!(b.value, BlockKind::Heading { level: 1, .. }));
    if !has_h1 {
        w.raw("<h1>");
        if let Some(num) = s_num {
            w.raw("<span class=\"tx-heading-num\">");
            if config.publication.is_some() && part.id == BACK_PART {
                w.text(if zh { "附录 " } else { "Appendix " });
            }
            w.text(num);
            w.raw("</span>");
        }
        w.text(&section.title);
        w.raw("</h1>\n");
    }

    if post && let Some(m) = &config.publication {
        publication::details(&mut w, m, &config.project.language);
    }
    if post && !outline.is_empty() {
        let ja = config.project.language.starts_with("ja");
        let toc_label = if zh {
            "目录"
        } else if ja {
            "目次"
        } else {
            "On this page"
        };
        w.raw("<details class=\"tx-article-toc\"><summary>");
        w.text(toc_label);
        w.raw("</summary><nav class=\"tx-outline\" aria-label=\"Page Outline\"><ul>\n");
        for item in &outline {
            w.raw("<li data-level=\"");
            w.raw(&item.level.to_string());
            w.raw("\"><a href=\"#");
            w.attr_val(&item.anchor);
            w.raw("\">");
            if let Some(num) = &item.number {
                w.text(num);
                w.raw(" ");
            }
            w.text(&item.text);
            w.raw("</a></li>\n");
        }
        w.raw("</ul></nav></details>\n");
    } else if !single && !outline.is_empty() {
        w.raw("<nav class=\"tx-outline\" aria-label=\"Page Outline\">\n<div class=\"tx-outline-title\">");
        w.text(if zh { "本节目录" } else { "Outline" });
        w.raw("</div>\n<ul>\n");
        for item in &outline {
            w.raw("<li data-level=\"");
            w.raw(&item.level.to_string());
            w.raw("\"><a href=\"#");
            w.attr_val(&item.anchor);
            w.raw("\">");
            if let Some(num) = &item.number {
                w.text(num);
                w.raw(" ");
            }
            w.text(&item.text);
            w.raw("</a></li>\n");
        }
        w.raw("</ul>\n</nav>\n");
    }

    let mut ctx = RenderCtx {
        config,
        section_id: &section.id,
        section_number: s_num.map(String::as_str),
        page_path,
        numbers: &resolved.numbers,
        refs_by_occ,
        cites_by_occ,
        backlinks_by_target,
        inline_bib,
        precompiled_math: &resolved.precompiled_math,
        ref_ordinal: 0,
        cite_ordinal: 0,
        zh,
        preview_mode: false,
    };

    for block in &section.blocks {
        render_block(&mut w, block, &mut ctx);
    }

    if single
        && let Some(bib) = resolved
            .bibliographies
            .iter()
            .find(|b| b.inline_section.is_none())
    {
        w.raw("<a href=\"");
        w.attr_val(&bib.target_href);
        w.raw("\">");
        w.text(if zh { "参考文献" } else { "References" });
        w.raw("</a>");
    }
    render_page_backlinks(
        &mut w,
        config,
        resolved,
        &[section.id.as_str()],
        &section.id,
        page_path,
        backlinks_by_target,
        previews,
        zh,
    );

    if prev.is_some() || next.is_some() {
        w.raw("<nav class=\"tx-pager\" aria-label=\"Section Navigation\">\n");
        if let Some(p) = prev {
            w.raw("<a class=\"tx-prev\" href=\"");
            w.attr_val(&format!("{}.html", p.id));
            w.raw("\"><span class=\"tx-pager-arrow\" aria-hidden=\"true\">‹</span><span class=\"tx-pager-label\">");
            w.text(&p.title);
            w.raw("</span></a>");
        } else {
            w.raw("<span></span>");
        }
        if let Some(n) = next {
            w.raw("<a class=\"tx-next\" href=\"");
            w.attr_val(&format!("{}.html", n.id));
            w.raw("\"><span class=\"tx-pager-label\">");
            w.text(&n.title);
            w.raw("</span><span class=\"tx-pager-arrow\" aria-hidden=\"true\">›</span></a>");
        }
        w.raw("\n</nav>\n");
    }

    if single {
        w.raw("</article>\n</main>\n");
    } else {
        w.raw("</article>\n</main>\n</div>\n</div>\n");
    }
    publication::close_page(&mut w, config);
    w.finish()
}

#[derive(Clone, Copy)]
struct MathPageMeta<'a> {
    font: MathFont,
    icon: Option<&'a str>,
    renderer: &'a str,
    mode: MathMode,
    strict: bool,
    macros_json: &'a str,
}

fn write_nav_tools(w: &mut HtmlWriter, root_prefix: &str, focus: Option<&str>, zh: bool) {
    let graph_href = match (root_prefix, focus) {
        (".", Some(f)) => format!("graph.html?focus={f}"),
        (".", None) => "graph.html".into(),
        (p, Some(f)) => format!("{p}/graph.html?focus={f}"),
        (p, None) => format!("{p}/graph.html"),
    };
    let graph_label = if zh { "知识图谱" } else { "Graph" };
    let search_label = if zh { "搜索" } else { "Search" };
    let font_label = if zh { "切换字体" } else { "Font" };
    let theme_label = if zh { "切换主题" } else { "Theme" };
    w.raw("<span class=\"tx-nav-tools\"><button type=\"button\" class=\"tx-search-trigger\" aria-label=\"");
    w.attr_val(search_label);
    w.raw("\" title=\"");
    w.attr_val(search_label);
    w.raw("\"><svg width=\"14\" height=\"14\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.9\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-3.5-3.5\"/></svg><span class=\"tx-btn-label\">");
    w.text(search_label);
    w.raw("</span><kbd class=\"tx-kbd\" aria-hidden=\"true\">/</kbd></button><a class=\"tx-graph-link\" href=\"");
    w.attr_val(&graph_href);
    w.raw("\" aria-label=\"");
    w.attr_val(graph_label);
    w.raw("\" title=\"");
    w.attr_val(graph_label);
    w.raw("\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"6\" cy=\"6\" r=\"2.5\"/><circle cx=\"18\" cy=\"6\" r=\"2.5\"/><circle cx=\"12\" cy=\"18\" r=\"2.5\"/><path d=\"M8.2 7.2 15.8 7.2M7.3 8.2 10.9 15.7M16.7 8.2 13.1 15.7\"/></svg><span class=\"tx-btn-label\">");
    w.text(if zh { "图谱" } else { "Graph" });
    w.raw("</span></a><button type=\"button\" class=\"tx-font-toggle\" aria-label=\"");
    w.attr_val(font_label);
    w.raw("\" title=\"");
    w.attr_val(font_label);
    w.raw("\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><polyline points=\"4 7 4 4 20 4 20 7\"/><line x1=\"9\" y1=\"20\" x2=\"15\" y2=\"20\"/><line x1=\"12\" y1=\"4\" x2=\"12\" y2=\"20\"/></svg><span class=\"tx-btn-label\">");
    w.text(if zh { "衬线" } else { "Serif" });
    w.raw("</span></button><button type=\"button\" class=\"tx-theme-toggle\" aria-label=\"");
    w.attr_val(theme_label);
    w.raw("\" title=\"");
    w.attr_val(theme_label);
    w.raw("\"><svg class=\"tx-icon-moon\" width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M20.354 15.354A9 9 0 0 1 8.646 3.646 9.003 9.003 0 0 0 12 21a9.003 9.003 0 0 0 8.354-5.646z\"/></svg><svg class=\"tx-icon-sun\" width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41\"/></svg><span class=\"tx-btn-label\">");
    w.text(if zh { "深色" } else { "Dark" });
    w.raw("</span></button></span>");
}

#[allow(clippy::too_many_arguments)]
fn write_head(
    w: &mut HtmlWriter,
    lang: &str,
    title: &str,
    assets_prefix: &str,
    root_prefix: &str,
    math: Option<MathPageMeta<'_>>,
    is_graph_page: bool,
    body_class: &str,
) {
    let needs_math_cdn = math
        .as_ref()
        .is_some_and(|m| m.mode == MathMode::Dynamic || m.renderer == "katex");
    let csp = if needs_math_cdn {
        CSP_MATH_CDN
    } else {
        CSP_SELF
    };
    w.raw("<!doctype html>\n<html lang=\"");
    w.attr_val(lang);
    w.raw("\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta http-equiv=\"Content-Security-Policy\" content=\"");
    w.attr_val(csp);
    w.raw("\">\n<title>");
    w.text(title);
    w.raw("</title>\n");
    if let Some(m) = &math
        && m.renderer == "katex"
    {
        w.raw("<link rel=\"stylesheet\" href=\"");
        w.attr_val(assets::KATEX_CDN_CSS);
        w.raw("\">\n");
    }
    w.raw("<link rel=\"stylesheet\" href=\"");
    w.attr_val(assets_prefix);
    w.raw("/theme.css\">\n<link rel=\"icon\"");
    if math.and_then(|m| m.icon).is_none() {
        w.raw(" type=\"image/svg+xml\"");
    }
    w.raw(" href=\"");
    w.attr_val(assets_prefix);
    w.raw("/");
    w.attr_val(math.and_then(|m| m.icon).unwrap_or("favicon.svg"));
    w.raw("\">\n<script src=\"");
    w.attr_val(assets_prefix);
    w.raw("/theme.js\"></script>\n");
    if let Some(m) = &math
        && m.renderer == "katex"
    {
        if m.mode == MathMode::Dynamic {
            w.raw("<script defer src=\"");
            w.attr_val(assets::KATEX_CDN_JS);
            w.raw("\"></script>\n");
        }
        w.raw("<script defer src=\"");
        w.attr_val(assets::KATEX_CDN_COPY_TEX_JS);
        w.raw("\"></script>\n");
    }
    w.raw("<script defer src=\"");
    w.attr_val(assets_prefix);
    w.raw("/search-data.js\"></script>\n");
    if is_graph_page {
        w.raw("<script defer src=\"");
        w.attr_val(assets_prefix);
        w.raw("/graph-canvas.js\"></script>\n<script defer src=\"");
        w.attr_val(assets_prefix);
        w.raw("/graph-data.js\"></script>\n<script defer src=\"");
        w.attr_val(assets_prefix);
        w.raw("/graph.js\"></script>\n");
    }
    w.raw("<script defer src=\"");
    w.attr_val(assets_prefix);
    w.raw("/texel.js\"></script>\n");
    w.raw("</head>\n<body class=\"");
    w.attr_val(body_class);
    w.raw("\" data-root-prefix=\"");
    w.attr_val(root_prefix);
    w.raw("\"");
    if let Some(m) = math {
        if m.font == MathFont::Newcm {
            w.raw(" data-math-font=\"newcm\"");
        }
        w.raw(" data-math-renderer=\"");
        w.attr_val(m.renderer);
        w.raw("\" data-math-strict=\"");
        w.raw(if m.strict { "true" } else { "false" });
        w.raw("\" data-math-macros=\"");
        w.attr_val(m.macros_json);
        w.raw("\"");
        if m.mode == MathMode::Static {
            w.raw(" data-math-mode=\"static\" data-math-ready=\"true\" data-math-errors=\"0\"");
        }
    }
    w.raw(">\n");
}

fn write_part_heading(w: &mut HtmlWriter, num: Option<&str>, title: &str, zh: bool) {
    if let Some(n) = num {
        if zh {
            w.text(&format!("第 {n} 部分 "));
        } else {
            w.text(&format!("Part {n} "));
        }
    }
    w.text(title);
}

fn write_chapter_heading(w: &mut HtmlWriter, num: Option<&str>, title: &str, zh: bool) {
    if let Some(n) = num {
        if zh {
            if n.bytes().all(|c| c.is_ascii_uppercase()) {
                w.text(&format!("附录 {n} "));
            } else {
                w.text(&format!("第 {n} 章 "));
            }
        } else {
            if n.bytes().all(|c| c.is_ascii_uppercase()) {
                w.text(&format!("Appendix {n} "));
            } else {
                w.text(&format!("Chapter {n} "));
            }
        }
    }
    w.text(title);
}

struct OutlineItem {
    level: u8,
    anchor: String,
    number: Option<String>,
    text: String,
}

fn collect_outline(blocks: &[BlockIr], numbers: &BTreeMap<String, String>) -> Vec<OutlineItem> {
    let mut out = Vec::new();
    for block in blocks {
        if let BlockKind::Heading { level, children } = &block.value
            && *level >= 2
        {
            let anchor = block_anchor(&block.meta);
            let number = numbers.get(&block.meta.key).cloned();
            out.push(OutlineItem {
                level: *level,
                anchor,
                number,
                text: plain_text(children),
            });
        }
    }
    out
}

fn plain_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match &inline.value {
            InlineKind::Text { text } | InlineKind::Code { text } => out.push_str(text),
            InlineKind::Math { tex } => out.push_str(tex),
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => out.push_str(&plain_text(children)),
            InlineKind::SoftBreak | InlineKind::HardBreak => out.push(' '),
            InlineKind::Reference { raw } | InlineKind::Citation { raw } => out.push_str(raw),
            InlineKind::FootnoteRef { .. } | InlineKind::TaskMarker { .. } => {}
        }
    }
    out
}

fn block_anchor(meta: &Meta) -> String {
    if let Some(id) = &meta.id {
        id.clone()
    } else {
        format!("auto-{}", meta.key.replace(':', "-"))
    }
}

struct RenderCtx<'a> {
    config: &'a Config,
    section_id: &'a str,
    section_number: Option<&'a str>,
    page_path: &'a str,
    numbers: &'a BTreeMap<String, String>,
    refs_by_occ: &'a BTreeMap<&'a str, &'a ResolvedRef>,
    cites_by_occ: &'a BTreeMap<&'a str, &'a ResolvedCitation>,
    backlinks_by_target: &'a BTreeMap<String, Vec<Backlink>>,
    inline_bib: Option<&'a BibliographyOutput>,
    precompiled_math: &'a BTreeMap<String, String>,
    ref_ordinal: usize,
    cite_ordinal: usize,
    zh: bool,
    preview_mode: bool,
}

fn resolve_backlink_html<'a>(bl: &Backlink, previews: &'a PreviewIndex) -> Option<&'a str> {
    let occ = bl.occurrences.first();
    let prefer_span = matches!(bl.kind.as_str(), "references" | "cites" | "proves");
    if prefer_span {
        if let Some(occ) = occ
            && let Some(html) = previews.find_span_html(&occ.span)
        {
            return Some(html);
        }
        previews.by_id.get(&bl.from).map(String::as_str)
    } else {
        previews
            .by_id
            .get(&bl.from)
            .map(String::as_str)
            .or_else(|| occ.and_then(|o| previews.find_span_html(&o.span)))
    }
}

#[allow(clippy::too_many_arguments)]
fn build_previews_map(
    config: &Config,
    resolved: &ResolvedBook,
    refs_by_occ: &BTreeMap<&str, &ResolvedRef>,
    cites_by_occ: &BTreeMap<&str, &ResolvedCitation>,
    backlinks_by_target: &BTreeMap<String, Vec<Backlink>>,
    inline_bibs: &BTreeMap<&str, &BibliographyOutput>,
    zh: bool,
    at_root: bool,
) -> PreviewIndex {
    let mut previews = PreviewIndex {
        by_id: BTreeMap::new(),
        by_span: Vec::new(),
    };
    for part in &resolved.book.parts {
        for chapter in &part.chapters {
            for section in &chapter.sections {
                let s_num = resolved.numbers.get(&format!("sec:{}", section.id));
                let page_path = if at_root {
                    "index.html".into()
                } else if config
                    .publication
                    .as_ref()
                    .is_some_and(|p| p.is_single_page())
                {
                    // A book can embed this article's preview one level below its root.
                    format!("pages/{}.html", section.id)
                } else {
                    config.section_page_path(&part.id, &chapter.id, &section.id)
                };
                let inline_bib = inline_bibs.get(section.id.as_str()).copied();
                let mut ctx = RenderCtx {
                    config,
                    section_id: &section.id,
                    section_number: s_num.map(String::as_str),
                    page_path: &page_path,
                    numbers: &resolved.numbers,
                    refs_by_occ,
                    cites_by_occ,
                    backlinks_by_target,
                    inline_bib,
                    precompiled_math: &resolved.precompiled_math,
                    ref_ordinal: 0,
                    cite_ordinal: 0,
                    zh,
                    preview_mode: true,
                };
                let mut section_lead: Option<String> = None;
                for block in &section.blocks {
                    let mut bw = HtmlWriter::new();
                    render_block_collect(&mut bw, block, &mut ctx, &mut previews);
                    let rendered = bw.finish();
                    if section_lead.is_none()
                        && !matches!(block.value, BlockKind::Heading { level: 1, .. })
                        && !rendered.trim().is_empty()
                    {
                        section_lead = Some(rendered);
                    }
                }
                if let Some(lead) = section_lead {
                    let id = if section.is_intro() {
                        &chapter.id
                    } else {
                        &section.id
                    };
                    previews.by_id.insert(id.clone(), lead);
                }
            }
        }
    }
    for bib in &resolved.bibliographies {
        for entry in &bib.entries {
            let mut w = HtmlWriter::new();
            w.raw("<p class=\"tx-bib-preview\">");
            w.text(&entry.text);
            w.raw("</p>");
            previews
                .by_id
                .entry(format!("bib:{}", entry.key))
                .or_insert_with(|| w.finish());
        }
    }
    previews
}

fn render_block_collect(
    w: &mut HtmlWriter,
    block: &BlockIr,
    ctx: &mut RenderCtx<'_>,
    previews: &mut PreviewIndex,
) {
    match &block.value {
        BlockKind::Environment { env, body } => {
            let number = ctx.numbers.get(&block.meta.key).cloned();
            let style_token = ctx.config.env_style(env);
            w.raw("<section class=\"tx-env tx-env-");
            w.attr_val(style_token);
            w.raw("\" data-env=\"");
            w.attr_val(env);
            w.raw("\" data-numbered=\"");
            w.raw(if block.meta.numbered { "true" } else { "false" });
            w.raw("\" data-node-key=\"");
            w.attr_val(&block.meta.key);
            w.raw("\">\n<header class=\"tx-env-header\"><span class=\"tx-env-kind\">");
            w.text(ctx.config.env_display_label(env, ctx.zh));
            w.raw("</span>");
            if let Some(n) = &number {
                w.raw("<span class=\"tx-env-num\">");
                w.text(n);
                w.raw("</span>");
            }
            if let Some(title) = &block.meta.title {
                w.raw("<span class=\"tx-env-title\">");
                w.text(title);
                w.raw("</span>");
            }
            w.raw("</header>\n<div class=\"tx-env-body\">\n");
            let mut body_w = HtmlWriter::new();
            for child in body {
                render_block_collect(&mut body_w, child, ctx, previews);
            }
            let body_html = body_w.finish();
            w.raw(&body_html);
            w.raw("</div>\n</section>\n");
            previews
                .by_span
                .push((block.meta.span.clone(), body_html.clone()));
            if let Some(id) = &block.meta.id {
                previews.by_id.insert(id.clone(), body_html);
            }
        }
        BlockKind::List { start, items } => {
            if let Some(s) = start {
                w.raw("<ol");
                if *s != 1 {
                    w.raw(&format!(" start=\"{s}\""));
                }
                w.raw(">\n");
            } else {
                w.raw("<ul>\n");
            }
            for item in items {
                w.raw("<li>\n");
                for child in item {
                    render_block_collect(w, child, ctx, previews);
                }
                w.raw("</li>\n");
            }
            w.raw(if start.is_some() {
                "</ol>\n"
            } else {
                "</ul>\n"
            });
        }
        BlockKind::Quote { children } => {
            w.raw("<blockquote>\n");
            for child in children {
                render_block_collect(w, child, ctx, previews);
            }
            w.raw("</blockquote>\n");
        }
        BlockKind::Callout {
            callout_kind,
            title,
            fold,
            children,
        } => {
            write_callout_open(w, None, *callout_kind, title, *fold, ctx);
            let mut body_w = HtmlWriter::new();
            for child in children {
                render_block_collect(&mut body_w, child, ctx, previews);
            }
            let body_html = body_w.finish();
            w.raw(&body_html);
            write_callout_close(w, *fold);
            previews
                .by_span
                .push((block.meta.span.clone(), body_html.clone()));
            if let Some(id) = &block.meta.id {
                previews.by_id.insert(id.clone(), body_html);
            }
        }
        BlockKind::Footnote { name, children } => {
            w.raw("<aside class=\"tx-footnote\" data-footnote=\"");
            w.attr_val(name);
            w.raw("\">\n");
            for child in children {
                render_block_collect(w, child, ctx, previews);
            }
            w.raw("</aside>\n");
        }
        BlockKind::FigureGroup { figures, .. } => {
            let start = w.buf.len();
            render_block(w, block, ctx);
            let rendered = w.buf[start..].to_owned();
            previews
                .by_span
                .push((block.meta.span.clone(), rendered.clone()));
            if let Some(id) = &block.meta.id {
                previews.by_id.insert(id.clone(), rendered);
            }
            for fig in figures {
                if let Some(id) = &fig.meta.id {
                    let sub_num = ctx.numbers.get(&fig.meta.key).cloned();
                    let mut fw = HtmlWriter::new();
                    fw.raw("<figure class=\"tx-figure tx-figure-align-center\">\n<img data-tx-asset=\"assets/");
                    fw.attr_val(&fig.asset);
                    fw.raw(if ctx.page_path == "index.html" {
                        "\" src=\"assets/"
                    } else {
                        "\" src=\"../assets/"
                    });
                    fw.attr_val(&fig.asset);
                    fw.raw("\" alt=\"");
                    fw.attr_val(&fig.alt);
                    fw.raw("\">\n");
                    if sub_num.is_some() || !fig.caption.is_empty() {
                        fw.raw("<figcaption>");
                        if let Some(n) = &sub_num {
                            fw.raw("<span class=\"tx-fig-label\">");
                            fw.text(if ctx.zh { "图 " } else { "Figure " });
                            fw.text(n);
                            fw.raw("</span>");
                        }
                        render_inlines(&mut fw, &fig.caption, ctx);
                        fw.raw("</figcaption>\n");
                    }
                    fw.raw("</figure>\n");
                    let sub_html = fw.finish();
                    previews
                        .by_span
                        .push((fig.meta.span.clone(), sub_html.clone()));
                    previews.by_id.insert(id.clone(), sub_html);
                }
            }
        }
        _ => {
            let start = w.buf.len();
            render_block(w, block, ctx);
            let rendered = w.buf[start..].to_owned();
            if !rendered.trim().is_empty() {
                previews
                    .by_span
                    .push((block.meta.span.clone(), rendered.clone()));
            }
            if let Some(id) = &block.meta.id {
                previews.by_id.insert(id.clone(), rendered);
            }
        }
    }
}

fn render_block(w: &mut HtmlWriter, block: &BlockIr, ctx: &mut RenderCtx<'_>) {
    match &block.value {
        BlockKind::Paragraph { children } => {
            w.raw("<p>");
            render_inlines(w, children, ctx);
            w.raw("</p>\n");
        }
        BlockKind::Heading { level, children } => {
            let lvl = (*level).clamp(1, 6);
            w.raw(&format!("<h{lvl}"));
            if !ctx.preview_mode && (lvl >= 2 || block.meta.id.is_some()) {
                let anchor = block_anchor(&block.meta);
                w.raw(" id=\"");
                w.attr_val(&anchor);
                w.raw("\"");
            }
            w.raw(">");
            let num = if lvl == 1 {
                ctx.section_number.map(String::from)
            } else {
                ctx.numbers.get(&block.meta.key).cloned()
            };
            if let Some(n) = num {
                w.raw("<span class=\"tx-heading-num\">");
                w.text(&n);
                w.raw("</span>");
            }
            render_inlines(w, children, ctx);
            w.raw(&format!("</h{lvl}>\n"));
        }
        BlockKind::Environment { env, body } => {
            let number = ctx.numbers.get(&block.meta.key).cloned();
            let style_token = ctx.config.env_style(env);
            w.raw("<section class=\"tx-env tx-env-");
            w.attr_val(style_token);
            w.raw("\" data-env=\"");
            w.attr_val(env);
            w.raw("\" data-numbered=\"");
            w.raw(if block.meta.numbered { "true" } else { "false" });
            w.raw("\" data-node-key=\"");
            w.attr_val(&block.meta.key);
            w.raw("\"");
            if !ctx.preview_mode && (block.meta.id.is_some() || block.meta.numbered) {
                let anchor = block_anchor(&block.meta);
                w.raw(" id=\"");
                w.attr_val(&anchor);
                w.raw("\"");
            }
            w.raw(">\n<header class=\"tx-env-header\"><span class=\"tx-env-kind\">");
            w.text(ctx.config.env_display_label(env, ctx.zh));
            w.raw("</span>");
            if let Some(n) = &number {
                w.raw("<span class=\"tx-env-num\">");
                w.text(n);
                w.raw("</span>");
            }
            if let Some(title) = &block.meta.title {
                w.raw("<span class=\"tx-env-title\">");
                w.text(title);
                w.raw("</span>");
            }
            w.raw("</header>\n<div class=\"tx-env-body\">\n");
            for child in body {
                render_block(w, child, ctx);
            }
            w.raw("</div>\n</section>\n");
        }
        BlockKind::Equation { tex } => {
            let number = ctx.numbers.get(&block.meta.key).cloned();
            w.raw("<div class=\"tx-equation\" data-numbered=\"");
            w.raw(if block.meta.numbered { "true" } else { "false" });
            w.raw("\" data-node-key=\"");
            w.attr_val(&block.meta.key);
            w.raw("\"");
            if !ctx.preview_mode && (block.meta.id.is_some() || block.meta.numbered) {
                let anchor = block_anchor(&block.meta);
                w.raw(" id=\"");
                w.attr_val(&anchor);
                w.raw("\"");
            }
            w.raw("><span class=\"tx-math tx-math-display\" data-display=\"true\" data-tex=\"");
            w.attr_val(tex.trim());
            w.raw("\" data-source=\"");
            w.attr_val(&block.meta.span.source);
            w.raw("\" data-span=\"");
            w.raw(&format!(
                "{}-{}",
                block.meta.span.start, block.meta.span.end
            ));
            w.raw("\"");
            let key = math_fragment_key(true, tex.trim());
            if ctx.config.math.mode == MathMode::Static
                && let Some(pre) = ctx.precompiled_math.get(&key)
            {
                w.raw(" data-prerendered=\"true\">");
                w.raw(pre);
            } else {
                w.raw(">");
                w.text(tex.trim());
            }
            w.raw("</span>");
            if let Some(n) = &number {
                w.raw("<span class=\"tx-equation-number\">(");
                w.text(n);
                w.raw(")</span>");
            }
            w.raw("</div>\n");
        }
        BlockKind::Figure {
            embed,
            asset,
            alt,
            caption,
            layout,
        } => {
            let number = ctx.numbers.get(&block.meta.key).cloned();
            let align_cls = match layout.align {
                Some(FigureAlign::Left) => " tx-figure-align-left",
                Some(FigureAlign::Right) => " tx-figure-align-right",
                Some(FigureAlign::Center) | None => " tx-figure-align-center",
            };
            w.raw("<figure class=\"tx-figure");
            w.raw(align_cls);
            w.raw("\" data-numbered=\"");
            w.raw(if block.meta.numbered { "true" } else { "false" });
            w.raw("\"");
            if !ctx.preview_mode && (block.meta.id.is_some() || block.meta.numbered) {
                let anchor = block_anchor(&block.meta);
                w.raw(" id=\"");
                w.attr_val(&anchor);
                w.raw("\"");
            }
            if let Some(width) = layout.width {
                w.raw(&format!(" style=\"max-width:{width}%\""));
            }
            w.raw(">\n");
            if let Some(Embed::Video { poster }) = embed {
                let label = if alt.is_empty() {
                    block
                        .meta
                        .title
                        .as_deref()
                        .unwrap_or(if ctx.zh { "视频" } else { "Video" })
                } else {
                    alt
                };
                if ctx.preview_mode {
                    w.text(label);
                } else {
                    let prefix = if ctx.page_path == "index.html" {
                        "assets/"
                    } else {
                        "../assets/"
                    };
                    w.raw("<video controls playsinline preload=\"metadata\" aria-label=\"");
                    w.attr_val(label);
                    w.raw("\" src=\"");
                    w.raw(prefix);
                    w.attr_val(asset);
                    if let Some(cover) = poster {
                        w.raw("\" poster=\"");
                        w.raw(prefix);
                        w.attr_val(cover);
                    }
                    w.raw("\">");
                    w.text(label);
                    w.raw("</video>\n");
                }
            } else {
                w.raw("<img ");
                if ctx.preview_mode {
                    w.raw("data-tx-asset=\"assets/");
                    w.attr_val(asset);
                    w.raw("\" ");
                }
                w.raw(if ctx.page_path == "index.html" {
                    "src=\"assets/"
                } else {
                    "src=\"../assets/"
                });
                w.attr_val(asset);
                w.raw("\" alt=\"");
                w.attr_val(alt);
                w.raw("\">\n");
            }
            if number.is_some() || !caption.is_empty() {
                w.raw("<figcaption>");
                if let Some(n) = &number {
                    w.raw("<span class=\"tx-fig-label\">");
                    w.text(if ctx.zh { "图 " } else { "Figure " });
                    w.text(n);
                    w.raw("</span>");
                }
                render_inlines(w, caption, ctx);
                w.raw("</figcaption>\n");
            }
            w.raw("</figure>\n");
        }
        BlockKind::FigureGroup {
            caption,
            layout,
            figures,
        } => {
            let group_num = ctx.numbers.get(&block.meta.key).cloned();
            w.raw("<figure class=\"tx-figure-group\" data-numbered=\"");
            w.raw(if block.meta.numbered { "true" } else { "false" });
            w.raw("\"");
            if !ctx.preview_mode && (block.meta.id.is_some() || block.meta.numbered) {
                let anchor = block_anchor(&block.meta);
                w.raw(" id=\"");
                w.attr_val(&anchor);
                w.raw("\"");
            }
            w.raw(">\n<div class=\"tx-figure-group-grid\" style=\"grid-template-columns:");
            w.attr_val(&layout.columns.join(" "));
            w.raw(&format!(";gap:{}px;", layout.gap_px));
            if let Some(areas) = &layout.areas {
                let areas_css = areas
                    .iter()
                    .map(|row| format!("'{}'", row.join(" ")))
                    .collect::<Vec<_>>()
                    .join(" ");
                w.raw("grid-template-areas:");
                w.attr_val(&areas_css);
                w.raw(";");
            }
            w.raw("\">\n");
            for fig in figures {
                let sub_num = ctx.numbers.get(&fig.meta.key).cloned();
                w.raw("<figure class=\"tx-subfig\"");
                if !ctx.preview_mode && (fig.meta.id.is_some() || sub_num.is_some()) {
                    let anchor = block_anchor(&fig.meta);
                    w.raw(" id=\"");
                    w.attr_val(&anchor);
                    w.raw("\"");
                }
                if let Some(area) = &fig.layout.area {
                    w.raw(" style=\"grid-area:");
                    w.attr_val(area);
                    w.raw("\"");
                }
                w.raw(">\n<img ");
                if ctx.preview_mode {
                    w.raw("data-tx-asset=\"assets/");
                    w.attr_val(&fig.asset);
                    w.raw("\" ");
                }
                w.raw(if ctx.page_path == "index.html" {
                    "src=\"assets/"
                } else {
                    "src=\"../assets/"
                });
                w.attr_val(&fig.asset);
                w.raw("\" alt=\"");
                w.attr_val(&fig.alt);
                w.raw("\">\n");
                if sub_num.is_some() || !fig.caption.is_empty() {
                    w.raw("<figcaption>");
                    if let Some(n) = &sub_num {
                        w.raw("<span class=\"tx-fig-label\">");
                        w.text(if ctx.zh { "图 " } else { "Figure " });
                        w.text(n);
                        w.raw("</span>");
                    }
                    render_inlines(w, &fig.caption, ctx);
                    w.raw("</figcaption>\n");
                }
                w.raw("</figure>\n");
            }
            w.raw("</div>\n");
            if group_num.is_some() || !caption.is_empty() {
                w.raw("<figcaption class=\"tx-figure-group-caption\">");
                if let Some(n) = &group_num {
                    w.raw("<span class=\"tx-fig-label\">");
                    w.text(if ctx.zh { "图 " } else { "Figure " });
                    w.text(n);
                    w.raw("</span>");
                }
                render_inlines(w, caption, ctx);
                w.raw("</figcaption>\n");
            }
            w.raw("</figure>\n");
        }
        BlockKind::Code { language, text } => {
            if !language.is_empty() {
                w.raw("<pre data-lang=\"");
                w.attr_val(language);
                w.raw("\"><code class=\"language-");
                w.attr_val(language);
                w.raw("\">");
            } else {
                w.raw("<pre><code>");
            }
            highlight::highlight_to_html(language, text, &mut w.buf);
            w.raw("</code></pre>\n");
        }
        BlockKind::Output { stream, text } => {
            let kind = match stream {
                OutputKind::Stream => "stream",
                OutputKind::Stderr => "stderr",
                OutputKind::Text => "text",
                OutputKind::Raw => "raw",
            };
            w.raw("<pre class=\"tx-output tx-output-");
            w.raw(kind);
            w.raw("\" data-output-kind=\"");
            w.raw(kind);
            w.raw("\"><code>");
            w.text(text);
            w.raw("</code></pre>\n");
        }
        BlockKind::Table {
            caption,
            align,
            header,
            rows,
            style,
        } => {
            let number = ctx.numbers.get(&block.meta.key).cloned();
            let effective_style = style.unwrap_or(ctx.config.table.style);
            w.raw("<table class=\"tx-table tx-table-");
            w.raw(effective_style.as_str());
            w.raw("\" data-table-style=\"");
            w.raw(effective_style.as_str());
            w.raw("\" data-numbered=\"");
            w.raw(if block.meta.numbered { "true" } else { "false" });
            w.raw("\"");
            if !ctx.preview_mode && (block.meta.id.is_some() || block.meta.numbered) {
                let anchor = block_anchor(&block.meta);
                w.raw(" id=\"");
                w.attr_val(&anchor);
                w.raw("\"");
            }
            w.raw(">\n");
            if number.is_some() || !caption.is_empty() {
                w.raw("<caption>");
                if let Some(n) = &number {
                    w.raw("<span class=\"tx-table-label\">");
                    w.text(if ctx.zh { "表 " } else { "Table " });
                    w.text(n);
                    w.raw("</span>");
                }
                render_inlines(w, caption, ctx);
                w.raw("</caption>\n");
            }
            w.raw("<thead>\n<tr>");
            for (idx, cell) in header.iter().enumerate() {
                w.raw("<th");
                write_align_class(w, align.get(idx));
                w.raw(">");
                render_inlines(w, cell, ctx);
                w.raw("</th>");
            }
            w.raw("</tr>\n</thead>\n<tbody>\n");
            for row in rows {
                w.raw("<tr>");
                for (idx, cell) in row.iter().enumerate() {
                    w.raw("<td");
                    write_align_class(w, align.get(idx));
                    w.raw(">");
                    render_inlines(w, cell, ctx);
                    w.raw("</td>");
                }
                w.raw("</tr>\n");
            }
            w.raw("</tbody>\n</table>\n");
        }
        BlockKind::Bibliography => {
            if let Some(bib) = ctx.inline_bib {
                w.raw("<section class=\"tx-bibliography\">\n<h2>");
                w.text(if ctx.zh { "参考文献" } else { "References" });
                w.raw("</h2>\n");
                render_bib_list(w, bib, ctx.page_path, ctx.backlinks_by_target, ctx.zh);
                w.raw("</section>\n");
            }
        }
        BlockKind::List { start, items } => {
            if let Some(s) = start {
                w.raw("<ol");
                if *s != 1 {
                    w.raw(&format!(" start=\"{s}\""));
                }
                w.raw(">\n");
            } else {
                w.raw("<ul>\n");
            }
            for item in items {
                w.raw("<li>\n");
                for child in item {
                    render_block(w, child, ctx);
                }
                w.raw("</li>\n");
            }
            w.raw(if start.is_some() {
                "</ol>\n"
            } else {
                "</ul>\n"
            });
        }
        BlockKind::Quote { children } => {
            w.raw("<blockquote>\n");
            for child in children {
                render_block(w, child, ctx);
            }
            w.raw("</blockquote>\n");
        }
        BlockKind::Callout {
            callout_kind,
            title,
            fold,
            children,
        } => {
            write_callout_open(
                w,
                block.meta.id.as_deref(),
                *callout_kind,
                title,
                *fold,
                ctx,
            );
            for child in children {
                render_block(w, child, ctx);
            }
            write_callout_close(w, *fold);
        }
        BlockKind::Footnote { name, children } => {
            w.raw("<aside class=\"tx-footnote\" id=\"fn-");
            w.attr_val(name);
            w.raw("\">\n");
            for child in children {
                render_block(w, child, ctx);
            }
            w.raw("</aside>\n");
        }
        BlockKind::ThematicBreak => {
            w.raw("<hr>\n");
        }
    }
}

fn write_callout_open(
    w: &mut HtmlWriter,
    id: Option<&str>,
    kind: CalloutKind,
    title: &[Inline],
    fold: CalloutFold,
    ctx: &mut RenderCtx<'_>,
) {
    let kind_str = kind.as_str();
    let collapsible = !matches!(fold, CalloutFold::None);
    if collapsible {
        w.raw("<details");
    } else {
        w.raw("<aside");
    }
    if let Some(id) = id {
        w.raw(" id=\"");
        w.attr_val(id);
        w.raw("\"");
    }
    w.raw(" class=\"tx-callout tx-callout-");
    w.attr_val(kind_str);
    w.raw("\" data-callout=\"");
    w.attr_val(kind_str);
    w.raw("\"");
    if matches!(fold, CalloutFold::Open) {
        w.raw(" open");
    }
    w.raw(">\n");
    if collapsible {
        w.raw("<summary class=\"tx-callout-title\">");
    } else {
        w.raw("<div class=\"tx-callout-title\">");
    }
    w.raw("<span class=\"tx-callout-icon\" aria-hidden=\"true\">");
    w.raw(callout_icon_svg(kind));
    w.raw("</span><span class=\"tx-callout-title-text\">");
    if title.is_empty() {
        w.text(kind.default_label(&ctx.config.project.language));
    } else {
        render_inlines(w, title, ctx);
    }
    w.raw("</span>");
    if collapsible {
        w.raw("<span class=\"tx-callout-fold-indicator\" aria-hidden=\"true\"></span></summary>\n");
    } else {
        w.raw("</div>\n");
    }
    w.raw("<div class=\"tx-callout-body\">\n");
}

fn write_callout_close(w: &mut HtmlWriter, fold: CalloutFold) {
    if matches!(fold, CalloutFold::None) {
        w.raw("</div>\n</aside>\n");
    } else {
        w.raw("</div>\n</details>\n");
    }
}

fn callout_icon_svg(kind: CalloutKind) -> &'static str {
    match kind {
        CalloutKind::Note => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M11.5 2.5l2 2L6 12H4v-2l7.5-7.5z"/><path d="M3 13.5h10"/></svg>"#
        }
        CalloutKind::Tip => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2a4 4 0 0 0-2.2 7.3c.4.3.7.8.7 1.3V11h3v-.4c0-.5.3-1 .7-1.3A4 4 0 0 0 8 2z"/><path d="M6.2 13.5h3.6"/></svg>"#
        }
        CalloutKind::Info => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="6"/><path d="M8 7.2v4"/><path d="M8 4.8h.01"/></svg>"#
        }
        CalloutKind::Important => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2l5.5 3.2v5.6L8 14 2.5 10.8V5.2L8 2z"/><path d="M8 5.5v3.2"/><path d="M8 11h.01"/></svg>"#
        }
        CalloutKind::Warning => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2.2L14 13H2L8 2.2z"/><path d="M8 6.2v3.2"/><path d="M8 11.4h.01"/></svg>"#
        }
        CalloutKind::Danger => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><polygon points="5.2,2 10.8,2 14,5.2 14,10.8 10.8,14 5.2,14 2,10.8 2,5.2"/><path d="M8 5.2v3.4"/><path d="M8 11.1h.01"/></svg>"#
        }
        CalloutKind::Question => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="6"/><path d="M6.2 6.3a1.9 1.9 0 0 1 3.6.6c0 1.2-1.8 1.4-1.8 2.5"/><path d="M8 11.6h.01"/></svg>"#
        }
        CalloutKind::Abstract => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="2.2" width="10" height="11.6" rx="1.4"/><path d="M5.5 5.5h5"/><path d="M5.5 8h5"/><path d="M5.5 10.5h3.2"/></svg>"#
        }
        CalloutKind::Success => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="6"/><path d="M5.3 8.2l1.8 1.8 3.6-3.8"/></svg>"#
        }
        CalloutKind::Example => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 4h10"/><path d="M3 8h10"/><path d="M3 12h6.5"/></svg>"#
        }
        CalloutKind::Quote => {
            r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 9.5h3V6.5h-2.5c0-1.4.8-2.4 2-3"/><path d="M9.5 9.5h3V6.5H10c0-1.4.8-2.4 2-3"/></svg>"#
        }
    }
}

fn write_align_class(w: &mut HtmlWriter, align: Option<&Align>) {
    match align {
        Some(Align::Left) => w.raw(" class=\"tx-align-left\""),
        Some(Align::Center) => w.raw(" class=\"tx-align-center\""),
        Some(Align::Right) => w.raw(" class=\"tx-align-right\""),
        Some(Align::None) | None => {}
    }
}

fn render_inlines(w: &mut HtmlWriter, inlines: &[Inline], ctx: &mut RenderCtx<'_>) {
    for inline in inlines {
        match &inline.value {
            InlineKind::Text { text } => w.text(text),
            InlineKind::Code { text } => {
                w.raw("<code>");
                w.text(text);
                w.raw("</code>");
            }
            InlineKind::Math { tex } => {
                w.raw("<span class=\"tx-math tx-math-inline\" data-display=\"false\" data-tex=\"");
                w.attr_val(tex);
                w.raw("\" data-source=\"");
                w.attr_val(&inline.span.source);
                w.raw("\" data-span=\"");
                w.raw(&format!("{}-{}", inline.span.start, inline.span.end));
                w.raw("\"");
                let key = math_fragment_key(false, tex);
                if ctx.config.math.mode == MathMode::Static
                    && let Some(pre) = ctx.precompiled_math.get(&key)
                {
                    w.raw(" data-prerendered=\"true\">");
                    w.raw(pre);
                } else {
                    w.raw(">");
                    w.text(tex);
                }
                w.raw("</span>");
            }
            InlineKind::Emphasis { children } => {
                w.raw("<em>");
                render_inlines(w, children, ctx);
                w.raw("</em>");
            }
            InlineKind::Strong { children } => {
                w.raw("<strong>");
                render_inlines(w, children, ctx);
                w.raw("</strong>");
            }
            InlineKind::Strike { children } => {
                w.raw("<del>");
                render_inlines(w, children, ctx);
                w.raw("</del>");
            }
            InlineKind::Link {
                destination,
                title,
                children,
            } => {
                if ctx.preview_mode {
                    render_inlines(w, children, ctx);
                } else if is_safe_url(destination) {
                    w.raw("<a href=\"");
                    w.attr_val(destination);
                    w.raw("\"");
                    if !title.is_empty() {
                        w.raw(" title=\"");
                        w.attr_val(title);
                        w.raw("\"");
                    }
                    if destination.starts_with("http://") || destination.starts_with("https://") {
                        w.raw(" rel=\"noopener noreferrer\"");
                    }
                    w.raw(">");
                    render_inlines(w, children, ctx);
                    w.raw("</a>");
                } else {
                    w.raw("<span class=\"tx-blocked-link\" data-blocked-scheme=\"true\">");
                    render_inlines(w, children, ctx);
                    w.raw("</span>");
                }
            }
            InlineKind::Image {
                destination,
                title,
                children,
            } => {
                let alt = plain_text(children);
                w.raw("<img class=\"tx-inline-img\" ");
                if ctx.preview_mode {
                    w.raw("data-tx-asset=\"assets/");
                    w.attr_val(destination);
                    w.raw("\" ");
                }
                w.raw(if ctx.page_path == "index.html" {
                    "src=\"assets/"
                } else {
                    "src=\"../assets/"
                });
                w.attr_val(destination);
                w.raw("\" alt=\"");
                w.attr_val(&alt);
                w.raw("\"");
                if !title.is_empty() {
                    w.raw(" title=\"");
                    w.attr_val(title);
                    w.raw("\"");
                }
                w.raw(">");
            }
            InlineKind::Reference { raw } => {
                let occ = format!("{}:ref:{}", ctx.section_id, ctx.ref_ordinal);
                ctx.ref_ordinal += 1;
                if let Some(resolved_ref) = ctx.refs_by_occ.get(occ.as_str()) {
                    let sep = if ctx.zh { "、" } else { ", " };
                    for (idx, item) in resolved_ref.items.iter().enumerate() {
                        if idx > 0 {
                            w.text(sep);
                        }
                        if ctx.preview_mode {
                            w.raw("<span class=\"tx-ref-plain\">");
                            w.text(&item.label);
                            w.raw("</span>");
                        } else if item.availability == Availability::PreviewOnly {
                            w.raw("<span class=\"tx-ref tx-unavailable\" tabindex=\"0\" aria-disabled=\"true\" data-target=\"");
                            w.attr_val(&item.target);
                            w.raw("\">");
                            w.text(&item.label);
                            w.raw("</span>");
                        } else {
                            let href = relative_href(ctx.page_path, &item.href);
                            w.raw("<a class=\"tx-ref\" data-target=\"");
                            w.attr_val(&item.target);
                            w.raw("\" href=\"");
                            w.attr_val(&href);
                            w.raw("\">");
                            w.text(&item.label);
                            w.raw("</a>");
                        }
                    }
                } else {
                    w.text(raw);
                }
            }
            InlineKind::Citation { raw } => {
                let occ = format!("{}:cite:{}", ctx.section_id, ctx.cite_ordinal);
                ctx.cite_ordinal += 1;
                if let Some(cite) = ctx.cites_by_occ.get(occ.as_str()) {
                    if ctx.preview_mode {
                        w.raw("<span class=\"tx-ref-plain\">");
                        w.text(&cite.text);
                        w.raw("</span>");
                    } else if let Some(first) = cite.items.first() {
                        let href = relative_href(ctx.page_path, &first.href);
                        w.raw("<a class=\"tx-cite\" data-bib-key=\"");
                        w.attr_val(&first.key);
                        w.raw("\" href=\"");
                        w.attr_val(&href);
                        w.raw("\">");
                        w.text(&cite.text);
                        w.raw("</a>");
                    } else {
                        w.text(&cite.text);
                    }
                } else {
                    w.text(raw);
                }
            }
            InlineKind::FootnoteRef { name } => {
                w.raw("<sup><a href=\"#fn-");
                w.attr_val(name);
                w.raw("\">[");
                w.text(name);
                w.raw("]</a></sup>");
            }
            InlineKind::TaskMarker { checked } => {
                w.raw("<input type=\"checkbox\" disabled");
                if *checked {
                    w.raw(" checked");
                }
                w.raw("> ");
            }
            InlineKind::SoftBreak => w.raw("\n"),
            InlineKind::HardBreak => w.raw("<br>\n"),
        }
    }
}

fn js_global_bytes(var_name: &str, raw: &str) -> Vec<u8> {
    let mut escaped = String::with_capacity(raw.len() + var_name.len() + 16);
    escaped.push_str("window.");
    escaped.push_str(var_name);
    escaped.push_str(" = ");
    for ch in raw.chars() {
        match ch {
            '<' => escaped.push_str("\\u003c"),
            '>' => escaped.push_str("\\u003e"),
            '&' => escaped.push_str("\\u0026"),
            '\u{2028}' => escaped.push_str("\\u2028"),
            '\u{2029}' => escaped.push_str("\\u2029"),
            _ => escaped.push(ch),
        }
    }
    escaped.push_str(";\n");
    escaped.into_bytes()
}

fn build_backlinks_map(graph: &Graph) -> BTreeMap<String, Vec<Backlink>> {
    let nodes_by_id: BTreeMap<&str, &GraphNode> =
        graph.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut out: BTreeMap<String, Vec<Backlink>> = BTreeMap::new();
    for edge in &graph.edges {
        if edge.kind == "contains" || edge.from == edge.to {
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

fn relation_display_label(kind: &str, zh: bool) -> &str {
    if zh {
        match kind {
            "depends_on" => "依赖于",
            "proves" => "证明了",
            "illustrates" => "举例说明",
            "references" => "引用了",
            "derives_from" => "推导自",
            "generalizes" => "推广了",
            "specializes" => "特化自",
            "contradicts" => "反驳了",
            "related_to" => "关联",
            "cites" => "引证",
            other => other,
        }
    } else {
        match kind {
            "depends_on" => "depends on",
            "proves" => "proves",
            "illustrates" => "illustrates",
            "references" => "references",
            "derives_from" => "derives from",
            "generalizes" => "generalizes",
            "specializes" => "specializes",
            "contradicts" => "contradicts",
            "related_to" => "related to",
            "cites" => "cites",
            other => other,
        }
    }
}

fn format_target_label(
    config: &Config,
    resolved: &ResolvedBook,
    target_id: &str,
    zh: bool,
) -> String {
    if let Some(sym) = resolved.symbols.get(target_id) {
        let mut parts: Vec<String> = Vec::new();
        let kind_label = match sym.kind.as_str() {
            "section" => {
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
            "table" => {
                if zh {
                    "表"
                } else {
                    "Table"
                }
            }
            "figure" | "figure-group" => {
                if zh {
                    "图"
                } else {
                    "Figure"
                }
            }
            "heading" => "",
            other => config.env_display_label(other, zh),
        };
        if !kind_label.is_empty() {
            parts.push(kind_label.to_owned());
        }
        if let Some(num) = &sym.number {
            parts.push(num.clone());
        }
        if let Some(title) = &sym.title
            && !title.is_empty()
        {
            parts.push(title.clone());
        }
        if !parts.is_empty() {
            return parts.join(" ");
        }
    }
    format!("#{target_id}")
}

fn render_backlink_card(
    w: &mut HtmlWriter,
    bl: &Backlink,
    page_path: &str,
    previews: &PreviewIndex,
    zh: bool,
) {
    let href = relative_href(page_path, &bl.from_href);
    w.raw("<li data-backlink-from=\"");
    w.attr_val(&bl.from);
    w.raw("\" data-backlink-target=\"");
    w.attr_val(&bl.target);
    w.raw("\" data-backlink-kind=\"");
    w.attr_val(&bl.kind);
    w.raw("\"><div class=\"tx-backlink-meta\"><a class=\"tx-backlink-link\" href=\"");
    w.attr_val(&href);
    w.raw("\">");
    if let Some(num) = &bl.from_number {
        w.text(num);
        w.raw(" ");
    }
    w.text(bl.from_title.as_deref().unwrap_or(&bl.from));
    w.raw("</a><span class=\"tx-badge tx-rel-");
    w.attr_val(&bl.kind);
    w.raw("\" data-rel-kind=\"");
    w.attr_val(&bl.kind);
    w.raw("\">");
    w.text(relation_display_label(&bl.kind, zh));
    w.raw("</span></div>");
    if let Some(rich_html) = resolve_backlink_html(bl, previews) {
        w.raw("<div class=\"tx-backlink-snippet\">");
        w.raw(rich_html);
        w.raw("</div>");
    } else if let Some(occ) = bl.occurrences.first()
        && let Some(snippet) = &occ.snippet
        && !snippet.trim().is_empty()
    {
        w.raw("<div class=\"tx-backlink-snippet\"><p>");
        w.text(snippet);
        w.raw("</p></div>");
    }
    if let Some(occ) = bl.occurrences.first() {
        w.raw("<div class=\"tx-backlink-loc\">");
        w.text(&occ.span.source);
        if let Some(cell) = &occ.span.cell {
            w.text(" [cell:");
            w.text(cell);
            w.text("]");
        }
        w.raw("</div>");
    }
    w.raw("</li>\n");
}

/// Render one backlinks panel for a page.
///
/// `owners` are the structure IDs published on the page (a v1 section, or a chapter with its
/// sections). Prose in those structures referring to objects on the same page is not listed;
/// object relations on the same page are folded. `page_id` is the page itself and gets no anchor.
#[allow(clippy::too_many_arguments)]
fn render_page_backlinks(
    w: &mut HtmlWriter,
    config: &Config,
    resolved: &ResolvedBook,
    owners: &[&str],
    page_id: &str,
    page_path: &str,
    backlinks_by_target: &BTreeMap<String, Vec<Backlink>>,
    previews: &PreviewIndex,
    zh: bool,
) {
    let mut targets: Vec<&str> = owners.to_vec();
    for sym in resolved.symbols.values() {
        if sym.section.as_deref().is_some_and(|s| owners.contains(&s)) {
            targets.push(sym.id.as_str());
        }
    }
    targets.sort();
    targets.dedup();

    let mut external_groups: BTreeMap<&str, Vec<&Backlink>> = BTreeMap::new();
    let mut local_groups: BTreeMap<&str, Vec<&Backlink>> = BTreeMap::new();
    for target in targets {
        if let Some(list) = backlinks_by_target.get(target) {
            for bl in list {
                let from_page = bl
                    .from_href
                    .split_once('#')
                    .map(|(p, _)| p)
                    .unwrap_or(&bl.from_href);
                if from_page != page_path {
                    external_groups.entry(target).or_default().push(bl);
                } else if !owners.contains(&bl.from.as_str()) && bl.from != bl.target {
                    local_groups.entry(target).or_default().push(bl);
                }
            }
        }
    }
    if external_groups.is_empty() && local_groups.is_empty() {
        return;
    }

    w.raw("<aside class=\"tx-backlinks\" aria-label=\"Backlinks\">\n<h2>");
    w.text(if zh { "反向链接" } else { "Backlinks" });
    w.raw("</h2>\n");

    if !external_groups.is_empty() {
        for (target, list) in &external_groups {
            w.raw("<div class=\"tx-backlink-group\" data-backlink-group=\"");
            w.attr_val(target);
            w.raw("\">\n<div class=\"tx-backlink-group-head\">");
            let label = format_target_label(config, resolved, target, zh);
            if *target != page_id {
                w.raw("<a class=\"tx-backlink-target-link\" href=\"#");
                w.attr_val(target);
                w.raw("\">");
                w.text(&label);
                w.raw("</a>");
            } else {
                w.raw("<span class=\"tx-backlink-target-link\">");
                w.text(&label);
                w.raw("</span>");
            }
            w.raw("<span class=\"tx-backlink-count\">");
            if zh {
                w.text(&format!("{} 处来自其他页面", list.len()));
            } else {
                w.text(&format!("{} incoming", list.len()));
            }
            w.raw("</span></div>\n<ul class=\"tx-backlinks-list\">\n");
            for bl in list {
                render_backlink_card(w, bl, page_path, previews, zh);
            }
            w.raw("</ul>\n</div>\n");
        }
    }

    if !local_groups.is_empty() {
        let local_total: usize = local_groups.values().map(Vec::len).sum();
        w.raw("<details class=\"tx-backlinks-local\"><summary>");
        if zh {
            w.text(&format!("本页内部对象关联（{local_total} 项）"));
        } else {
            w.text(&format!("Intra-page relations ({local_total})"));
        }
        w.raw("</summary>\n");
        for (target, list) in &local_groups {
            w.raw("<div class=\"tx-backlink-group\" data-backlink-group=\"");
            w.attr_val(target);
            w.raw("\">\n<div class=\"tx-backlink-group-head\"><a class=\"tx-backlink-target-link\" href=\"#");
            w.attr_val(target);
            w.raw("\">");
            w.text(&format_target_label(config, resolved, target, zh));
            w.raw("</a><span class=\"tx-backlink-count\">");
            if zh {
                w.text(&format!("{} 项", list.len()));
            } else {
                w.text(&format!("{} items", list.len()));
            }
            w.raw("</span></div>\n<ul class=\"tx-backlinks-list\">\n");
            for bl in list {
                render_backlink_card(w, bl, page_path, previews, zh);
            }
            w.raw("</ul>\n</div>\n");
        }
        w.raw("</details>\n");
    }

    w.raw("</aside>\n");
}

/// Express a root-relative reader destination as a link from `from_page`.
/// Supply normalized publication paths without a leading slash. A target on the
/// same page becomes its fragment, or `#` when there is no fragment.
///
/// ```
/// use texel_render_html::relative_href;
/// let page = "chapters/ch-limits.html";
/// assert_eq!(relative_href(page, "chapters/ch-limits.html#sec-one"), "#sec-one");
/// assert_eq!(relative_href(page, "references.html#bib-a"), "../references.html#bib-a");
/// ```
pub fn relative_href(from_page: &str, target_root_href: &str) -> String {
    let (target_path, fragment) = match target_root_href.split_once('#') {
        Some((p, f)) => (p, Some(f)),
        None => (target_root_href, None),
    };
    if target_path == from_page {
        return match fragment {
            Some(f) => format!("#{f}"),
            None => "#".into(),
        };
    }
    let from_dir: Vec<&str> = from_page
        .rsplit_once('/')
        .map(|(dir, _)| dir.split('/').collect())
        .unwrap_or_default();
    let target_parts: Vec<&str> = target_path.split('/').collect();
    let mut common = 0;
    while common < from_dir.len()
        && common + 1 < target_parts.len()
        && from_dir[common] == target_parts[common]
    {
        common += 1;
    }
    let mut rel_parts: Vec<&str> = vec![".."; from_dir.len() - common];
    rel_parts.extend_from_slice(&target_parts[common..]);
    let mut out = rel_parts.join("/");
    if let Some(f) = fragment {
        out.push('#');
        out.push_str(f);
    }
    out
}

fn is_safe_url(url: &str) -> bool {
    let cleaned: String = url
        .chars()
        .filter(|c| !c.is_ascii_control() && !c.is_ascii_whitespace())
        .collect();
    if cleaned.is_empty() || cleaned.starts_with('#') {
        return true;
    }
    let first_delim = cleaned.find([':', '/', '?', '#']);
    if let Some(pos) = first_delim
        && cleaned.as_bytes()[pos] == b':'
    {
        let scheme = cleaned[..pos].to_ascii_lowercase();
        return matches!(scheme.as_str(), "http" | "https" | "mailto");
    }
    true
}

struct HtmlWriter {
    buf: String,
}

impl HtmlWriter {
    fn new() -> Self {
        Self { buf: String::new() }
    }
    fn raw(&mut self, s: &str) {
        self.buf.push_str(s);
    }
    fn text(&mut self, s: &str) {
        for ch in s.chars() {
            match ch {
                '&' => self.buf.push_str("&amp;"),
                '<' => self.buf.push_str("&lt;"),
                '>' => self.buf.push_str("&gt;"),
                _ => self.buf.push(ch),
            }
        }
    }
    fn attr_val(&mut self, s: &str) {
        for ch in s.chars() {
            match ch {
                '&' => self.buf.push_str("&amp;"),
                '<' => self.buf.push_str("&lt;"),
                '>' => self.buf.push_str("&gt;"),
                '"' => self.buf.push_str("&quot;"),
                _ => self.buf.push(ch),
            }
        }
    }
    fn finish(self) -> String {
        self.buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ships_light_dark_theme_assets_and_toggle() {
        let arts = assets::static_assets(false);
        let get = |p: &str| {
            let a = arts.iter().find(|a| a.path == p).expect(p);
            String::from_utf8(a.bytes.clone()).unwrap()
        };
        let css = get("assets/theme.css");
        assert!(css.contains("data-theme=dark") || css.contains("data-theme=\"dark\""));
        assert!(
            css.contains("prefers-color-scheme:dark") || css.contains("prefers-color-scheme: dark")
        );
        assert!(
            css.contains("--tx-p-blue-600:#2563eb") || css.contains("--tx-p-blue-600: #2563eb")
        );
        assert!(css.contains("--tx-bg:#0c0c0e") || css.contains("--tx-bg: #0c0c0e"));
        assert!(css.contains("data-font=serif") || css.contains("data-font=\"serif\""));
        let js = get("assets/theme.js");
        assert!(js.contains("tx-theme-change") && js.contains("localStorage"));
        assert!(js.contains("texel-font") && js.contains("tx-font-toggle"));
        let texel_js = get("assets/texel.js");
        assert!(texel_js.contains("https://cdn.jsdelivr.net/npm/mathjax@4.1.3"));
        assert!(texel_js.contains("https://cdn.jsdelivr.net/npm/@mathjax/mathjax-tex-font@4.1.3"));
        // KaTeX and MathJax runtimes are loaded from pinned CDN, not bundled locally.
        assert!(!arts.iter().any(|a| a.path.starts_with("assets/katex/")));
        assert!(!arts.iter().any(|a| a.path.starts_with("assets/mathjax/")));
        // The first-party graph renderer stays bundled locally.
        assert!(arts.iter().any(|a| a.path == "assets/graph-canvas.js"));
        let mut w = HtmlWriter::new();
        write_nav_tools(&mut w, ".", None, false);
        let tools_html = w.finish();
        assert!(tools_html.contains("tx-theme-toggle"));
        assert!(tools_html.contains("tx-font-toggle"));
    }

    #[test]
    fn url_scheme_filter_blocks_javascript_and_data() {
        assert!(is_safe_url("https://example.org/a"));
        assert!(is_safe_url("mailto:a@example.org"));
        assert!(is_safe_url("#sec-intro"));
        assert!(is_safe_url("../index.html"));
        assert!(!is_safe_url("javascript:alert(1)"));
        assert!(!is_safe_url("  JaVaScRiPt:alert(1)"));
        assert!(!is_safe_url("data:text/html,<script>alert(1)</script>"));
    }

    #[test]
    fn computes_exact_relative_hrefs_across_pages_and_anchors() {
        assert_eq!(
            relative_href("pages/sec-limit.html", "pages/sec-integral.html#thm-ftc"),
            "sec-integral.html#thm-ftc"
        );
        assert_eq!(
            relative_href(
                "pages/sec-limit.html",
                "pages/sec-limit.html#def-continuity"
            ),
            "#def-continuity"
        );
        assert_eq!(
            relative_href("pages/sec-limit.html", "chapters/ch-analysis.html"),
            "../chapters/ch-analysis.html"
        );
        assert_eq!(
            relative_href("index.html", "pages/sec-limit.html"),
            "pages/sec-limit.html"
        );
    }
}
