use clap::{Args, ValueEnum};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};
use texel_compiler::fs_safe::{
    check_root_dir, is_symlink_or_reparse, read_safe_utf8, resolve_no_symlink,
};
use texel_core::tr;
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, value};
type Result<T> = std::result::Result<T, &'static str>;
fn io_error() -> &'static str {
    tr!(
        "无法安全写入，请检查目录、权限和文件冲突",
        "Cannot write safely. Check the directory, permissions and file conflicts.",
        "安全に書き込めません。ディレクトリ、権限、ファイルの競合を確認してください"
    )
}
fn bad_manifest() -> &'static str {
    tr!(
        "无效的 v2 清单或父节点",
        "Invalid v2 manifest or parent node",
        "v2 マニフェストまたは親ノードが無効です"
    )
}
pub fn finish(r: Result<()>) -> ExitCode {
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("E0002: {e}");
            ExitCode::from(2)
        }
    }
}

#[derive(Debug, Args)]
#[command(group(clap::ArgGroup::new("kind").required(true).args(["project","book","blog"])))]
pub struct Create {
    /// Destination directory
    path: PathBuf,
    /// Create a site for multiple works
    #[arg(long)]
    project: bool,
    /// Create a standalone book
    #[arg(long)]
    book: bool,
    /// Create a standalone blog
    #[arg(long)]
    blog: bool,
    /// Create a collection instead of a single article (only with --blog)
    #[arg(long, conflicts_with_all = ["book", "project"])]
    collection: bool,
    /// Root ID (defaults to a valid lowercase directory name or "notes")
    #[arg(long)]
    id: Option<String>,
    /// Root title (defaults to the directory name)
    #[arg(long)]
    title: Option<String>,
    #[arg(long, default_value = "zh-CN")]
    language: String,
    /// List planned files without writing them
    #[arg(long)]
    dry_run: bool,
}
#[derive(Debug, ValueEnum, Clone, Copy, PartialEq)]
enum Kind {
    Book,
    Blog,
    Part,
    Chapter,
    Section,
    Appendix,
}
#[derive(Debug, Args)]
pub struct Add {
    /// Type of content to register
    kind: Kind,
    /// Unique ID for the new content
    id: String,
    /// Project root directory
    #[arg(long, default_value = ".")]
    project: PathBuf,
    /// Display title (defaults to the ID)
    #[arg(long)]
    title: Option<String>,
    /// Parent book ID in a multi-work site
    #[arg(long)]
    book: Option<String>,
    /// Parent part ID when adding a chapter to a book with parts
    #[arg(long)]
    part: Option<String>,
    /// Parent chapter ID (required for sections)
    #[arg(long)]
    chapter: Option<String>,
    /// Create a notebook for a blog post, section or appendix
    #[arg(long)]
    notebook: bool,
    /// List planned files and manifest edits without writing them
    #[arg(long)]
    dry_run: bool,
}
fn validate(id: &str) -> Result<()> {
    if !texel_core::valid_id(id) || texel_core::validate_rel_posix_path(id).is_err() {
        return Err(tr!("无效 ID", "Invalid ID", "ID が無効です"));
    }
    Ok(())
}
fn load(root: &Path, name: &str) -> Result<DocumentMut> {
    if name
        .split('/')
        .any(|s| s.eq_ignore_ascii_case(".git") || s.eq_ignore_ascii_case(".texel"))
    {
        return Err(io_error());
    }
    let canon = check_root_dir(root).map_err(|_| io_error())?;
    let raw = read_safe_utf8(root, &canon, name).map_err(|_| io_error())?;
    let d = raw.parse::<DocumentMut>().map_err(|_| bad_manifest())?;
    if d.get("schema_version").and_then(Item::as_integer) != Some(2) {
        return Err(bad_manifest());
    }
    Ok(d)
}
fn doc() -> DocumentMut {
    let mut d = DocumentMut::new();
    d["schema_version"] = value(2);
    d
}
fn row(id: &str, title: &str) -> Table {
    let mut t = Table::new();
    t["id"] = value(id);
    t["title"] = value(title);
    t
}
fn book(id: &str, title: &str) -> String {
    let mut d = doc();
    d["book"] = Item::Table(row(id, title));
    d.to_string()
}
fn rows<'a>(t: &'a mut Table, k: &str) -> Result<&'a mut ArrayOfTables> {
    t.entry(k)
        .or_insert(Item::ArrayOfTables(ArrayOfTables::new()))
        .as_array_of_tables_mut()
        .ok_or_else(bad_manifest)
}
fn has(t: &Table, id: &str) -> bool {
    t.get("id").and_then(Item::as_str) == Some(id)
        || t.iter().any(|(_, v)| {
            v.as_array_of_tables()
                .is_some_and(|a| a.iter().any(|t| has(t, id)))
        })
}
fn prefix(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(p, _)| &path[..=p.len()])
}
type Files = Vec<(String, String)>;
fn apply(root: &Path, files: Files, update: Option<(&str, DocumentMut)>, dry: bool) -> Result<()> {
    for p in root.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        if let Ok(m) = fs::symlink_metadata(p)
            && (!m.is_dir() || is_symlink_or_reparse(&m))
        {
            return Err(io_error());
        }
    }
    for (name, _) in &files {
        if resolve_no_symlink(root, name)
            .map_err(|_| io_error())?
            .try_exists()
            .map_err(|_| io_error())?
        {
            return Err(io_error());
        }
    }
    if dry {
        for (p, _) in files {
            println!("+ {p}")
        }
        if let Some((p, _)) = update {
            println!("~ {p}")
        }
        return Ok(());
    }
    let mut dirs = Vec::new();
    let mut created = Vec::new();
    let result = (|| {
        let mut write = |p: PathBuf, s: String| -> Result<()> {
            let parents = p
                .ancestors()
                .skip(1)
                .take_while(|x| !x.as_os_str().is_empty() && !x.exists())
                .collect::<Vec<_>>();
            for dir in parents.into_iter().rev() {
                fs::create_dir(dir).map_err(|_| io_error())?;
                dirs.push(dir.to_owned());
            }
            let mut f = fs::File::create_new(&p).map_err(|_| io_error())?;
            created.push(p);
            f.write_all(s.as_bytes())
                .and_then(|_| f.sync_all())
                .map_err(|_| io_error())
        };
        for (p, s) in files {
            write(resolve_no_symlink(root, &p).map_err(|_| io_error())?, s)?;
        }
        if let Some((name, d)) = update {
            let dest = resolve_no_symlink(root, name).map_err(|_| io_error())?;
            let tmp = dest.with_extension("toml.texel-new");
            write(tmp.clone(), d.to_string())?;
            fs::rename(tmp, dest).map_err(|_| io_error())?;
        }
        Ok(())
    })();
    if result.is_err() {
        for p in created.into_iter().rev() {
            let _ = fs::remove_file(p);
        }
        for p in dirs.into_iter().rev() {
            let _ = fs::remove_dir(p);
        }
    }
    result
}
impl Create {
    pub fn run(self) -> Result<()> {
        let name = self
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("notes");
        let id = self.id.unwrap_or_else(|| {
            let slug = name.to_ascii_lowercase();
            if texel_core::valid_id(&slug) {
                slug
            } else {
                "notes".into()
            }
        });
        validate(&id)?;
        let title = self.title.as_deref().unwrap_or(name);
        if title.trim().is_empty() || self.language.trim().is_empty() {
            return Err(bad_manifest());
        }
        let mut d = doc();
        let mut p = row(&id, title);
        p["kind"] = value(if self.project {
            "project"
        } else if self.book {
            "book"
        } else {
            "blog"
        });
        p["language"] = value(self.language);
        p["output"] = value("dist/html");
        d["project"] = Item::Table(p);
        d["math"]["renderer"] = value("mathjax");
        d["math"]["font"] = value("newcm");
        d["theme"]["name"] = value("default");
        let mut files = vec![];
        if self.book {
            files.push(("book.toml".into(), book(&id, title)))
        } else {
            let path = if self.project {
                "blog/blog.toml"
            } else {
                "blog.toml"
            };
            d["blog"]["path"] = value(path);
            let mut b = doc();
            b["blog"]["title"] = value(if self.project { "文章" } else { title });
            b["blog"]["collection"] = value(self.collection || self.project);
            if self.blog && !self.collection {
                let mut a = row(&id, title);
                a["source"] = value("index.md");
                rows(b.as_table_mut(), "articles")?.push(a);
                files.push(("index.md".into(), String::new()));
            }
            files.push((path.into(), b.to_string()));
        }
        files.push(("texel.toml".into(), d.to_string()));
        apply(&self.path, files, None, self.dry_run)
    }
}
fn find<'a>(t: &'a mut Table, key: &str, id: &str) -> Result<&'a mut Table> {
    rows(t, key)?
        .iter_mut()
        .find(|r| r.get("id").and_then(Item::as_str) == Some(id))
        .ok_or_else(bad_manifest)
}
impl Add {
    pub fn run(self) -> Result<()> {
        use Kind::*;
        let id = &self.id;
        validate(id)?;
        if (self.notebook && !matches!(self.kind, Blog | Section | Appendix))
            || (self.part.is_some() && self.kind != Chapter)
            || (self.chapter.is_some() && self.kind != Section)
            || (self.book.is_some() && matches!(self.kind, Book | Blog))
        {
            return Err(tr!(
                "参数与内容类型不匹配",
                "Arguments do not match the content type",
                "引数がコンテンツの種類と一致しません"
            ));
        }
        let root = &self.project;
        let mut d = load(root, "texel.toml")?;
        let kind = d
            .get("project")
            .and_then(|v| v.get("kind"))
            .and_then(Item::as_str)
            .ok_or_else(bad_manifest)?
            .to_owned();
        let title = self.title.as_deref().unwrap_or(id);
        if title.trim().is_empty() {
            return Err(bad_manifest());
        }
        let mut t = row(id, title);
        let mut files = vec![];
        let mut manifest = "texel.toml".to_string();
        if matches!(self.kind, Book | Blog) {
            if kind != "project" && !(kind == "blog" && self.kind == Blog) {
                return Err(bad_manifest());
            }
            let path = d
                .get("blog")
                .and_then(|v| v.get("path"))
                .and_then(Item::as_str)
                .map(String::from)
                .or_else(|| (kind == "blog").then(|| "blog.toml".into()));
            if path
                .as_ref()
                .is_some_and(|p| !p.ends_with(".toml") || p == "texel.toml")
            {
                return Err(bad_manifest());
            }
            let mut blog = match &path {
                Some(p) => load(root, p)?,
                None => {
                    let mut b = doc();
                    b["blog"]["title"] = value("文章");
                    b
                }
            };
            if blog.get("blog").is_none() {
                return Err(bad_manifest());
            }
            if has(d.as_table(), id) || has(blog.as_table(), id) {
                return Err(tr!(
                    "作品 ID 重复",
                    "Duplicate work ID",
                    "作品 ID が重複しています"
                ));
            }
            if self.kind == Book {
                let p = format!("books/{id}/book.toml");
                files.push((p.clone(), book(id, title)));
                t.remove("title");
                t["path"] = value(p);
                rows(d.as_table_mut(), "books")?.push(t);
            } else {
                let p = path.as_deref().unwrap_or("blog/blog.toml");
                let (src, body) = template(id, "index", self.notebook);
                files.push((format!("{}{src}", prefix(p)), body));
                t["source"] = value(src);
                rows(blog.as_table_mut(), "articles")?.push(t);
                if path.is_some() {
                    manifest = p.into();
                    d = blog
                } else {
                    files.push((p.into(), blog.to_string()));
                    d["blog"] = Item::Table(Table::new());
                    d["blog"]["path"] = value(p);
                }
            }
        } else {
            manifest = match kind.as_str() {
                "book" if self.book.is_none() => "book.toml".into(),
                "project" => find(
                    d.as_table_mut(),
                    "books",
                    self.book.as_deref().ok_or(tr!(
                        "请指定 --book",
                        "Specify --book",
                        "--book を指定してください"
                    ))?,
                )?
                .get("path")
                .and_then(Item::as_str)
                .ok_or_else(bad_manifest)?
                .into(),
                _ => return Err(bad_manifest()),
            };
            if !manifest.ends_with(".toml") || manifest == "texel.toml" {
                return Err(bad_manifest());
            }
            d = load(root, &manifest)?;
            if d.get("book").and_then(Item::as_table).is_none() {
                return Err(bad_manifest());
            }
            if has(d.as_table(), id) {
                return Err(tr!(
                    "结构 ID 重复",
                    "Duplicate structural ID",
                    "構造 ID が重複しています"
                ));
            }
            if d.get("book").and_then(|b| b.get("layout")).is_some() {
                return Err(tr!(
                    "v2 书籍按章输出，请先移除 book.layout",
                    "v2 books use chapter pages. Remove book.layout first.",
                    "v2 の書籍は章ごとに出力します。先に book.layout を削除してください"
                ));
            }
            let r = d.as_table_mut();
            match self.kind {
                Part if !r.contains_key("chapters") => rows(r, "parts")?.push(t),
                Chapter => {
                    let parent = if let Some(part) = self.part {
                        find(r, "parts", &part)?
                    } else if !r.contains_key("parts") {
                        r
                    } else {
                        return Err(bad_manifest());
                    };
                    if parent.contains_key("source") {
                        return Err(tr!(
                            "该 Part 由 Markdown 编排，请在 Part 文件中引入章",
                            "This part uses Markdown. Include chapters in the part file.",
                            "この部は Markdown で構成されています。部のファイルで章を読み込んでください"
                        ));
                    }
                    rows(parent, "chapters")?.push(t);
                }
                Section | Appendix => {
                    let (src, mut body) = template(
                        if self.kind == Section {
                            "chapters"
                        } else {
                            "appendices"
                        },
                        id,
                        self.notebook,
                    );
                    if self.kind == Section && !self.notebook {
                        body = format!("## {title}\n");
                    }
                    files.push((format!("{}{src}", prefix(&manifest)), body));
                    t["source"] = value(src);
                    if self.kind == Appendix {
                        rows(r, "appendices")?.push(t)
                    } else {
                        let ch = self.chapter.as_deref().ok_or(tr!(
                            "请指定 --chapter",
                            "Specify --chapter",
                            "--chapter を指定してください"
                        ))?;
                        let parent = if r.contains_key("parts") {
                            rows(r, "parts")?
                                .iter_mut()
                                .find_map(|p| find(p, "chapters", ch).ok())
                                .ok_or_else(bad_manifest)?
                        } else {
                            find(r, "chapters", ch)?
                        };
                        if parent.contains_key("source") {
                            return Err(tr!(
                                "该章由 Markdown 编排，请在章文件中写 H2 或引入节",
                                "This chapter uses Markdown. Add H2 headings or include sections in the chapter file.",
                                "この章は Markdown で構成されています。章のファイルに H2 を書くか節を読み込んでください"
                            ));
                        }
                        rows(parent, "sections")?.push(t)
                    }
                }
                _ => return Err(bad_manifest()),
            }
        }
        apply(root, files, Some((&manifest, d)), self.dry_run)
    }
}
fn template(dir: &str, name: &str, nb: bool) -> (String, String) {
    if nb {
        (
            format!("{dir}/{name}.ipynb"),
            r#"{"nbformat":4,"nbformat_minor":5,"metadata":{},"cells":[]}"#.into(),
        )
    } else {
        (format!("{dir}/{name}.md"), String::new())
    }
}
