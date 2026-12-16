//! Explicit v2 manifests. Paths stay relative to the trust root throughout lowering.
use super::*;
use crate::chapters::{ChapterInput, Outlines, PartInput};
use std::collections::BTreeSet;
use toml::{Table, Value};

/// V2 work filter. The default selects the whole publication. Choose at most one
/// of `book`, nonempty `articles` and `all_blogs`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildSelection {
    /// Publish the book with this work ID.
    pub book: Option<String>,
    /// Publish these article IDs.
    pub articles: Vec<String>,
    /// Select all articles without selecting books.
    pub all_blogs: bool,
    /// Optional project-relative destination, overriding the selection default.
    pub output: Option<String>,
}
impl BuildSelection {
    fn full(&self) -> bool {
        self.book.is_none() && !self.all_blogs && self.articles.is_empty()
    }
    fn includes(&self, p: &Publication) -> bool {
        if p.about {
            return self.full();
        }
        self.full()
            || if p.article {
                self.all_blogs || self.articles.contains(&p.id)
            } else {
                self.book.as_ref() == Some(&p.id)
            }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Registration {
    id: String,
    path: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BlogPath {
    path: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Blog {
    title: String,
    #[serde(default)]
    collection: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Posts {
    schema_version: u32,
    blog: Blog,
    #[serde(default)]
    articles: Vec<Article>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Article {
    id: String,
    title: String,
    source: String,
    date: Option<String>,
    updated: Option<String>,
    summary: Option<String>,
    cover: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    authors: Vec<String>,
    author: Option<String>,
    bibliography: Option<Table>,
    math: Option<Table>,
    theme: Option<Table>,
    table: Option<Table>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BookInfo {
    id: String,
    title: String,
    subtitle: Option<String>,
    description: Option<String>,
    cover: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    authors: Vec<String>,
    date: Option<String>,
    updated: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Volume {
    schema_version: u32,
    book: BookInfo,
    #[serde(default)]
    parts: Vec<PartInput>,
    #[serde(default)]
    chapters: Vec<ChapterInput>,
    #[serde(default)]
    appendices: Vec<Section>,
    bibliography: Option<Table>,
    math: Option<Table>,
    theme: Option<Table>,
    table: Option<Table>,
    numbering: Option<Table>,
}
fn bad(msg: &str) -> Box<Diagnostic> {
    Box::new(Diagnostic::error("E0002", msg, None))
}
/// Trims tags, rejects blank entries, and deduplicates while preserving declaration order.
pub(super) fn normalize_tags(tags: Vec<String>) -> DiagResult<Vec<String>> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(tags.len());
    for raw in tags {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(bad(tr!(
                "tags 中不能包含空标签",
                "tags cannot contain empty entries",
                "tags に空のタグは指定できません"
            )));
        }
        if seen.insert(trimmed.to_string()) {
            out.push(trimmed.to_string());
        }
    }
    Ok(out)
}
/// Accepts only quoted calendar dates (`YYYY-MM-DD`).
fn check_date(date: Option<&String>) -> DiagResult<()> {
    if let Some(date) = date {
        let d = date.parse::<toml::value::Datetime>().map_err(|_| {
            bad(tr!(
                "日期格式应为 YYYY-MM-DD",
                "Use YYYY-MM-DD for dates",
                "日付は YYYY-MM-DD 形式にしてください"
            ))
        })?;
        if d.time.is_some() || d.offset.is_some() || d.date.is_none() || date.len() != 10 {
            return Err(bad(tr!(
                "日期格式应为 YYYY-MM-DD",
                "Use YYYY-MM-DD for dates",
                "日付は YYYY-MM-DD 形式にしてください"
            )));
        }
    }
    Ok(())
}
fn check_profile(p: &Profile) -> DiagResult<()> {
    if p.name.trim().is_empty() {
        return Err(bad(tr!(
            "profile.name 不能为空",
            "profile.name cannot be empty",
            "profile.name は空にできません"
        )));
    }
    for link in &p.links {
        let url = link.url.trim();
        let scheme_ok = ["https://", "http://", "mailto:"]
            .iter()
            .any(|s| url.len() > s.len() && url[..s.len()].eq_ignore_ascii_case(s));
        if link.label.trim().is_empty()
            || !scheme_ok
            || url != link.url
            || url.chars().any(char::is_control)
        {
            return Err(bad(tr!(
                "profile.links 需要非空 label，url 仅支持 https、http 或 mailto",
                "Each profile.links entry needs a nonempty label and an https, http or mailto URL",
                "profile.links には空でない label と https、http、mailto のいずれかの URL が必要です"
            )));
        }
    }
    Ok(())
}
fn check_nav(items: &[NavItem]) -> DiagResult<()> {
    for item in items {
        let href = item.href.trim();
        if item.label.trim().is_empty()
            || href.is_empty()
            || href != item.href
            || href.chars().any(char::is_control)
        {
            return Err(bad(tr!(
                "nav 项需要非空 label 和安全 href",
                "Each nav entry requires a nonempty label and safe href",
                "nav 項目には空でない label と安全な href が必要です"
            )));
        }
        let external = ["https://", "http://", "mailto:"]
            .iter()
            .any(|s| href.len() > s.len() && href[..s.len()].eq_ignore_ascii_case(s));
        if external {
            continue;
        }
        if let Some(frag) = href.strip_prefix('#') {
            if frag.is_empty() {
                return Err(bad(tr!(
                    "nav 锚点不能为空",
                    "nav fragment href cannot be empty",
                    "nav のフラグメント href は空にできません"
                )));
            }
            continue;
        }
        let path_part = href.split_once('#').map_or(href, |(p, _)| p);
        if path_part.contains(':') || validate_rel_posix_path(path_part).is_err() {
            return Err(bad(tr!(
                "nav.href 仅支持站内相对路径、#锚点或 https/http/mailto 链接",
                "nav.href accepts only a site-relative path, #anchor, or https/http/mailto URL",
                "nav.href はサイト相対パス、#アンカー、または https/http/mailto URL のみ対応します"
            )));
        }
    }
    Ok(())
}
fn is_cjk(c: char) -> bool {
    matches!(
        c as u32,
        0x3040..=0x30FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xAC00..=0xD7AF
            | 0xF900..=0xFAFF
            | 0x20000..=0x2A6DF
    )
}
fn count_text_units(s: &str, cjk: &mut usize, latin: &mut usize) {
    let mut in_word = false;
    for c in s.chars() {
        if is_cjk(c) {
            *cjk += 1;
            in_word = false;
        } else if c.is_alphanumeric() {
            if !in_word {
                *latin += 1;
                in_word = true;
            }
        } else {
            in_word = false;
        }
    }
}
fn count_inlines(inlines: &[Inline], cjk: &mut usize, latin: &mut usize) {
    for inline in inlines {
        match &inline.value {
            InlineKind::Text { text } | InlineKind::Code { text } => {
                count_text_units(text, cjk, latin)
            }
            InlineKind::Math { .. }
            | InlineKind::Reference { .. }
            | InlineKind::Citation { .. } => *latin += 1,
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => count_inlines(children, cjk, latin),
            InlineKind::FootnoteRef { .. }
            | InlineKind::TaskMarker { .. }
            | InlineKind::SoftBreak
            | InlineKind::HardBreak => {}
        }
    }
}
fn count_blocks(blocks: &[BlockIr], cjk: &mut usize, latin: &mut usize) {
    for block in blocks {
        if let Some(title) = &block.meta.title {
            count_text_units(title, cjk, latin);
        }
        match &block.value {
            BlockKind::Paragraph { children } | BlockKind::Heading { children, .. } => {
                count_inlines(children, cjk, latin)
            }
            BlockKind::Equation { .. } => *latin += 4,
            BlockKind::Quote { children } | BlockKind::Footnote { children, .. } => {
                count_blocks(children, cjk, latin)
            }
            BlockKind::List { items, .. } => {
                for item in items {
                    count_blocks(item, cjk, latin);
                }
            }
            BlockKind::Environment { body, .. } => count_blocks(body, cjk, latin),
            BlockKind::Callout {
                title, children, ..
            } => {
                count_inlines(title, cjk, latin);
                count_blocks(children, cjk, latin);
            }
            BlockKind::Table {
                caption,
                header,
                rows,
                ..
            } => {
                count_inlines(caption, cjk, latin);
                for h in header {
                    count_inlines(h, cjk, latin);
                }
                for row in rows {
                    for cell in row {
                        count_inlines(cell, cjk, latin);
                    }
                }
            }
            BlockKind::Figure { caption, .. } => count_inlines(caption, cjk, latin),
            BlockKind::FigureGroup {
                caption, figures, ..
            } => {
                count_inlines(caption, cjk, latin);
                for fig in figures {
                    count_inlines(&fig.caption, cjk, latin);
                }
            }
            BlockKind::Code { .. }
            | BlockKind::Output { .. }
            | BlockKind::Bibliography
            | BlockKind::ThematicBreak => {}
        }
    }
}
pub(super) fn compute_reading_stats(book: &BookIr) -> (usize, usize) {
    let mut cjk = 0usize;
    let mut latin = 0usize;
    for part in &book.parts {
        for chapter in &part.chapters {
            for section in &chapter.sections {
                count_blocks(&section.blocks, &mut cjk, &mut latin);
            }
        }
    }
    let words = cjk + latin;
    if words == 0 {
        return (0, 0);
    }
    let minutes = ((cjk as f64 / 300.0) + (latin as f64 / 200.0))
        .ceil()
        .max(1.0) as usize;
    (words, minutes)
}
fn prefix_up(prefix: &str) -> String {
    "../".repeat(prefix.matches('/').count())
}
fn decode<T: serde::de::DeserializeOwned>(v: Value) -> DiagResult<T> {
    v.try_into().map_err(|_| {
        bad(tr!(
            "v2 清单字段不正确",
            "Invalid v2 manifest fields",
            "v2 マニフェストのフィールドが無効です"
        ))
    })
}
fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> DiagResult<T> {
    toml::from_str(raw).map_err(|_| {
        bad(tr!(
            "无效的 v2 清单，请检查字段名和必填项",
            "Invalid v2 manifest. Check field names and required entries.",
            "v2 マニフェストが無効です。フィールド名と必須項目を確認してください"
        ))
    })
}
pub fn is_v2(raw: &str) -> bool {
    toml::from_str::<Table>(raw)
        .ok()
        .and_then(|t| t.get("schema_version").and_then(Value::as_integer))
        == Some(2)
}
/// Compute a project-relative output path from raw `texel.toml` and selection `s`.
/// V1 reads the configured destination. V2 considers explicit output before
/// deriving a path from the selected work IDs. This does not load work files.
///
/// # Errors
/// Returns a diagnostic for invalid configuration text, incompatible v2 filters
/// or a rejected destination.
///
/// ```
/// use texel_compiler::{BuildSelection, output_path};
/// let raw = "schema_version = 2\n[project]\nkind = 'project'\ntitle = 'Notes'";
/// let selection = BuildSelection { book: Some("algebra".into()), ..Default::default() };
/// assert_eq!(output_path(raw, &selection).unwrap(), "dist/books/algebra");
/// ```
pub fn output_path(raw: &str, s: &BuildSelection) -> DiagResult<String> {
    if !is_v2(raw) {
        return Ok(parse_config(raw)?.project.output);
    }
    if (s.book.is_some() && (s.all_blogs || !s.articles.is_empty()))
        || (s.all_blogs && !s.articles.is_empty())
    {
        return Err(bad(tr!(
            "编译目标冲突",
            "Conflicting build targets",
            "ビルド対象が競合しています"
        )));
    }
    let t: Table = parse(raw)?;
    let path = if let Some(out) = &s.output {
        out.clone()
    } else if let Some(id) = &s.book {
        format!("dist/books/{id}")
    } else if s.articles.len() == 1 {
        format!("dist/articles/{}", s.articles[0])
    } else if !s.full() {
        "dist/blog".into()
    } else {
        t.get("project")
            .and_then(|p| p.get("output"))
            .and_then(Value::as_str)
            .unwrap_or("dist/html")
            .into()
    };
    validate_rel_posix_path(&path).map_err(bad)?;
    if paths_overlap(&path, "texel.toml")
        || paths_overlap(&path, ".texel")
        || paths_overlap(&path, ".git")
    {
        return Err(bad(tr!(
            "非法输出目录",
            "Invalid output directory",
            "出力ディレクトリが無効です"
        )));
    }
    Ok(path)
}
fn config(t: &Table, r: &BuildRequest) -> DiagResult<Config> {
    let mut c = parse_config(
        &toml::to_string(t)
            .map_err(|_| bad(tr!("配置错误", "Invalid configuration", "設定が無効です")))?,
    )?;
    if let Some(x) = &r.renderer_override {
        c.math.renderer = x.clone()
    }
    if let Some(x) = &r.theme_override {
        c.theme.name = x.clone()
    }
    if let Some(x) = r.math_mode_override {
        c.math.mode = x
    }
    Ok(c)
}
pub(super) fn join(manifest: &str, name: &str) -> String {
    manifest
        .rsplit_once('/')
        .map_or_else(|| name.into(), |(d, _)| format!("{d}/{name}"))
}
struct Work {
    outlines: Outlines,
    manifest: Arc<SourceFile>,
    meta: Publication,
    config: Config,
    tree: BookConfig,
}
fn work(
    mut meta: Publication,
    mut parts: Vec<Part>,
    source: &Arc<SourceFile>,
    root: &Table,
    r: &BuildRequest,
    overrides: [Option<Table>; 5],
) -> DiagResult<Work> {
    let manifest = source.id.as_str();
    let mut t = root.clone();
    for (k, opt) in ["bibliography", "math", "theme", "table", "numbering"]
        .into_iter()
        .zip(overrides)
    {
        if let Some(mut fields) = opt {
            if k == "bibliography" {
                if let Some(arr) = fields.get_mut("sources").and_then(Value::as_array_mut) {
                    for v in arr {
                        if let Some(s) = v.as_str() {
                            *v = Value::String(join(manifest, s));
                        }
                    }
                }
                if let Some(v) = fields.get_mut("style")
                    && let Some(s) = v.as_str()
                    && s.ends_with(".csl")
                {
                    *v = Value::String(join(manifest, s));
                }
            }
            t.entry(k)
                .or_insert(Value::Table(Table::new()))
                .as_table_mut()
                .ok_or_else(|| bad(tr!("配置错误", "Invalid configuration", "設定が無効です")))?
                .extend(fields);
        }
    }
    let mut cfg = config(&t, r).map_err(|d| {
        let kind = if meta.article {
            ManifestKind::Blog
        } else {
            ManifestKind::BookV2
        };
        kind.explain(manifest, &source.text, d)
    })?;
    cfg.project.title = meta.title.clone();
    meta.cover = meta.cover.map(|s| join(manifest, &s));
    for part in &mut parts {
        for c in &mut part.chapters {
            for sec in &mut c.sections {
                sec.source = join(manifest, &sec.source);
            }
        }
    }
    let tree = BookConfig {
        schema_version: 1,
        parts,
    };
    if !tree.parts.is_empty() {
        validate_book(&tree)?;
    }
    Ok(Work {
        manifest: Arc::clone(source),
        outlines: Outlines::default(),
        meta,
        config: cfg,
        tree,
    })
}
struct Site {
    config: Config,
    works: Vec<Work>,
    landing: bool,
}
pub(super) fn trust_config(root: &Path, canon: &Path, raw: &str) -> DiagResult<Config> {
    if !is_v2(raw) {
        return parse_config(raw);
    }
    let mut request = BuildRequest::simple(root.to_owned(), BuildMode::Check);
    request.no_cache = true;
    Ok(load(&request, canon, raw)?.config)
}
fn load(r: &BuildRequest, canon: &Path, raw: &str) -> DiagResult<Site> {
    load_site(r, canon, raw).map_err(|d| ManifestKind::ProjectV2.explain("texel.toml", raw, d))
}
fn load_site(r: &BuildRequest, canon: &Path, raw: &str) -> DiagResult<Site> {
    let sel = &r.selection;
    if sel.articles.iter().collect::<BTreeSet<_>>().len() != sel.articles.len() {
        return Err(bad(tr!(
            "文章重复选择",
            "Article selected more than once",
            "記事が重複して選択されています"
        )));
    }
    let mut t: Table = parse(raw)?;
    if let Some(out) = t.get("project").and_then(|p| p.get("output")) {
        validate_rel_posix_path(out.as_str().ok_or_else(|| {
            bad(tr!(
                "非法输出目录",
                "Invalid output directory",
                "出力ディレクトリが無効です"
            ))
        })?)
        .map_err(bad)?;
    }
    t.insert("schema_version".into(), Value::Integer(1));
    let p = t
        .get_mut("project")
        .and_then(Value::as_table_mut)
        .ok_or_else(|| {
            bad(tr!(
                "缺少 project",
                "Missing project table",
                "project テーブルがありません"
            ))
        })?;
    let kind: String = decode(p.remove("kind").ok_or_else(|| {
        bad(tr!(
            "缺少 project.kind",
            "Missing project.kind",
            "project.kind がありません"
        ))
    })?)?;
    if let Some(v) = p.remove("id")
        && !v.as_str().is_some_and(valid_id)
    {
        return Err(bad(tr!(
            "project.id 无效",
            "Invalid project.id",
            "project.id が無効です"
        )));
    }
    let desc = p
        .remove("description")
        .map(decode)
        .transpose()?
        .unwrap_or_default();
    let output = output_path(raw, sel)?;
    p.insert("output".into(), Value::String(output.clone()));
    let appearance = t
        .remove("appearance")
        .map(decode)
        .transpose()?
        .unwrap_or_default();
    let profile: Option<Profile> = t.remove("profile").map(decode).transpose()?;
    let footer: Option<Footer> = t.remove("footer").map(decode).transpose()?;
    let about: Option<AboutConfig> = t.remove("about").map(decode).transpose()?;
    let nav: Vec<NavItem> = t.remove("nav").map(decode).transpose()?.unwrap_or_default();
    if let Some(p) = &profile {
        if kind == "book" {
            return Err(bad(tr!(
                "profile 只用于站点或博客首页，独立书不支持",
                "profile applies only to site and blog homepages. Remove it from standalone books.",
                "profile はサイトとブログのホームページ専用です。単独の書籍では使用できません"
            )));
        }
        check_profile(p)?;
    }
    if let Some(ab) = &about {
        if kind == "book" {
            return Err(bad(tr!(
                "about 只用于站点或博客项目，独立书不支持",
                "about applies only to site and blog projects. Remove it from standalone books.",
                "about はサイトとブログのプロジェクト専用です。単独の書籍では使用できません"
            )));
        }
        validate_rel_posix_path(&ab.path).map_err(bad)?;
        if !ab.path.ends_with(".md") {
            return Err(bad(tr!(
                "about.path 必须指向 .md 文件",
                "about.path must point to a .md file",
                "about.path は .md ファイルを指定してください"
            )));
        }
        if paths_overlap(&output, &ab.path) {
            return Err(bad(tr!(
                "输出与 about.path 重叠",
                "Output overlaps about.path",
                "出力先が about.path と重複しています"
            )));
        }
        if ab.title.as_ref().is_some_and(|s| s.trim().is_empty()) {
            return Err(bad(tr!(
                "about.title 不能为空",
                "about.title cannot be empty",
                "about.title は空にできません"
            )));
        }
    }
    check_nav(&nav)?;
    if footer.as_ref().is_some_and(|f| f.text.trim().is_empty()) {
        return Err(bad(tr!(
            "footer.text 不能为空",
            "footer.text cannot be empty",
            "footer.text は空にできません"
        )));
    }
    let mut books: Vec<Registration> = t
        .remove("books")
        .map(decode)
        .transpose()?
        .unwrap_or_default();
    let mut blog: Option<BlogPath> = t.remove("blog").map(decode).transpose()?;
    match kind.as_str() {
        "book" if books.is_empty() && blog.is_none() => books.push(Registration {
            id: String::new(),
            path: "book.toml".into(),
        }),
        "blog" if books.is_empty() => {
            blog.get_or_insert(BlogPath {
                path: "blog.toml".into(),
            });
        }
        "project" => (),
        _ => {
            return Err(bad(tr!(
                "项目类型与清单不匹配",
                "Project type does not match the manifest",
                "プロジェクトの種類がマニフェストと一致しません"
            )));
        }
    }
    t.entry("math")
        .or_insert(Value::Table(Table::new()))
        .as_table_mut()
        .ok_or_else(|| {
            bad(tr!(
                "无效数学配置",
                "Invalid math configuration",
                "数式設定が無効です"
            ))
        })?
        .entry("font")
        .or_insert(Value::String("newcm".into()));
    let mut cfg = config(&t, r)?;
    let about_title = about
        .as_ref()
        .and_then(|ab| ab.title.clone())
        .unwrap_or_else(|| {
            if cfg.project.language.starts_with("zh") {
                "关于".into()
            } else if cfg.project.language.starts_with("ja") {
                "について".into()
            } else {
                "About".into()
            }
        });
    let mut home = Publication {
        description: desc,
        appearance,
        title: cfg.project.title.clone(),
        profile,
        footer: footer.map(|f| f.text),
        has_about: about.is_some(),
        about_title: about_title.clone(),
        nav: nav.clone(),
        ..Default::default()
    };
    let mut works = Vec::new();
    let read = |name: &str| {
        if paths_overlap(&output, name) {
            return Err(bad(tr!(
                "输出与清单重叠",
                "Output overlaps a manifest",
                "出力先がマニフェストと重複しています"
            )));
        }
        read_safe_utf8(&r.project_root, canon, name)
    };
    for reg in books {
        let source = Arc::new(SourceFile::new(&reg.path, read(&reg.path)?));
        let b: Volume = parse(&source.text)
            .map_err(|d| ManifestKind::BookV2.explain(&reg.path, &source.text, d))?;
        let i = b.book;
        check_date(i.date.as_ref())?;
        check_date(i.updated.as_ref())?;
        if let (Some(d), Some(u)) = (&i.date, &i.updated)
            && u < d
        {
            return Err(bad(tr!(
                "book.updated 不得早于 book.date",
                "book.updated cannot precede book.date",
                "book.updated に book.date より前の日付は指定できません"
            )));
        }
        if b.schema_version != 2
            || (kind == "project" && reg.id != i.id)
            || (!b.parts.is_empty() && !b.chapters.is_empty())
            || b.parts
                .iter()
                .any(|p| matches!(p.id.as_str(), BODY_PART | POST_PART | BACK_PART))
        {
            return Err(bad(tr!(
                "书籍 ID 或章节层级冲突",
                "Conflicting book ID or chapter hierarchy",
                "書籍 ID または章の階層が競合しています"
            )));
        }
        let mut inputs = b.parts;
        if !b.chapters.is_empty() {
            inputs.push(PartInput {
                id: BODY_PART.into(),
                title: toml::Spanned::new(0..0, i.title.clone()),
                source: None,
                chapters: Some(b.chapters),
            });
        }
        let (mut parts, outlines) =
            crate::chapters::normalize(inputs, &b.appendices, &reg.path, r, canon, &cfg).map_err(
                |mut d| {
                    diagnostics::locate_titles(&source, std::slice::from_mut(d.as_mut()));
                    d
                },
            )?;
        if !b.appendices.is_empty() {
            parts.push(Part {
                id: BACK_PART.into(),
                title: "附录".into(),
                chapters: b
                    .appendices
                    .into_iter()
                    .map(|sec| Chapter {
                        id: format!("ch-texel-{}", sec.id),
                        title: sec.title.clone(),
                        tags: vec![],
                        sections: vec![sec],
                    })
                    .collect(),
            });
        }
        let book_tags = normalize_tags(i.tags)?;
        let mut volume = work(
            Publication {
                id: i.id,
                title: i.title,
                subtitle: i.subtitle.unwrap_or_default(),
                authors: i.authors,
                description: i.description.unwrap_or_default(),
                tags: book_tags,
                cover: i.cover,
                date: i.date,
                updated: i.updated,
                ..Default::default()
            },
            parts,
            &source,
            &t,
            r,
            [b.bibliography, b.math, b.theme, b.table, b.numbering],
        )?;
        volume.outlines = outlines;
        works.push(volume);
    }
    let mut collection = false;
    if let Some(reg) = blog {
        let source = Arc::new(SourceFile::new(&reg.path, read(&reg.path)?));
        let mut b: Posts = parse(&source.text)
            .map_err(|d| ManifestKind::Blog.explain(&reg.path, &source.text, d))?;
        if b.schema_version != 2 {
            return Err(bad(tr!(
                "blog.toml 需要 v2",
                "blog.toml requires v2",
                "blog.toml には v2 が必要です"
            )));
        }
        collection = b.blog.collection;
        home.blog_title = b.blog.title.clone();
        if kind == "blog" || sel.all_blogs || sel.articles.len() > 1 {
            home.title = b.blog.title.clone();
            cfg.project.title = home.title.clone();
        }
        b.articles.sort_by(|a, b| b.date.cmp(&a.date));
        for mut a in b.articles {
            check_date(a.date.as_ref())?;
            check_date(a.updated.as_ref())?;
            if let (Some(d), Some(u)) = (&a.date, &a.updated)
                && u < d
            {
                return Err(bad(tr!(
                    "articles.updated 不得早于 articles.date",
                    "articles.updated cannot precede articles.date",
                    "articles.updated に articles.date より前の日付は指定できません"
                )));
            }
            a.authors.extend(a.author);
            let article_tags = normalize_tags(a.tags)?;
            let parts = vec![Part {
                id: POST_PART.into(),
                title: b.blog.title.clone(),
                chapters: vec![Chapter {
                    id: "ch-texel-post".into(),
                    title: a.title.clone(),
                    tags: vec![],
                    sections: vec![Section {
                        id: "sec-texel-post".into(),
                        title: a.title.clone(),
                        source: a.source,
                    }],
                }],
            }];
            works.push(work(
                Publication {
                    id: a.id,
                    title: a.title,
                    authors: a.authors,
                    description: a.summary.unwrap_or_default(),
                    date: a.date,
                    updated: a.updated,
                    tags: article_tags,
                    cover: a.cover,
                    article: true,
                    ..Default::default()
                },
                parts,
                &source,
                &t,
                r,
                [a.bibliography, a.math, a.theme, a.table, None],
            )?);
        }
    }
    if let Some(ab) = &about {
        let root_source = Arc::new(SourceFile::new("texel.toml", raw.into()));
        let parts = vec![Part {
            id: POST_PART.into(),
            title: about_title.clone(),
            chapters: vec![Chapter {
                id: "ch-texel-about".into(),
                title: about_title.clone(),
                tags: vec![],
                sections: vec![Section {
                    id: "sec-texel-about".into(),
                    title: about_title.clone(),
                    source: ab.path.clone(),
                }],
            }],
        }];
        works.push(work(
            Publication {
                id: "texel-about".into(),
                title: about_title.clone(),
                about: true,
                ..Default::default()
            },
            parts,
            &root_source,
            &t,
            r,
            [None, None, None, None, None],
        )?);
    }
    let mut ids = BTreeSet::new();
    let mut sources = BTreeSet::new();
    for w in &works {
        let m = &w.meta;
        if !valid_id(&m.id)
            || validate_rel_posix_path(&m.id).is_err()
            || !ids.insert(&m.id)
            || m.title.trim().is_empty()
        {
            return Err(bad(tr!(
                "作品 ID 无效、重复或标题为空",
                "Invalid or duplicate work ID, or empty title",
                "作品 ID が無効か重複しているか、タイトルが空です"
            )));
        }
        for path in &w.outlines.part_paths {
            if !sources.insert(path.to_lowercase()) {
                return Err(bad(tr!(
                    "Part 源文件重复",
                    "Duplicate part source file",
                    "部のソースファイルが重複しています"
                )));
            }
        }
        for sec in w
            .tree
            .parts
            .iter()
            .flat_map(|p| &p.chapters)
            .flat_map(|c| &c.sections)
        {
            if !sources.insert(sec.source.to_lowercase()) {
                return Err(bad(tr!(
                    "作品源文件重复",
                    "Duplicate work source file",
                    "作品のソースファイルが重複しています"
                )));
            }
        }
    }
    if sel.book.as_ref().is_some_and(|id| {
        !works
            .iter()
            .any(|w| !w.meta.is_single_page() && w.meta.id == *id)
    }) || sel
        .articles
        .iter()
        .any(|id| !works.iter().any(|w| w.meta.article && w.meta.id == *id))
    {
        return Err(bad(tr!(
            "找不到所选作品",
            "Selected work not found",
            "選択した作品が見つかりません"
        )));
    }
    let non_about_count = works.iter().filter(|w| !w.meta.about).count();
    let landing = if sel.full() {
        kind == "project"
            || (kind == "blog" && (collection || non_about_count != 1 || about.is_some()))
    } else {
        sel.all_blogs || sel.articles.len() > 1
    };
    home.has_books = works
        .iter()
        .any(|w| !w.meta.article && !w.meta.about && sel.includes(&w.meta));
    home.has_articles = works
        .iter()
        .any(|w| w.meta.article && sel.includes(&w.meta));
    home.has_about = about.is_some() && sel.full();
    let any_site_tag = works
        .iter()
        .filter(|w| !w.meta.about && sel.includes(&w.meta))
        .any(|w| {
            !w.meta.tags.is_empty()
                || w.tree
                    .parts
                    .iter()
                    .filter(|p| p.id != BACK_PART)
                    .flat_map(|p| &p.chapters)
                    .any(|c| !c.tags.is_empty())
        });
    home.has_tags = landing && (home.has_articles || any_site_tag);
    for w in &mut works {
        w.meta.footer = home.footer.clone();
        w.meta.nav = home.nav.clone();
        w.meta.site_title = home.title.clone();
        w.meta.has_books = home.has_books;
        w.meta.has_articles = home.has_articles;
        w.meta.has_about = home.has_about;
        w.meta.has_tags = if landing {
            home.has_tags
        } else if !w.meta.is_single_page() {
            !w.meta.tags.is_empty()
                || w.tree
                    .parts
                    .iter()
                    .filter(|p| p.id != BACK_PART)
                    .flat_map(|p| &p.chapters)
                    .any(|c| !c.tags.is_empty())
        } else {
            false
        };
        w.meta.about_title = home.about_title.clone();
        w.meta.blog_title = home.blog_title.clone();
    }
    if landing {
        for w in &mut works {
            w.meta.prefix = if w.meta.about {
                "about/".into()
            } else {
                format!(
                    "{}/{}/",
                    if w.meta.article { "articles" } else { "books" },
                    w.meta.id
                )
            };
        }
    }
    cfg.publication = Some(home);
    Ok(Site {
        config: cfg,
        works,
        landing,
    })
}
fn image(
    r: &BuildRequest,
    canon: &Path,
    store: &mut AssetStore,
    path: &mut Option<String>,
    output: &str,
) -> DiagResult<()> {
    if let Some(p) = path {
        validate_rel_posix_path(p).map_err(bad)?;
        if paths_overlap(output, p) {
            return Err(bad(tr!(
                "输出与图片重叠",
                "Output overlaps an image",
                "出力先が画像と重複しています"
            )));
        }
        *p = store.load_image(
            &r.project_root,
            canon,
            "texel.toml",
            p,
            &SourceSpan::new("texel.toml", 0, 0),
        )?;
    }
    Ok(())
}
fn json<T: Serialize>(path: &str, v: &T) -> DiagResult<Artifact> {
    Ok(Artifact {
        path: path.into(),
        bytes: to_pretty_json_bytes(v).map_err(|_| {
            bad(tr!(
                "序列化失败",
                "Serialization failed",
                "シリアライズに失敗しました"
            ))
        })?,
    })
}
fn scoped<T: Clone>(map: &BTreeMap<String, T>, prefix: &str) -> BTreeMap<String, T> {
    map.iter()
        .filter_map(|(k, v)| k.strip_prefix(prefix).map(|p| (p.into(), v.clone())))
        .collect()
}
fn aggregate(graph: &mut Graph, search: &mut SearchIndex, m: &Publication, b: &ResolvedBook) {
    let qualify = |s: &str| {
        if s.contains("::") {
            s.to_owned()
        } else {
            format!("{}::{s}", m.id)
        }
    };
    for mut n in b.graph.nodes.clone() {
        if n.id.contains("::") {
            continue;
        }
        n.id = qualify(&n.id);
        n.href.insert_str(0, &m.prefix);
        graph.nodes.push(n)
    }
    for mut e in b.graph.edges.clone() {
        e.from = qualify(&e.from);
        e.to = qualify(&e.to);
        for occ in &mut e.occurrences {
            occ.source_id = qualify(&occ.source_id)
        }
        graph.edges.push(e)
    }
    for mut i in b.search.items.clone() {
        i.id = qualify(&i.id);
        i.href.insert_str(0, &m.prefix);
        search.items.push(i)
    }
}
pub(super) fn run(
    r: &BuildRequest,
    backend: &dyn OutputBackend,
    canon: &Path,
    raw: &str,
) -> DiagResult<BuildReport> {
    let Site {
        mut config,
        works,
        landing,
    } = load(r, canon, raw)?;
    let output = &config.project.output;
    let mut home_assets = AssetStore::default();
    if let Some(home) = &mut config.publication {
        for p in [
            &mut home.appearance.logo,
            &mut home.appearance.banner,
            &mut home.appearance.favicon,
        ] {
            image(r, canon, &mut home_assets, p, output)?;
        }
        if let Some(profile) = &mut home.profile {
            image(r, canon, &mut home_assets, &mut profile.avatar, output)?;
        }
    }
    let site_stats = if landing {
        let mut books = 0usize;
        let mut articles = 0usize;
        let mut tags = BTreeSet::new();
        for w in &works {
            if !w.meta.about && r.selection.includes(&w.meta) {
                if w.meta.article {
                    articles += 1;
                } else {
                    books += 1;
                }
                for tag in &w.meta.tags {
                    tags.insert(tag.clone());
                }
                if !w.meta.is_single_page() {
                    for ch in w
                        .tree
                        .parts
                        .iter()
                        .filter(|p| p.id != BACK_PART)
                        .flat_map(|p| &p.chapters)
                    {
                        for tag in &ch.tags {
                            tags.insert(tag.clone());
                        }
                    }
                }
            }
        }
        Some(SiteStats {
            books,
            articles,
            tags: tags.len(),
        })
    } else {
        None
    };
    if let Some(home) = &mut config.publication {
        home.site_stats = site_stats;
    }
    let mut prepared = Vec::new();
    let mut diagnostics = Vec::new();
    let mut stats = BuildStats::default();
    for mut w in works {
        let mut request = r.clone();
        request.execute &= r.selection.includes(&w.meta);
        w.config.publication = Some(w.meta.clone());
        let mut p = match prepare(
            &request,
            canon,
            &w.config,
            &w.tree,
            &w.manifest,
            std::mem::take(&mut w.outlines),
        ) {
            Ok(p) => p,
            Err(e) => return Ok(e),
        };
        if let Some(home) = &config.publication {
            if let Some(icon) = &home.appearance.favicon
                && let Some(bytes) = home_assets.files.get(icon)
            {
                w.meta.appearance.favicon = Some(icon.clone());
                p.asset_store.files.insert(icon.clone(), bytes.clone());
            }
            if (w.meta.about || w.meta.article || !w.meta.prefix.is_empty())
                && let Some(logo) = &home.appearance.logo
                && let Some(bytes) = home_assets.files.get(logo)
            {
                w.meta.appearance.logo = Some(logo.clone());
                p.asset_store.files.insert(logo.clone(), bytes.clone());
            }
            if w.meta.article || w.meta.about {
                w.meta.site_stats = site_stats;
                if let Some(profile) = &home.profile {
                    w.meta.profile = Some(profile.clone());
                    if let Some(avatar) = &profile.avatar
                        && let Some(bytes) = home_assets.files.get(avatar)
                    {
                        p.asset_store.files.insert(avatar.clone(), bytes.clone());
                    }
                }
            }
        }
        if w.meta.article {
            let (words, minutes) = compute_reading_stats(&p.book_ir);
            w.meta.word_count = Some(words);
            w.meta.reading_minutes = Some(minutes);
        }
        image(r, canon, &mut p.asset_store, &mut w.meta.cover, output)?;
        w.config.publication = Some(w.meta.clone());
        stats.sections += p.section_count;
        stats.blocks += p.block_count;
        stats.parse_cache_hits += p.parse_cache_hits;
        prepared.push((w, p));
    }
    let mut resolved = Vec::new();
    let mut external_root = BTreeMap::new();
    let mut indexed = Vec::new();
    for (w, p) in prepared {
        let index = resolve::collect(&p.book_ir, &w.config);
        for sym in index.symbols.values() {
            let mut target = sym.clone();
            target.id = format!("{}::{}", w.meta.id, sym.id);
            target.href = if r.selection.includes(&w.meta) {
                if landing {
                    format!("{}{}", w.meta.prefix, sym.href)
                } else {
                    sym.href.clone()
                }
            } else {
                String::new()
            };
            external_root.insert(target.id.clone(), target);
        }
        indexed.push((w, p, index));
    }
    for (mut w, mut p, index) in indexed {
        let up = if landing {
            prefix_up(&w.meta.prefix)
        } else {
            String::new()
        };
        let work_external: BTreeMap<String, Symbol> = external_root
            .iter()
            .map(|(k, sym)| {
                let mut s = sym.clone();
                if !s.href.is_empty() && !up.is_empty() {
                    s.href.insert_str(0, &up);
                }
                (k.clone(), s)
            })
            .collect();
        let (mut b, ds) = resolve::resolve_indexed(
            p.book_ir,
            &w.config,
            &r.project_root,
            canon,
            index,
            &work_external,
        );
        p.diagnostics.extend(ds);
        for mut d in p.diagnostics {
            if d.position.is_none()
                && let Some(span) = &d.primary
                && let Some(sf) = p.source_files.get(&span.source)
            {
                d.position = sf.position(span.start)
            }
            diagnostics.push(d)
        }
        if r.selection.includes(&w.meta)
            && r.mode == BuildMode::Build
            && w.config.math.mode == MathMode::Static
        {
            match math_static::precompile_book_math(
                &r.project_root,
                &b.book,
                &w.config,
                r.no_cache,
                r.cancel.as_deref(),
            ) {
                Ok(m) => b.precompiled_math = m,
                Err(ds) => diagnostics.extend(ds),
            }
        }
        if !w.meta.is_single_page() {
            w.meta.tagged_chapters = b
                .book
                .parts
                .iter()
                .filter(|p| p.id != BACK_PART)
                .flat_map(|p| &p.chapters)
                .filter(|ch| !ch.tags.is_empty())
                .map(|ch| TaggedChapter {
                    id: ch.id.clone(),
                    title: ch.title.clone(),
                    number: b.numbers.get(&format!("ch:{}", ch.id)).cloned(),
                    tags: ch.tags.clone(),
                })
                .collect();
            w.config.publication = Some(w.meta.clone());
        }
        resolved.push((w, b, p.asset_store));
    }
    sort_diagnostics(&mut diagnostics);
    if diagnostics.iter().any(|d| d.severity == Severity::Error) {
        return Ok(runtime_failure(diagnostics));
    }
    if r.mode == BuildMode::Build {
        // A static reader has no MathJax runtime. Compile the referenced works' math
        // without ever running notebook cells or publishing their pages.
        let mut static_sources: BTreeSet<_> = resolved
            .iter()
            .filter(|(w, _, _)| {
                r.selection.includes(&w.meta) && w.config.math.mode == MathMode::Static
            })
            .flat_map(|(_, b, _)| &b.refs)
            .flat_map(|x| &x.items)
            .filter_map(|i| QualifiedId::parse(&i.target).map(|q| q.work.0))
            .collect();
        let static_readers: BTreeSet<_> = resolved
            .iter()
            .filter(|(w, _, _)| {
                r.selection.includes(&w.meta) && w.config.math.mode == MathMode::Static
            })
            .map(|(w, _, _)| w.meta.id.as_str())
            .collect();
        for (w, b, _) in &resolved {
            if r.selection.includes(&w.meta)
                && b.graph.edges.iter().any(|e| {
                    e.to.split_once("::")
                        .is_some_and(|(dst, _)| static_readers.contains(dst))
                })
            {
                static_sources.insert(w.meta.id.clone());
            }
        }
        for (w, b, _) in &mut resolved {
            if static_sources.contains(&w.meta.id)
                && (!r.selection.includes(&w.meta) || w.config.math.mode != MathMode::Static)
            {
                let mut cfg = w.config.clone();
                cfg.math.mode = MathMode::Static;
                match math_static::precompile_book_math(
                    &r.project_root,
                    &b.book,
                    &cfg,
                    r.no_cache,
                    r.cancel.as_deref(),
                ) {
                    Ok(m) => b.precompiled_math = m,
                    Err(ds) => return Ok(runtime_failure(ds)),
                }
            }
        }
        attach_previews(backend, &r.selection, &mut resolved);
    }
    stats.warnings = diagnostics.len();
    let mut artifacts = Vec::new();
    let mut pages = Vec::new();
    let mut hashes = BTreeMap::new();
    let (prev, bytes) = if r.no_cache || r.mode == BuildMode::Check {
        Default::default()
    } else {
        incremental::load_render_cache(&r.project_root)
    };
    let mut graph = Graph {
        schema_version: 1,
        max_local_nodes: config.graph.max_local_nodes,
        ..Default::default()
    };
    let mut search = SearchIndex {
        schema_version: 1,
        ..Default::default()
    };
    let mut selected = Vec::new();
    let mut single = None;
    if landing {
        for (w, b, _) in &resolved {
            if r.selection.includes(&w.meta) {
                aggregate(&mut graph, &mut search, &w.meta, b);
            }
        }
        graph.nodes.sort_by(|a, b| a.id.cmp(&b.id));
        graph
            .edges
            .sort_by(|a, b| (&a.from, &a.to, &a.kind).cmp(&(&b.from, &b.to, &b.kind)));
        search.items.sort_by(|a, b| a.id.cmp(&b.id));
        attach_backlinks(&graph, &mut resolved);
    }
    for (w, b, store) in resolved {
        if !r.selection.includes(&w.meta) {
            continue;
        }
        if r.is_cancelled() {
            return Ok(cancelled_report());
        }
        let prefix = &w.meta.prefix;
        if r.mode == BuildMode::Build {
            let mut out = backend.render_incremental(
                &b,
                &w.config,
                &scoped(&prev, prefix),
                &scoped(&bytes, prefix),
            )?;
            stats.rendered_pages += out.rendered_pages;
            stats.reused_pages += out.reused_pages;
            hashes.extend(
                out.page_hashes
                    .into_iter()
                    .map(|(k, v)| (format!("{prefix}{k}"), v)),
            );
            out.artifacts.extend(store.into_artifacts());
            out.artifacts.extend([
                json("ir.json", &b.book)?,
                json("resolved.json", &b)?,
                json("symbols.json", &b.symbols)?,
                json("graph.json", &b.graph)?,
                json("search.json", &b.search)?,
            ]);
            for mut a in out.artifacts {
                a.path.insert_str(0, prefix);
                artifacts.push(a)
            }
        }
        for part in &b.book.parts {
            for chapter in &part.chapters {
                if w.config.chapter_page(&part.id) {
                    pages.push(format!("{}::{}", w.meta.id, chapter.id));
                } else {
                    pages.extend(
                        chapter
                            .sections
                            .iter()
                            .map(|s| format!("{}::{}", w.meta.id, s.id)),
                    );
                }
            }
        }
        selected.push(w.meta);
        if !landing {
            single = Some(b);
        }
    }
    let project = if landing {
        let works = selected
            .iter()
            .map(|m| WorkIr {
                id: m.id.clone(),
                title: m.title.clone(),
                article: m.article,
                prefix: m.prefix.clone(),
            })
            .collect();
        let project = Box::new(ProjectIr {
            schema_version: 2,
            works,
            graph,
            search,
        });
        if r.mode == BuildMode::Build {
            let graph = &project.graph;
            let search = &project.search;
            artifacts.push(json("ir.json", &project)?);
            artifacts.extend(home_assets.into_artifacts());
            artifacts.extend(backend.landing(&config, &selected, graph, search)?);
            artifacts.extend([json("graph.json", graph)?, json("search.json", search)?]);
        }
        Some(project)
    } else {
        None
    };
    let manifest = if r.mode == BuildMode::Build {
        artifacts.sort_by(|a, b| a.path.cmp(&b.path));
        publish::verify_artifacts(&artifacts)?;
        let manifest = publish::build_manifest(sha256_hex(raw.as_bytes()), &artifacts, pages);
        let lock = project_publish_lock(canon);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        if r.is_cancelled() {
            return Ok(cancelled_report());
        }
        publish::publish(&r.project_root, output, &artifacts, &manifest)?;
        if !r.no_cache {
            incremental::save_render_cache(&r.project_root, &hashes, &artifacts)
        }
        Some(manifest)
    } else {
        None
    };
    Ok(BuildReport {
        status: BuildStatus::Ok,
        diagnostics,
        stats,
        project,
        ir: single.as_ref().map(|b| b.book.clone()),
        resolved: single,
        manifest,
        is_config_error: false,
    })
}

fn attach_previews(
    backend: &dyn OutputBackend,
    sel: &BuildSelection,
    works: &mut [(Work, ResolvedBook, AssetStore)],
) {
    let mut wanted: BTreeMap<WorkId, BTreeSet<String>> = BTreeMap::new();
    for (_, b, _) in works.iter().filter(|(w, _, _)| sel.includes(&w.meta)) {
        for item in b.refs.iter().flat_map(|r| &r.items) {
            if let Some(q) = QualifiedId::parse(&item.target) {
                wanted.entry(q.work).or_default().insert(q.object);
            }
        }
    }
    let mut previews = BTreeMap::new();
    let mut assets = BTreeMap::new();
    // Backlink snippets are rendered in the source work's symbol context, but
    // image URLs must be relative to the receiving page (article or book).
    let destinations: BTreeMap<_, _> = works
        .iter()
        .filter(|(w, _, _)| sel.includes(&w.meta))
        .map(|(w, _, _)| (w.meta.id.clone(), w.meta.article || w.meta.about))
        .collect();
    let mut incoming: BTreeMap<String, Vec<(SourceSpan, String)>> = BTreeMap::new();
    for (w, b, store) in works.iter() {
        let targets = wanted.get(&WorkId(w.meta.id.clone()));
        let mut requests = [Vec::new(), Vec::new()];
        if sel.includes(&w.meta) {
            for edge in &b.graph.edges {
                if let Some((dst, _)) = edge.to.split_once("::")
                    && let Some(&root) = destinations.get(dst)
                    && let Some(occ) = edge.occurrences.first()
                {
                    requests[usize::from(root)].push((dst, &occ.span, edge.from.as_str()));
                }
            }
        }
        let mut cfg = w.config.clone();
        if !b.precompiled_math.is_empty() {
            cfg.math.mode = MathMode::Static;
        }
        for (depth, links) in requests.into_iter().enumerate() {
            let at_root = depth == 1;
            let ids = targets.filter(|_| at_root == w.meta.is_single_page());
            if ids.is_none() && links.is_empty() {
                continue;
            }
            let mut index = backend.previews(&cfg, b, at_root);
            for (dst, span, from) in links {
                if let Some(body) = index
                    .find_span_html(span)
                    .or_else(|| index.by_id.get(from).map(String::as_str))
                {
                    for id in preview_assets(body) {
                        if let Some(data) = store.files.get(id) {
                            assets.entry(id.to_owned()).or_insert_with(|| data.clone());
                        }
                    }
                    incoming
                        .entry(dst.to_owned())
                        .or_default()
                        .push((span.clone(), body.to_owned()));
                }
            }
            let Some(ids) = ids else { continue };
            let html = &mut index.by_id;
            for item in b.search.items.iter().filter(|i| ids.contains(&i.id)) {
                let mut info = item.clone();
                info.href.clear();
                info.text.clear();
                info.id = format!("{}::{}", w.meta.id, item.id);
                let mut ctx = format!(
                    "{} · {}",
                    w.meta.title,
                    item.context.as_deref().unwrap_or(&item.id)
                );
                if !sel.includes(&w.meta) {
                    ctx.push_str(if w.config.project.language.starts_with("zh") {
                        " · 此内容未包含在当前编译版本中，仅提供预览，无法跳转。"
                    } else {
                        " · Not included in this edition. Preview only."
                    });
                }
                info.context = Some(ctx);
                let body = html.remove(&item.id).unwrap_or_default();
                if !body.is_empty() {
                    info.preview.clear();
                }
                let ids = preview_assets(&body).map(str::to_owned).collect::<Vec<_>>();
                for id in &ids {
                    if let Some(data) = store.files.get(id) {
                        assets.insert(id.clone(), data.clone());
                    }
                }
                previews.insert(info.id.clone(), (info, body, ids));
            }
        }
    }
    for (w, b, store) in works {
        let Some(m) = &mut w.config.publication else {
            continue;
        };
        m.backlink_html = incoming.remove(&w.meta.id).unwrap_or_default();
        for (_, html) in &m.backlink_html {
            for id in preview_assets(html) {
                if let Some(data) = assets.get(id) {
                    store
                        .files
                        .entry(id.to_owned())
                        .or_insert_with(|| data.clone());
                }
            }
        }
        for item in b.refs.iter().flat_map(|r| &r.items) {
            if let Some((info, body, ids)) = previews.get(&item.target) {
                m.preview_items.insert(item.target.clone(), info.clone());
                m.preview_html.insert(item.target.clone(), body.clone());
                for id in ids {
                    if let Some(data) = assets.get(id) {
                        store.files.insert(id.clone(), data.clone());
                    }
                }
            }
        }
    }
}
fn preview_assets(html: &str) -> impl Iterator<Item = &str> {
    html.split("data-tx-asset=\"assets/")
        .skip(1)
        .filter_map(|s| s.split_once('"').map(|(id, _)| id))
}
// Project edges use qualified IDs. Project incoming edges back to their target
// work so its normal backlink renderer can link to another published work.
fn attach_backlinks(graph: &Graph, works: &mut [(Work, ResolvedBook, AssetStore)]) {
    let indices: BTreeMap<_, _> = works
        .iter()
        .enumerate()
        .map(|(i, (w, _, _))| (w.meta.id.clone(), i))
        .collect();
    let nodes: BTreeMap<_, _> = graph.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    for e in &graph.edges {
        let Some((src, _)) = e.from.split_once("::") else {
            continue;
        };
        let Some((dst, target)) = e.to.split_once("::") else {
            continue;
        };
        if src == dst {
            continue;
        }
        let (Some(&idx), Some(&node)) = (indices.get(dst), nodes.get(e.from.as_str())) else {
            continue;
        };
        let up = prefix_up(&works[idx].0.meta.prefix);
        let local = &mut works[idx].1.graph;
        if !local.nodes.iter().any(|n| n.id == e.from) {
            let mut from = node.clone();
            from.href.insert_str(0, &up);
            local.nodes.push(from);
        }
        let mut incoming = e.clone();
        incoming.to = target.into();
        local.edges.push(incoming);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_stats_counts_cjk_latin_and_math_deterministically() {
        let span = SourceSpan::new("post.md", 0, 1);
        let mk_inline = |value: InlineKind| Inline {
            value,
            span: span.clone(),
        };
        let mk_meta = |key: &str| Meta {
            key: key.into(),
            id: None,
            span: span.clone(),
            title: None,
            numbered: false,
            relations: vec![],
            custom_attrs: BTreeMap::new(),
        };
        let book = BookIr {
            schema_version: 2,
            parts: vec![PartIr {
                id: POST_PART.into(),
                title: "Blog".into(),
                chapters: vec![ChapterIr {
                    id: "ch-texel-post".into(),
                    title: "Post".into(),
                    tags: vec![],
                    sections: vec![SectionIr {
                        id: "sec-texel-post".into(),
                        title: "Post".into(),
                        source: "post.md".into(),
                        heading_span: None,
                        blocks: vec![
                            BlockIr {
                                meta: mk_meta("sec:0"),
                                value: BlockKind::Paragraph {
                                    children: vec![
                                        mk_inline(InlineKind::Text {
                                            text: "中文测试 hello world 2026".into(),
                                        }),
                                        mk_inline(InlineKind::Math { tex: "x^2".into() }),
                                    ],
                                },
                            },
                            BlockIr {
                                meta: mk_meta("sec:1"),
                                value: BlockKind::Equation {
                                    tex: "E = mc^2".into(),
                                },
                            },
                        ],
                    }],
                }],
            }],
        };
        // 4 CJK chars + 3 Latin words + 1 inline math + 4 display eq = 12 units -> 1 min
        assert_eq!(compute_reading_stats(&book), (12, 1));

        let empty = BookIr {
            schema_version: 2,
            parts: vec![],
        };
        assert_eq!(compute_reading_stats(&empty), (0, 0));
    }

    #[test]
    fn normalize_tags_trims_deduplicates_and_rejects_blank() {
        assert_eq!(
            normalize_tags(vec![
                " 数学 ".into(),
                "代数".into(),
                "数学".into(),
                "线性代数".into(),
            ])
            .unwrap(),
            vec!["数学", "代数", "线性代数"]
        );
        assert!(normalize_tags(vec!["  ".into()]).is_err());
        assert!(normalize_tags(vec!["数学".into(), "".into()]).is_err());
    }
}
