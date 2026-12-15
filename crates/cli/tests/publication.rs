use std::{fs, path::PathBuf, process::Command};
struct Fixture(PathBuf);
impl Fixture {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "texel-{}-{name}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn run(&self, args: &str, ok: bool) {
        let o = Command::new(env!("CARGO_BIN_EXE_texel"))
            .current_dir(&self.0)
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(
            o.status.success(),
            ok,
            "{args}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
    fn read(&self, p: &str) -> String {
        fs::read_to_string(self.0.join(p)).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn author() {
    let f = Fixture::new("author");
    for s in [
        "site --project",
        "book --book",
        "article --blog",
        "posts --blog --collection",
    ] {
        f.run(&format!("create {s}"), true);
    }
    f.run("add book algebra --project site --dry-run", true);
    assert!(!f.0.join("site/books").exists());
    for s in [
        "book algebra",
        "blog svd --notebook",
        "part basics --book algebra",
        "chapter vectors --book algebra --part basics",
        "section space --book algebra --chapter vectors",
        "appendix symbols --book algebra",
    ] {
        f.run(&format!("add {s} --project site"), true);
    }
    f.run("add blog algebra --project site", false);
    f.run("add blog ../escape --project site", false);
    f.run("add chapter bad --book algebra --project site", false);
    assert!(f.read("site/books/algebra/book.toml").contains("space.md"));
    f.run("add blog next --project article", true);
    assert!(f.0.join("article/index.md").is_file());
}
#[test]
fn publish() {
    let f = Fixture::new("publish");
    f.run("create site --project", true);
    for s in [
        "book algebra",
        "chapter vectors --book algebra",
        "section space --book algebra --chapter vectors",
        "appendix symbols --book algebra",
        "blog svd",
        "blog second",
    ] {
        f.run(&format!("add {s} --project site"), true);
    }
    fs::write(f.0.join("site/blog/svd/index.md"), "## Details\n\nHello").unwrap();
    f.run("build --project site", true);
    assert!(
        f.read("site/dist/html/index.html")
            .contains("books/index.html")
    );
    assert!(
        f.read("site/dist/html/books/index.html")
            .contains("algebra")
    );
    f.run("build --project site --blog svd", true);
    assert!(
        f.read("site/dist/articles/svd/index.html")
            .contains("Hello")
    );
    f.run("build --project site --book algebra", true);
    assert!(
        f.read("site/dist/books/algebra/index.html")
            .contains("symbols")
    );
    f.run("build --project site --blog second --blog svd", true);
    assert!(f.read("site/dist/blog/blog/index.html").contains("second"));
    f.run("build --project site --book algebra --blog svd", false);
    f.run("build --project site --blog missing", false);
}
#[test]
fn cross() {
    let f = Fixture::new("cross");
    f.run("create site --project", true);
    for s in [
        "book algebra",
        "chapter vectors --book algebra",
        "section space --book algebra --chapter vectors",
        "blog svd",
        "blog other",
    ] {
        f.run(&format!("add {s} --project site"), true);
    }
    let src = f.0.join("site/books/algebra/chapters/space.md");
    fs::write(
        &src,
        "## space\n\n::: theorem {#thm-a}\nSpectral $x^2$\n:::\n\nHiddenParagraph @ref(svd::thm-a) ![Matrix](matrix.svg)",
    )
    .unwrap();
    let post = f.0.join("site/blog/svd/index.md");
    fs::write(
        f.0.join("site/blog/svd/plot.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg"><circle r="3"/></svg>"#,
    )
    .unwrap();
    fs::write(
        f.0.join("site/books/algebra/chapters/matrix.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg"><circle r="4"/></svg>"#,
    )
    .unwrap();
    fs::write(
        &post,
        "::: theorem {#thm-a}\nLocal\n:::\n\n@ref(algebra::thm-a) and @thm-a ![Plot](plot.svg)",
    )
    .unwrap();
    fs::write(
        f.0.join("site/blog/other/index.md"),
        "@refs(svd::thm-a, algebra::thm-a)",
    )
    .unwrap();
    f.run("build --project site", true);
    assert!(
        f.read("site/dist/html/articles/svd/index.html")
            .contains("../../books/algebra/chapters/vectors.html#thm-a")
    );
    assert!(!f.read("site/dist/html/search.json").contains("@ref("));
    let book = f.read("site/dist/html/books/algebra/chapters/vectors.html");
    let article = f.read("site/dist/html/articles/svd/index.html");
    assert!(book.contains("alt=\"Plot\"") && !book.contains("@ref("));
    assert!(article.contains("alt=\"Matrix\"") && !article.contains("@ref("));
    f.run("build --project site --blog svd", true);
    let html = f.read("site/dist/articles/svd/index.html");
    assert!(html.contains("aria-disabled=\"true\"") && !html.contains("vectors.html"));
    let js = f.read("site/dist/articles/svd/assets/search-data.js");
    assert!(js.contains("Spectral") && js.contains("x^2") && !js.contains("HiddenParagraph"));
    assert!(
        !f.read("site/dist/articles/svd/search.json")
            .contains("Spectral")
    );
    assert!(!f.0.join("site/dist/articles/svd/books").exists());
    fs::write(&src, "## space\n\n::: theorem {#thm-a}\nChanged\n:::").unwrap();
    f.run("build --project site --blog svd", true);
    assert!(
        f.read("site/dist/articles/svd/assets/search-data.js")
            .contains("Changed")
    );
    fs::write(post, "@ref(algebra::missing)").unwrap();
    f.run("build --project site --blog svd", false);
}
#[test]
fn newcm_with_v1_theme() {
    let f = Fixture::new("academic");
    f.run("create post --blog", true);
    fs::write(
        f.0.join("post/index.md"),
        r"## Chapter

中英文 $x^2$ and $\int_0^1 x \, dx$",
    )
    .unwrap();
    f.run("build --project post", true);
    assert!(
        f.read("post/dist/html/index.html")
            .contains("data-math-font=\"newcm\"")
    );
    assert!(f.read("post/texel.toml").contains("name = \"default\""));
    let default_css = f.read("post/dist/html/assets/theme.css");
    f.run("build --project post --theme default", true);
    assert_eq!(default_css, f.read("post/dist/html/assets/theme.css"));
    f.run("build --project post --theme academic", false);
}

#[test]
fn rollback_and_comments() {
    let f = Fixture::new("rollback");
    f.run("create posts --blog --collection", true);
    let path = f.0.join("posts/blog.toml");
    let original = format!("# editorial order\n{}", f.read("posts/blog.toml"));
    fs::write(&path, &original).unwrap();
    let conflict = f.0.join("posts/blog.toml.texel-new");
    fs::write(&conflict, "user").unwrap();
    f.run("add blog first --project posts", false);
    assert_eq!(f.read("posts/blog.toml"), original);
    assert_eq!(f.read("posts/blog.toml.texel-new"), "user");
    assert!(!f.0.join("posts/first").exists());
    fs::remove_file(conflict).unwrap();
    f.run("add blog first --project posts", true);
    assert!(f.read("posts/blog.toml").starts_with("# editorial order"));
    fs::create_dir(f.0.join("posts/second")).unwrap();
    fs::write(f.0.join("posts/second/index.md"), "draft").unwrap();
    f.run("add blog second --project posts", false);
    assert_eq!(f.read("posts/second/index.md"), "draft");
    f.run("build --project posts --output ../escape", false);
    f.run("build --project posts --output first", false);
}
#[test]
fn book_pair_and_notebook_selection() {
    let f = Fixture::new("books");
    f.run("create site --project", true);
    for id in ["alpha", "beta"] {
        for s in [
            format!("book {id}"),
            format!("part foundations --book {id}"),
            format!("chapter context --part foundations --book {id}"),
            format!("section intro --chapter context --book {id}"),
            format!("appendix extra --book {id}"),
        ] {
            f.run(&format!("add {s} --project site"), true);
        }
        let base = f.0.join(format!("site/books/{id}"));
        let other = if id == "alpha" { "beta" } else { "alpha" };
        fs::write(
            base.join("chapters/intro.md"),
            format!(
                "## intro\n\n::: theorem {{#thm-common}}\n{id}\n:::\n\n@ref({other}::thm-extra)"
            ),
        )
        .unwrap();
        fs::write(
            base.join("appendices/extra.md"),
            "::: theorem {#thm-extra}\nAppendix\n:::",
        )
        .unwrap();
    }
    f.run("add blog compute --notebook --project site", true);
    fs::write(f.0.join("site/blog/compute/index.ipynb"),r#"{"nbformat":4,"nbformat_minor":5,"metadata":{},"cells":[{"cell_type":"code","id":"cell1","metadata":{},"execution_count":null,"outputs":[],"source":["print(42)"]}]}"#).unwrap();
    f.run("build --project site --book alpha --execute", true);
    f.run("build --project site --blog compute --execute", false);
    f.run("build --project site", true);
    let html = f.read("site/dist/html/books/beta/pages/extra.html");
    assert!(
        html.contains("A.1") && html.contains("../../../books/alpha/chapters/context.html#intro")
    );
    let manifest = f.read("site/dist/html/manifest.json");
    f.run("build --project site --no-cache", true);
    assert_eq!(manifest, f.read("site/dist/html/manifest.json"));
}
#[test]
fn post_bibliography_and_brand() {
    let f = Fixture::new("bib");
    f.run("create essay --blog", true);
    let dir = f.0.join("essay");
    fs::write(
        dir.join("texel.toml"),
        format!(
            "{}\n[appearance]\nfavicon = \"icon.svg\"\n[bibliography]\nsources = [\"refs.bib\"]\n",
            f.read("essay/texel.toml")
        ),
    )
    .unwrap();
    fs::write(
        dir.join("icon.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(0)</script><circle r="5"/></svg>"#,
    )
    .unwrap();
    fs::write(dir.join("refs.bib"),"@book{knuth, author={Donald Knuth}, title={The Art of Computer Programming}, year={1968},publisher={Addison-Wesley}}").unwrap();
    fs::write(dir.join("index.md"), "## History\n\nKnuth [@knuth].").unwrap();
    f.run("build --project essay", true);
    assert!(
        f.read("essay/dist/html/references.html")
            .to_lowercase()
            .contains("knuth")
    );
    let page = f.read("essay/dist/html/index.html");
    assert!(!page.contains("assets/favicon.svg") && page.contains("references.html"));
}
