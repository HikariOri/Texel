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
pub(super) fn details(w: &mut HtmlWriter, m: &Publication) {
    img(w, &m.cover, "tx-cover");
    for s in [
        &m.subtitle,
        &m.authors.join(" · "),
        m.date.as_deref().unwrap_or_default(),
        &m.tags.join(" · "),
        &m.description,
    ] {
        if !s.is_empty() {
            w.raw("<p class=\"tx-meta\">");
            w.text(s);
            w.raw("</p>");
        }
    }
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
    let home = c
        .publication
        .as_ref()
        .ok_or_else(|| Box::new(Diagnostic::error("E0002", "Missing site", None)))?;
    let mut arts = assets::static_assets(&c.theme.name, false);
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
    );
    w.raw("<main class=\"tx-home\"><nav class=\"tx-nav\"><span>");
    img(&mut w, &home.appearance.logo, "tx-logo");
    w.text(&home.title);
    w.raw("</span>");
    for (article, id) in [(false, "Books"), (true, "Articles")] {
        if works.iter().any(|x| x.article == article) {
            w.raw("<a href=\"#");
            w.attr_val(id);
            w.raw("\">");
            w.text(id);
            w.raw("</a>");
        }
    }
    write_nav_tools(&mut w, ".", None, zh);
    w.raw("</nav>");
    img(&mut w, &home.appearance.banner, "tx-banner");
    w.raw("<h1>");
    w.text(&home.title);
    w.raw("</h1><p>");
    w.text(&home.description);
    w.raw("</p>");
    for (article, id) in [(false, "Books"), (true, "Articles")] {
        if !works.iter().any(|x| x.article == article) {
            continue;
        }
        w.raw("<h2 id=\"");
        w.attr_val(id);
        w.raw("\">");
        w.text(id);
        w.raw("</h2><div class=\"tx-");
        w.attr_val(id);
        w.raw("\">");
        for m in works.iter().filter(|x| x.article == article) {
            w.raw("<a class=\"tx-entry\" href=\"");
            w.attr_val(&m.prefix);
            w.raw("index.html\">");
            if let Some(cover) = &m.cover {
                w.raw("<img alt=\"\" src=\"");
                w.attr_val(&m.prefix);
                w.raw("assets/");
                w.attr_val(cover);
                w.raw("\">");
            } else if !article {
                w.raw("<span class=\"tx-jacket\">");
                w.text(&m.title);
                w.raw("<small>");
                w.text(&m.authors.join(", "));
                w.raw("</small></span>");
            }
            w.raw("<strong>");
            w.text(&m.title);
            w.raw("</strong>");
            if let Some(date) = &m.date {
                w.raw("<time>");
                w.text(date);
                w.raw("</time>");
            }
            w.raw("<p>");
            w.text(&m.description);
            w.raw("</p></a>");
        }
        w.raw("</div>");
    }
    w.raw("</main></body></html>");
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
