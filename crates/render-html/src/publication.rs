use super::*;
use std::collections::BTreeMap;

fn img(w: &mut HtmlWriter, id: &Option<String>, class: &str) {
    img_with_prefix(w, id, class, "assets/");
}
fn img_with_prefix(w: &mut HtmlWriter, id: &Option<String>, class: &str, assets_prefix: &str) {
    if let Some(id) = id {
        w.raw("<img alt=\"\" class=\"");
        w.attr_val(class);
        w.raw("\" src=\"");
        w.attr_val(assets_prefix);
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
fn format_grouped_int(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (idx, ch) in digits.chars().enumerate() {
        let rem = digits.len() - idx;
        if idx > 0 && rem.is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
pub(super) fn reading_stats(w: &mut HtmlWriter, m: &Publication, lang: &str) {
    let (Some(words), Some(minutes)) = (m.word_count, m.reading_minutes) else {
        return;
    };
    if words == 0 || minutes == 0 {
        return;
    }
    let formatted = format_grouped_int(words);
    w.raw("<p class=\"tx-reading-stats\">");
    if lang.starts_with("zh") {
        w.text(&format!("约 {formatted} 字 · {minutes} 分钟"));
    } else if lang.starts_with("ja") {
        w.text(&format!("約 {formatted} 文字 · {minutes} 分"));
    } else {
        w.text(&format!("{formatted} words · {minutes} min read"));
    }
    w.raw("</p>");
}
pub(super) fn tag_slug(tag: &str) -> String {
    let digest = sha256_str(tag.as_bytes());
    let ascii: String = tag
        .chars()
        .filter_map(|c| {
            if c.is_ascii_alphanumeric() {
                Some(c.to_ascii_lowercase())
            } else if c == '-' || c == '_' || c.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect();
    let trimmed = ascii.trim_matches('-');
    if trimmed.is_empty() {
        format!("tag-{}", &digest[..8])
    } else {
        format!("tag-{trimmed}-{}", &digest[..6])
    }
}
/// Computes the relative path to the tags index (`tags/index.html` in a site, or `tags.html` in a standalone book).
pub(super) fn tags_page_href_for_work(m: &Publication, depth_in_work: usize) -> Option<String> {
    if !m.has_tags {
        return None;
    }
    if !m.prefix.is_empty() {
        let up = "../".repeat(depth_in_work + m.prefix.matches('/').count());
        Some(format!("{up}tags/index.html"))
    } else if !m.is_single_page() {
        let up = "../".repeat(depth_in_work);
        Some(format!("{up}tags.html"))
    } else {
        None
    }
}
/// Renders a list of tag chips, linking each to `<tags_page_href>#<slug>` when available.
pub(super) fn render_tag_list(
    w: &mut HtmlWriter,
    tags: &[String],
    tags_page_href: Option<&str>,
    extra_class: Option<&str>,
) {
    if tags.is_empty() {
        return;
    }
    w.raw("<ul class=\"tx-tags");
    if let Some(cls) = extra_class {
        w.raw(" ");
        w.raw(cls);
    }
    w.raw("\">");
    for tag in tags {
        if let Some(href) = tags_page_href {
            w.raw("<li><a href=\"");
            w.attr_val(href);
            w.raw("#");
            w.attr_val(&tag_slug(tag));
            w.raw("\">");
            w.text(tag);
            w.raw("</a></li>");
        } else {
            w.raw("<li>");
            w.text(tag);
            w.raw("</li>");
        }
    }
    w.raw("</ul>");
}
/// Subtitle, byline (authors, dates), tags and description shared by work pages and home entries.
fn metadata(w: &mut HtmlWriter, m: &Publication, zh: bool, tags_page_href: Option<&str>) {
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
    render_tag_list(w, &m.tags, tags_page_href, None);
    if !m.description.is_empty() {
        w.raw("<p class=\"tx-description\">");
        w.text(&m.description);
        w.raw("</p>");
    }
}
fn linked_tags(w: &mut HtmlWriter, tags: &[String], tags_page_href: &str) {
    render_tag_list(w, tags, Some(tags_page_href), None);
}
pub(super) fn details(w: &mut HtmlWriter, m: &Publication, lang: &str) {
    let zh = lang.starts_with("zh");
    let tags_href = tags_page_href_for_work(m, 0);
    img(w, &m.cover, "tx-cover");
    metadata(w, m, zh, tags_href.as_deref());
    reading_stats(w, m, lang);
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
fn sidebar_overview_with_assets(
    w: &mut HtmlWriter,
    c: &Config,
    zh: bool,
    assets_prefix: &str,
    quick_links: &[(&str, &str)],
) {
    let ja = c.project.language.starts_with("ja");
    w.raw("<div class=\"tx-sidebar-overview\">");
    if let Some(m) = &c.publication {
        if let Some(p) = &m.profile {
            img_with_prefix(w, &p.avatar, "tx-avatar", assets_prefix);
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
        if !quick_links.is_empty() {
            w.raw("<nav class=\"tx-sidebar-quicklinks\">");
            for (href, label) in quick_links {
                w.raw("<a href=\"");
                w.attr_val(href);
                w.raw("\">");
                w.text(label);
                w.raw("</a>");
            }
            w.raw("</nav>");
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
pub(super) fn sidebar_overview(w: &mut HtmlWriter, c: &Config, zh: bool) {
    sidebar_overview_with_assets(w, c, zh, "assets/", &[]);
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
    if let Some(m) = c.publication.as_ref()
        && !m.prefix.is_empty()
    {
        let up = "../".repeat(m.prefix.matches('/').count());
        let href = if root == "." {
            format!("{up}index.html")
        } else {
            format!("{root}/{up}index.html")
        };
        w.raw("<a href=\"");
        w.attr_val(&href);
        w.raw("\">");
        w.text(if c.project.language.starts_with("zh") {
            "首页"
        } else if c.project.language.starts_with("ja") {
            "ホーム"
        } else {
            "Home"
        });
        w.raw("</a> / ");
    }
}

fn is_external_href(href: &str) -> bool {
    ["https://", "http://", "mailto:"]
        .iter()
        .any(|s| href.len() > s.len() && href[..s.len()].eq_ignore_ascii_case(s))
}

fn write_custom_nav(w: &mut HtmlWriter, items: &[NavItem], current_page: &str) {
    for item in items {
        if is_external_href(&item.href) {
            w.raw("<a rel=\"noopener\" href=\"");
            w.attr_val(&item.href);
            w.raw("\">");
            w.text(&item.label);
            w.raw("</a>");
        } else if item.href.starts_with('#') {
            let href = if current_page == "index.html" {
                item.href.clone()
            } else {
                format!("{}{}", relative_href(current_page, "index.html"), item.href)
            };
            w.raw("<a href=\"");
            w.attr_val(&href);
            w.raw("\">");
            w.text(&item.label);
            w.raw("</a>");
        } else {
            let active = item.href == current_page;
            let href = sidebar_href(current_page, &item.href);
            w.raw("<a");
            if active {
                w.raw(" class=\"is-active\" aria-current=\"page\"");
            }
            w.raw(" href=\"");
            w.attr_val(&href);
            w.raw("\">");
            w.text(&item.label);
            w.raw("</a>");
        }
    }
}

pub(super) fn write_site_topbar(
    w: &mut HtmlWriter,
    c: &Config,
    meta: &Publication,
    current_page: &str,
    root_prefix: &str,
    assets_prefix: &str,
    zh: bool,
) {
    let ja = c.project.language.starts_with("ja");
    let home_href = sidebar_href(current_page, "index.html");
    let books_label = if zh {
        "书籍"
    } else if ja {
        "書籍"
    } else {
        "Books"
    };
    let articles_label = if meta.blog_title.is_empty() {
        if zh {
            "文章"
        } else if ja {
            "記事"
        } else {
            "Articles"
        }
    } else {
        meta.blog_title.as_str()
    };
    let archives_label = if zh {
        "归档"
    } else if ja {
        "アーカイブ"
    } else {
        "Archives"
    };
    let tags_label = if zh {
        "标签"
    } else if ja {
        "タグ"
    } else {
        "Tags"
    };
    let home_label = if zh {
        "首页"
    } else if ja {
        "ホーム"
    } else {
        "Home"
    };
    let site_title = if !meta.site_title.is_empty() {
        &meta.site_title
    } else {
        &meta.title
    };

    w.raw("<header class=\"tx-topbar\"><nav class=\"tx-nav tx-topbar-inner\"><span class=\"tx-brand\">");
    img_with_prefix(w, &meta.appearance.logo, "tx-logo", assets_prefix);
    w.raw("<a class=\"tx-brand-title\" href=\"");
    w.attr_val(&home_href);
    w.raw("\">");
    w.text(site_title);
    w.raw("</a></span><span class=\"tx-nav-links\">");

    if !meta.nav.is_empty() {
        write_custom_nav(w, &meta.nav, current_page);
    } else {
        let mut links: Vec<(String, &str, bool)> =
            vec![(home_href.clone(), home_label, current_page == "index.html")];
        if meta.has_books {
            links.push((
                sidebar_href(current_page, "books/index.html"),
                books_label,
                current_page == "books/index.html",
            ));
        }
        if meta.has_articles {
            links.push((
                sidebar_href(current_page, "blog/index.html"),
                articles_label,
                current_page == "blog/index.html",
            ));
            links.push((
                sidebar_href(current_page, "blog/archives/index.html"),
                archives_label,
                current_page == "blog/archives/index.html",
            ));
        }
        if meta.has_tags {
            links.push((
                sidebar_href(current_page, "tags/index.html"),
                tags_label,
                current_page == "tags/index.html",
            ));
        }
        if meta.has_about {
            links.push((
                sidebar_href(current_page, "about/index.html"),
                meta.about_title.as_str(),
                current_page == "about/index.html",
            ));
        }
        for (href, label, active) in links {
            w.raw("<a");
            if active {
                w.raw(" class=\"is-active\" aria-current=\"page\"");
            }
            w.raw(" href=\"");
            w.attr_val(&href);
            w.raw("\">");
            w.text(label);
            w.raw("</a>");
        }
    }

    w.raw("</span>");
    write_nav_tools(w, root_prefix, None, zh);
    w.raw("</nav></header>\n");
}

fn render_books_page(
    c: &Config,
    home: &Publication,
    books: &[&Publication],
    math: MathPageMeta<'_>,
    zh: bool,
) -> String {
    let ja = c.project.language.starts_with("ja");
    let heading = if zh {
        "书籍"
    } else if ja {
        "書籍"
    } else {
        "Books"
    };
    let title = format!("{heading} — {}", home.title);
    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &c.project.language,
        &title,
        "../assets",
        "..",
        Some(math),
        false,
        "tx-shell-home",
    );
    write_site_topbar(&mut w, c, home, "books/index.html", "..", "../assets/", zh);
    w.raw("<main class=\"tx-home\"><header class=\"tx-home-hero\"><h1>");
    w.text(heading);
    w.raw("</h1></header><section class=\"tx-home-section\"><ul class=\"tx-books\">");
    for m in books {
        let entry_href = relative_href("books/index.html", &format!("{}index.html", m.prefix));
        w.raw("<li class=\"tx-home-item\"><a class=\"tx-entry\" href=\"");
        w.attr_val(&entry_href);
        w.raw("\">");
        if let Some(cover) = &m.cover {
            let cover_href =
                relative_href("books/index.html", &format!("{}assets/{cover}", m.prefix));
            w.raw("<img alt=\"\" src=\"");
            w.attr_val(&cover_href);
            w.raw("\">");
        }
        w.text(&m.title);
        w.raw("</a>");
        metadata(&mut w, m, zh, home.has_tags.then_some("../tags/index.html"));
        w.raw("</li>");
    }
    w.raw("</ul></section></main>\n");
    close_page(&mut w, c);
    w.finish()
}

fn render_blog_page(
    c: &Config,
    home: &Publication,
    articles: &[&Publication],
    math: MathPageMeta<'_>,
    zh: bool,
) -> String {
    let ja = c.project.language.starts_with("ja");
    let heading = if home.blog_title.is_empty() {
        if zh {
            "文章"
        } else if ja {
            "記事"
        } else {
            "Blog"
        }
    } else {
        home.blog_title.as_str()
    };
    let archives_label = if zh {
        "归档"
    } else if ja {
        "アーカイブ"
    } else {
        "Archives"
    };
    let tags_label = if zh {
        "标签"
    } else if ja {
        "タグ"
    } else {
        "Tags"
    };
    let title = format!("{heading} — {}", home.title);
    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &c.project.language,
        &title,
        "../assets",
        "..",
        Some(math),
        false,
        "tx-shell-post",
    );
    write_site_topbar(&mut w, c, home, "blog/index.html", "..", "../assets/", zh);
    w.raw("<div class=\"tx-post-layout\">\n<aside class=\"tx-post-sidebar\"><div class=\"tx-post-sidebar-card\">");
    sidebar_overview_with_assets(
        &mut w,
        c,
        zh,
        "../assets/",
        &[
            ("archives/index.html", archives_label),
            ("../tags/index.html", tags_label),
        ],
    );
    w.raw("</div></aside>\n<main class=\"tx-post-main\">\n<div class=\"tx-blog-feed\">\n");
    for m in articles {
        let entry_href = relative_href("blog/index.html", &format!("{}index.html", m.prefix));
        w.raw("<article class=\"tx-post-card tx-feed-card\"><h2><a class=\"tx-entry\" href=\"");
        w.attr_val(&entry_href);
        w.raw("\">");
        w.text(&m.title);
        w.raw("</a></h2>");
        if !m.authors.is_empty() || m.date.is_some() || m.updated.is_some() {
            w.raw("<p class=\"tx-meta\">");
            let mut first = true;
            let mut sep = |w: &mut HtmlWriter| {
                if !std::mem::take(&mut first) {
                    w.raw(" · ");
                }
            };
            if !m.authors.is_empty() {
                sep(&mut w);
                w.raw("<span class=\"tx-authors\">");
                w.text(&m.authors.join(if zh { "、" } else { ", " }));
                w.raw("</span>");
            }
            if let Some(date) = &m.date {
                sep(&mut w);
                time(&mut w, date);
            }
            if let Some(updated) = &m.updated {
                sep(&mut w);
                w.raw("<span class=\"tx-updated\">");
                w.text(if zh { "更新于 " } else { "Updated " });
                time(&mut w, updated);
                w.raw("</span>");
            }
            w.raw("</p>");
        }
        reading_stats(&mut w, m, &c.project.language);
        if !m.description.is_empty() {
            w.raw("<p class=\"tx-description\">");
            w.text(&m.description);
            w.raw("</p>");
        }
        linked_tags(&mut w, &m.tags, "../tags/index.html");
        w.raw("</article>\n");
    }
    w.raw("</div>\n</main>\n</div>\n");
    close_page(&mut w, c);
    w.finish()
}

fn render_archives_page(
    c: &Config,
    home: &Publication,
    articles: &[&Publication],
    math: MathPageMeta<'_>,
    zh: bool,
) -> String {
    let ja = c.project.language.starts_with("ja");
    let heading = if zh {
        "归档"
    } else if ja {
        "アーカイブ"
    } else {
        "Archives"
    };
    let undated_label = if zh {
        "未标日期"
    } else if ja {
        "日付なし"
    } else {
        "Undated"
    };
    let blog_label = if home.blog_title.is_empty() {
        if zh {
            "文章"
        } else if ja {
            "記事"
        } else {
            "Blog"
        }
    } else {
        home.blog_title.as_str()
    };
    let tags_label = if zh {
        "标签"
    } else if ja {
        "タグ"
    } else {
        "Tags"
    };
    let title = format!("{heading} — {}", home.title);
    let mut by_year: BTreeMap<String, Vec<&Publication>> = BTreeMap::new();
    let mut undated: Vec<&Publication> = Vec::new();
    for &m in articles {
        if let Some(date) = &m.date
            && let Some(year) = date.get(..4)
        {
            by_year.entry(year.to_string()).or_default().push(m);
        } else {
            undated.push(m);
        }
    }

    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &c.project.language,
        &title,
        "../../assets",
        "../..",
        Some(math),
        false,
        "tx-shell-post",
    );
    write_site_topbar(
        &mut w,
        c,
        home,
        "blog/archives/index.html",
        "../..",
        "../../assets/",
        zh,
    );
    w.raw("<div class=\"tx-post-layout\">\n<aside class=\"tx-post-sidebar\"><div class=\"tx-post-sidebar-card\">");
    sidebar_overview_with_assets(
        &mut w,
        c,
        zh,
        "../../assets/",
        &[
            ("../index.html", blog_label),
            ("../../tags/index.html", tags_label),
        ],
    );
    w.raw("</div></aside>\n<main class=\"tx-post-main\">\n<article class=\"tx-post-card\"><h1>");
    w.text(heading);
    w.raw("</h1>\n");

    let write_group = |w: &mut HtmlWriter, label: &str, items: &[&Publication]| {
        w.raw("<section class=\"tx-archive-group\"><h2 class=\"tx-archive-year\">");
        w.text(label);
        w.raw("</h2><ul class=\"tx-archive-list\">");
        for m in items {
            let href = relative_href(
                "blog/archives/index.html",
                &format!("{}index.html", m.prefix),
            );
            w.raw("<li class=\"tx-archive-row\"><span class=\"tx-archive-date\">");
            if let Some(date) = &m.date {
                let short = date.get(5..).unwrap_or(date);
                w.raw("<time datetime=\"");
                w.attr_val(date);
                w.raw("\">");
                w.text(short);
                w.raw("</time>");
            } else {
                w.raw("—");
            }
            w.raw("</span><div class=\"tx-archive-body\"><a class=\"tx-entry\" href=\"");
            w.attr_val(&href);
            w.raw("\">");
            w.text(&m.title);
            w.raw("</a>");
            if let Some(updated) = &m.updated {
                w.raw("<span class=\"tx-updated tx-archive-updated\">");
                w.text(if zh { "更新于 " } else { "Updated " });
                time(w, updated);
                w.raw("</span>");
            }
            linked_tags(w, &m.tags, "../../tags/index.html");
            w.raw("</div></li>");
        }
        w.raw("</ul></section>\n");
    };

    for (year, items) in by_year.iter().rev() {
        write_group(&mut w, year, items);
    }
    if !undated.is_empty() {
        write_group(&mut w, undated_label, &undated);
    }

    w.raw("</article>\n</main>\n</div>\n");
    close_page(&mut w, c);
    w.finish()
}

#[derive(Clone, Copy)]
enum TagKind {
    Book,
    Chapter,
    Article,
}

struct TagEntry {
    kind: TagKind,
    href: String,
    title: String,
    context: Option<String>,
    date: Option<String>,
}

fn format_chapter_label(number: Option<&str>, title: &str, zh: bool, ja: bool) -> String {
    match number {
        Some(n) if zh => format!("第 {n} 章 {title}"),
        Some(n) if ja => format!("第 {n} 章 {title}"),
        Some(n) => format!("Chapter {n} {title}"),
        None => title.to_string(),
    }
}

fn render_tags_page(
    c: &Config,
    home: &Publication,
    books: &[&Publication],
    articles: &[&Publication],
    math: MathPageMeta<'_>,
    zh: bool,
) -> String {
    let ja = c.project.language.starts_with("ja");
    let heading = if zh {
        "标签"
    } else if ja {
        "タグ"
    } else {
        "Tags"
    };
    let books_label = if zh {
        "书籍"
    } else if ja {
        "書籍"
    } else {
        "Books"
    };
    let blog_label = if home.blog_title.is_empty() {
        if zh {
            "文章"
        } else if ja {
            "記事"
        } else {
            "Blog"
        }
    } else {
        home.blog_title.as_str()
    };
    let archives_label = if zh {
        "归档"
    } else if ja {
        "アーカイブ"
    } else {
        "Archives"
    };
    let title = format!("{heading} — {}", home.title);
    let mut by_tag: BTreeMap<String, Vec<TagEntry>> = BTreeMap::new();
    for &b in books {
        let book_href = relative_href("tags/index.html", &format!("{}index.html", b.prefix));
        for tag in &b.tags {
            by_tag.entry(tag.clone()).or_default().push(TagEntry {
                kind: TagKind::Book,
                href: book_href.clone(),
                title: b.title.clone(),
                context: None,
                date: b.date.clone(),
            });
        }
        for ch in &b.tagged_chapters {
            let ch_href = relative_href(
                "tags/index.html",
                &format!("{}chapters/{}.html", b.prefix, ch.id),
            );
            let ch_title = format_chapter_label(ch.number.as_deref(), &ch.title, zh, ja);
            for tag in &ch.tags {
                by_tag.entry(tag.clone()).or_default().push(TagEntry {
                    kind: TagKind::Chapter,
                    href: ch_href.clone(),
                    title: ch_title.clone(),
                    context: Some(b.title.clone()),
                    date: None,
                });
            }
        }
    }
    for &m in articles {
        let art_href = relative_href("tags/index.html", &format!("{}index.html", m.prefix));
        for tag in &m.tags {
            by_tag.entry(tag.clone()).or_default().push(TagEntry {
                kind: TagKind::Article,
                href: art_href.clone(),
                title: m.title.clone(),
                context: None,
                date: m.date.clone(),
            });
        }
    }

    let mut side_links: Vec<(&str, &str)> = Vec::new();
    if home.has_books {
        side_links.push(("../books/index.html", books_label));
    }
    if home.has_articles {
        side_links.push(("../blog/index.html", blog_label));
        side_links.push(("../blog/archives/index.html", archives_label));
    }

    let mut w = HtmlWriter::new();
    write_head(
        &mut w,
        &c.project.language,
        &title,
        "../assets",
        "..",
        Some(math),
        false,
        "tx-shell-post",
    );
    write_site_topbar(&mut w, c, home, "tags/index.html", "..", "../assets/", zh);
    w.raw("<div class=\"tx-post-layout\">\n<aside class=\"tx-post-sidebar\"><div class=\"tx-post-sidebar-card\">");
    sidebar_overview_with_assets(&mut w, c, zh, "../assets/", &side_links);
    w.raw("</div></aside>\n<main class=\"tx-post-main\">\n<article class=\"tx-post-card\"><h1>");
    w.text(heading);
    w.raw("</h1>\n");

    if by_tag.is_empty() {
        w.raw("<p class=\"tx-description\">");
        w.text(if zh {
            "暂无标签。"
        } else if ja {
            "タグはまだありません。"
        } else {
            "No tags yet."
        });
        w.raw("</p>\n");
    } else {
        w.raw("<nav class=\"tx-tag-cloud\" aria-label=\"");
        w.attr_val(heading);
        w.raw("\">");
        for (tag, items) in &by_tag {
            let slug = tag_slug(tag);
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
            let slug = tag_slug(tag);
            w.raw("<section class=\"tx-tag-section\" id=\"");
            w.attr_val(&slug);
            w.raw("\"><h2>");
            w.text(tag);
            w.raw("</h2><ul class=\"tx-archive-list\">");
            for item in items {
                let (kind_cls, kind_label) = match item.kind {
                    TagKind::Book => (
                        "tx-tag-kind-book",
                        if zh {
                            "书籍"
                        } else if ja {
                            "書籍"
                        } else {
                            "Book"
                        },
                    ),
                    TagKind::Chapter => (
                        "tx-tag-kind-chapter",
                        if zh {
                            "章节"
                        } else if ja {
                            "章"
                        } else {
                            "Chapter"
                        },
                    ),
                    TagKind::Article => (
                        "tx-tag-kind-article",
                        if zh {
                            "文章"
                        } else if ja {
                            "記事"
                        } else {
                            "Post"
                        },
                    ),
                };
                w.raw("<li class=\"tx-archive-row\"><span class=\"tx-archive-date\"><span class=\"tx-tag-kind ");
                w.raw(kind_cls);
                w.raw("\">");
                w.text(kind_label);
                w.raw("</span></span><div class=\"tx-archive-body\"><a class=\"tx-entry\" href=\"");
                w.attr_val(&item.href);
                w.raw("\">");
                w.text(&item.title);
                w.raw("</a>");
                if let Some(ctx) = &item.context {
                    w.raw("<span class=\"tx-tag-context\">");
                    if zh || ja {
                        w.text(&format!("《{ctx}》"));
                    } else {
                        w.text(ctx);
                    }
                    w.raw("</span>");
                }
                if let Some(date) = &item.date {
                    w.raw("<span class=\"tx-archive-updated\">");
                    time(&mut w, date);
                    w.raw("</span>");
                }
                w.raw("</div></li>");
            }
            w.raw("</ul></section>\n");
        }
    }

    w.raw("</article>\n</main>\n</div>\n");
    close_page(&mut w, c);
    w.finish()
}

pub(super) fn landing(
    c: &Config,
    works: &[Publication],
    graph: &Graph,
    search: &SearchIndex,
) -> DiagResult<Vec<Artifact>> {
    let zh = c.project.language.starts_with("zh");
    let ja = c.project.language.starts_with("ja");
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
    let book_works: Vec<&Publication> = works.iter().filter(|x| !x.article && !x.about).collect();
    let article_works: Vec<&Publication> = works.iter().filter(|x| x.article).collect();
    let books_label = if zh {
        "书籍"
    } else if ja {
        "書籍"
    } else {
        "Books"
    };
    let articles_label = if home.blog_title.is_empty() {
        if zh {
            "文章"
        } else if ja {
            "記事"
        } else {
            "Articles"
        }
    } else {
        home.blog_title.as_str()
    };
    let graph_label = if zh {
        "知识图谱"
    } else if ja {
        "ナレッジグラフ"
    } else {
        "Knowledge Graph"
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
    write_site_topbar(&mut w, c, home, "index.html", ".", "assets/", zh);
    w.raw("<main class=\"tx-home\">");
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

    w.raw("<nav class=\"tx-home-portals\" aria-label=\"");
    w.attr_val(if zh {
        "站点栏目"
    } else if ja {
        "サイトセクション"
    } else {
        "Site Sections"
    });
    w.raw("\">");
    if !book_works.is_empty() {
        w.raw("<a class=\"tx-portal-card\" href=\"books/index.html\"><span class=\"tx-portal-title\">");
        w.text(books_label);
        w.raw("</span><span class=\"tx-portal-meta\">");
        let count = book_works.len();
        if zh {
            w.text(&format!("{count} 部作品"));
        } else if ja {
            w.text(&format!("{count} 冊"));
        } else {
            w.text(&format!(
                "{count} {}",
                if count == 1 { "book" } else { "books" }
            ));
        }
        w.raw("</span></a>");
    }
    if !article_works.is_empty() {
        w.raw(
            "<a class=\"tx-portal-card\" href=\"blog/index.html\"><span class=\"tx-portal-title\">",
        );
        w.text(articles_label);
        w.raw("</span><span class=\"tx-portal-meta\">");
        let count = article_works.len();
        if zh {
            w.text(&format!("{count} 篇文章"));
        } else if ja {
            w.text(&format!("{count} 件の記事"));
        } else {
            w.text(&format!(
                "{count} {}",
                if count == 1 { "post" } else { "posts" }
            ));
        }
        w.raw("</span></a>");
    }
    if home.has_about {
        w.raw("<a class=\"tx-portal-card\" href=\"about/index.html\"><span class=\"tx-portal-title\">");
        w.text(&home.about_title);
        w.raw("</span><span class=\"tx-portal-meta\">");
        w.text(if zh {
            "站点与作者介绍"
        } else if ja {
            "サイトと著者について"
        } else {
            "Profile & notes"
        });
        w.raw("</span></a>");
    }
    w.raw("<a class=\"tx-portal-card\" href=\"graph.html\"><span class=\"tx-portal-title\">");
    w.text(graph_label);
    w.raw("</span><span class=\"tx-portal-meta\">");
    w.text(if zh {
        "概念依赖与反链视图"
    } else if ja {
        "概念リンクとバックリンク"
    } else {
        "Interactive concept graph"
    });
    w.raw("</span></a></nav></main>\n");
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

    if !book_works.is_empty() {
        arts.push(Artifact {
            path: "books/index.html".into(),
            bytes: render_books_page(c, home, &book_works, math, zh).into_bytes(),
        });
    }
    if !article_works.is_empty() {
        arts.push(Artifact {
            path: "blog/index.html".into(),
            bytes: render_blog_page(c, home, &article_works, math, zh).into_bytes(),
        });
        arts.push(Artifact {
            path: "blog/archives/index.html".into(),
            bytes: render_archives_page(c, home, &article_works, math, zh).into_bytes(),
        });
    }
    if home.has_tags {
        arts.push(Artifact {
            path: "tags/index.html".into(),
            bytes: render_tags_page(c, home, &book_works, &article_works, math, zh).into_bytes(),
        });
    }
    Ok(arts)
}
