use super::*;
fn img(w: &mut HtmlWriter, id: &Option<String>, class: &str) {
    if let Some(id) = id {
        w.raw("<img alt=\"\" class=\"");
        w.attr_val(class);
        w.raw("\" src=\"assets/");
        w.attr_val(id);
        w.raw("\">");
    }
}
fn time(w: &mut HtmlWriter, date: &str) {
    w.raw("<time datetime=\"");
    w.attr_val(date);
    w.raw("\">");
    w.text(date);
    w.raw("</time>");
}
/// Subtitle, byline (authors, dates), tags and description shared by work pages and home entries.
fn metadata(w: &mut HtmlWriter, m: &Publication, zh: bool) {
    if !m.subtitle.is_empty() {
        w.raw("<p class=\"tx-subtitle\">");
        w.text(&m.subtitle);
        w.raw("</p>");
    }
    if !m.authors.is_empty() || m.date.is_some() || m.updated.is_some() {
        w.raw("<p class=\"tx-meta\">");
        let mut first = true;
        let mut sep = |w: &mut HtmlWriter| {
            if !std::mem::take(&mut first) {
                w.raw(" · ");
            }
        };
        if !m.authors.is_empty() {
            sep(w);
            w.raw("<span class=\"tx-authors\">");
            w.text(&m.authors.join(if zh { "、" } else { ", " }));
            w.raw("</span>");
        }
        if let Some(date) = &m.date {
            sep(w);
            time(w, date);
        }
        if let Some(updated) = &m.updated {
            sep(w);
            w.raw("<span class=\"tx-updated\">");
            w.text(if zh { "更新于 " } else { "Updated " });
            time(w, updated);
            w.raw("</span>");
        }
        w.raw("</p>");
    }
    if !m.tags.is_empty() {
        w.raw("<ul class=\"tx-tags\">");
        for tag in &m.tags {
            w.raw("<li>");
            w.text(tag);
            w.raw("</li>");
        }
        w.raw("</ul>");
    }
    if !m.description.is_empty() {
        w.raw("<p class=\"tx-description\">");
        w.text(&m.description);
        w.raw("</p>");
    }
}
pub(super) fn details(w: &mut HtmlWriter, m: &Publication, zh: bool) {
    img(w, &m.cover, "tx-cover");
    metadata(w, m, zh);
}
/// Writes the optional v2 footer, floating back-to-top button, then closes the document.
pub(super) fn close_page(w: &mut HtmlWriter, c: &Config) {
    if let Some(text) = c.publication.as_ref().and_then(|m| m.footer.as_ref()) {
        w.raw("<footer class=\"tx-footer\"><p>");
        w.text(text);
        w.raw("</p></footer>\n");
    }
    let zh = c.project.language.starts_with("zh");
    let ja = c.project.language.starts_with("ja");
    let label = if zh {
        "回到顶部"
    } else if ja {
        "トップへ戻る"
    } else {
        "Back to top"
    };
    w.raw("<button type=\"button\" class=\"tx-back-to-top\" aria-label=\"");
    w.attr_val(label);
    w.raw("\" hidden><span class=\"tx-btt-arrow\" aria-hidden=\"true\">↑</span><span class=\"tx-btt-pct\">0%</span></button>\n</body>\n</html>\n");
}
pub(super) fn sidebar_overview(w: &mut HtmlWriter, c: &Config, zh: bool) {
    let ja = c.project.language.starts_with("ja");
    w.raw("<div class=\"tx-sidebar-overview\">");
    if let Some(m) = &c.publication {
        if let Some(p) = &m.profile {
            img(w, &p.avatar, "tx-avatar");
            w.raw("<p class=\"tx-profile-name\">");
            w.text(&p.name);
            w.raw("</p>");
            if !p.bio.is_empty() {
                w.raw("<p class=\"tx-profile-bio\">");
                w.text(&p.bio);
                w.raw("</p>");
            }
        } else {
            w.raw("<p class=\"tx-profile-name\">");
            w.text(&c.project.title);
            w.raw("</p>");
            if !m.description.is_empty() {
                w.raw("<p class=\"tx-profile-bio\">");
                w.text(&m.description);
                w.raw("</p>");
            }
        }
        if let Some(stats) = m.site_stats {
            w.raw("<dl class=\"tx-site-stats\">");
            for (count, label) in [
                (
                    stats.books,
                    if zh {
                        "书籍"
                    } else if ja {
                        "書籍"
                    } else {
                        "Books"
                    },
                ),
                (
                    stats.articles,
                    if zh {
                        "文章"
                    } else if ja {
                        "記事"
                    } else {
                        "Posts"
                    },
                ),
                (
                    stats.tags,
                    if zh {
                        "标签"
                    } else if ja {
                        "タグ"
                    } else {
                        "Tags"
                    },
                ),
            ] {
                if count > 0 {
                    w.raw("<div><dt>");
                    w.text(label);
                    w.raw("</dt><dd>");
                    w.text(&count.to_string());
                    w.raw("</dd></div>");
                }
            }
            w.raw("</dl>");
        }
        if let Some(p) = &m.profile
            && !p.links.is_empty()
        {
            w.raw("<ul class=\"tx-links\">");
            for link in &p.links {
                w.raw("<li><a rel=\"me noopener\" href=\"");
                w.attr_val(&link.url);
                w.raw("\">");
                w.text(&link.label);
                w.raw("</a></li>");
            }
            w.raw("</ul>");
        }
    } else {
        w.raw("<p class=\"tx-profile-name\">");
        w.text(&c.project.title);
        w.raw("</p>");
    }
    w.raw("</div>");
}
fn profile(w: &mut HtmlWriter, p: &Profile) {
    w.raw("<section class=\"tx-profile\">");
    img(w, &p.avatar, "tx-avatar");
    w.raw("<div><p class=\"tx-profile-name\">");
    w.text(&p.name);
    w.raw("</p>");
    if !p.bio.is_empty() {
        w.raw("<p class=\"tx-profile-bio\">");
        w.text(&p.bio);
        w.raw("</p>");
    }
    if !p.links.is_empty() {
        w.raw("<ul class=\"tx-links\">");
        for link in &p.links {
            w.raw("<li><a rel=\"me noopener\" href=\"");
            w.attr_val(&link.url);
            w.raw("\">");
            w.text(&link.label);
            w.raw("</a></li>");
        }
        w.raw("</ul>");
    }
    w.raw("</div></section>");
}
pub(super) fn home(w: &mut HtmlWriter, c: &Config, root: &str) {
    if c.publication.as_ref().is_some_and(|m| !m.prefix.is_empty()) {
        w.raw("<a href=\"");
        w.attr_val(root);
        w.raw("/../../index.html\">");
        w.text(if c.project.language.starts_with("zh") {
            "首页"
        } else {
            "Home"
        });
        w.raw("</a> / ");
    }
}
pub(super) fn landing(
    c: &Config,
    works: &[Publication],
    graph: &Graph,
    search: &SearchIndex,
) -> DiagResult<Vec<Artifact>> {
    let zh = c.project.language.starts_with("zh");
    let mut w = HtmlWriter::new();
    let home = c.publication.as_ref().ok_or_else(|| {
        Box::new(Diagnostic::error(
            "E0002",
            tr!("缺少站点信息", "Missing site", "サイト情報がありません"),
            None,
        ))
    })?;
    let mut arts = assets::static_assets(false);
    let math = MathPageMeta {
        font: c.math.font,
        icon: home.appearance.favicon.as_deref(),
        renderer: &c.math.renderer,
        mode: c.math.mode,
        strict: c.math.strict,
        macros_json: "{}",
    };
    write_head(
        &mut w,
        &c.project.language,
        &home.title,
        "assets",
        ".",
        Some(math),
        false,
        "tx-shell-home",
    );
    w.raw("<header class=\"tx-topbar\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-brand\">");
    img(&mut w, &home.appearance.logo, "tx-logo");
    w.raw("<a class=\"tx-brand-title\" href=\"index.html\">");
    w.text(&home.title);
    w.raw("</a></span>");
    let books = if zh { "书籍" } else { "Books" };
    let articles = if home.blog_title.is_empty() {
        if zh { "文章" } else { "Articles" }
    } else {
        home.blog_title.as_str()
    };
    let groups = [(false, "books", books), (true, "articles", articles)];
    w.raw("<span class=\"tx-nav-links\">");
    for (article, id, label) in groups {
        if works.iter().any(|x| x.article == article) {
            w.raw("<a href=\"#");
            w.attr_val(id);
            w.raw("\">");
            w.text(label);
            w.raw("</a>");
        }
    }
    w.raw("</span>");
    write_nav_tools(&mut w, ".", None, zh);
    w.raw("</nav></header>\n<main class=\"tx-home\">");
    img(&mut w, &home.appearance.banner, "tx-banner");
    w.raw("<header class=\"tx-home-hero\"><h1>");
    w.text(&home.title);
    w.raw("</h1>");
    if !home.description.is_empty() {
        w.raw("<p class=\"tx-home-desc\">");
        w.text(&home.description);
        w.raw("</p>");
    }
    w.raw("</header>");
    if let Some(p) = &home.profile {
        profile(&mut w, p);
    }
    for (article, id, label) in groups {
        if !works.iter().any(|x| x.article == article) {
            continue;
        }
        w.raw("<section class=\"tx-home-section\"><h2 id=\"");
        w.attr_val(id);
        w.raw("\">");
        w.text(label);
        w.raw("</h2><ul class=\"tx-");
        w.attr_val(id);
        w.raw("\">");
        for m in works.iter().filter(|x| x.article == article) {
            w.raw("<li class=\"tx-home-item\"><a class=\"tx-entry\" href=\"");
            w.attr_val(&m.prefix);
            w.raw("index.html\">");
            if let Some(cover) = &m.cover {
                w.raw("<img alt=\"\" src=\"");
                w.attr_val(&m.prefix);
                w.raw("assets/");
                w.attr_val(cover);
                w.raw("\">");
            }
            w.text(&m.title);
            w.raw("</a>");
            metadata(&mut w, m, zh);
            w.raw("</li>");
        }
        w.raw("</ul></section>");
    }
    w.raw("</main>\n");
    close_page(&mut w, c);
    for (path, bytes) in [
        ("index.html", w.finish().into_bytes()),
        ("graph.html", render_graph_page(c, &math, zh).into_bytes()),
        (
            "assets/graph-data.js",
            js_global_bytes("TEXEL_GRAPH", &serde_json::json!(graph).to_string()),
        ),
        (
            "assets/search-data.js",
            js_global_bytes("TEXEL_SEARCH", &serde_json::json!(search).to_string()),
        ),
    ] {
        arts.push(Artifact {
            path: path.into(),
            bytes,
        })
    }
    Ok(arts)
}
