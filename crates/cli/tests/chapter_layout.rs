//! M11. Exercise the shipped CLI and inspect its real publication.
use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};

const BOOK: &str = r#"schema_version = 2
[book]
id = "math"
title = "分析"
layout = "chapter"
[[parts]]
id = "part-main"
title = "基础"
[[parts.chapters]]
id = "ch-one"
title = "极限"
"#;
const SINGLE: &str = "source = \"one.md\"\n";
const SPLIT: &str = r#"[[parts.chapters.sections]]
id = "sec-a"
title = "定义"
source = "a.md"
[[parts.chapters.sections]]
id = "sec-b"
title = "例子"
source = "b.md"
"#;
const A: &str = "## 定义 {#sec-a}\n\n参见 @sec-b 和 @thm-demo。\n\n### 补充 {#sec-more}\n";
const B: &str = "## 例子 {#sec-b}\n\n::: theorem {#thm-demo}\n见 @sec-a。\n:::\n";

struct Book(PathBuf);
impl Drop for Book {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Book {
    fn new(name: &str, chapters: &str) -> Self {
        let root = std::env::temp_dir().join(format!("texel-m11-{name}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let b = Book(root);
        b.write(
            "texel.toml",
            "schema_version=2\n[project]\nkind='book'\ntitle='分析'\nlanguage='zh-CN'\n",
        );
        b.write("book.toml", &format!("{BOOK}{chapters}"));
        b.write("one.md", &format!("# 极限\n\n{A}\n{B}"));
        b.write("a.md", A);
        b.write("b.md", B);
        b
    }
    fn write(&self, path: &str, text: &str) {
        fs::write(self.0.join(path), text).unwrap();
    }
    fn out(&self, path: &str) -> String {
        fs::read_to_string(self.0.join("dist/html").join(path)).unwrap()
    }
    fn run(&self, args: &str, ok: bool) -> Value {
        let out = Command::new(env!("CARGO_BIN_EXE_texel"))
            .current_dir(&self.0)
            .args(args.split_whitespace())
            .arg("--json")
            .output()
            .unwrap();
        let json: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(out.status.success(), ok, "{json}");
        json
    }
}
#[test]
fn single_and_split_produce_the_same_chapter() {
    let mut pages = vec![];
    for (name, manifest) in [("single", SINGLE), ("split", SPLIT)] {
        let b = Book::new(name, manifest);
        b.run("check", true);
        let report = b.run("build", true);
        assert_eq!(report["stats"]["sections"], 2);
        let html = b.out("chapters/ch-one.html");
        assert_eq!(html.matches("<h1").count(), 1);
        assert_eq!(html.matches("<h2").count(), 2);
        assert!(html.contains("href=\"#sec-b\"") && html.contains("href=\"#thm-demo\""));
        assert!(html.contains("id=\"sec-a\"") && html.contains("id=\"sec-b\""));
        assert!(!b.0.join("dist/html/pages/sec-a.html").exists());
        for path in [
            "index.html",
            "parts/part-main.html",
            "graph.json",
            "search.json",
        ] {
            assert!(b.out(path).contains("chapters/ch-one.html#sec-b"), "{path}");
        }
        let symbols: Value = serde_json::from_str(&b.out("symbols.json")).unwrap();
        assert_eq!(symbols["sec-more"]["number"], "1.1.1");
        assert_eq!(symbols["thm-demo"]["number"], "1.2.1");
        assert_eq!(symbols["thm-demo"]["href"], "chapters/ch-one.html#thm-demo");
        let before = b.out("manifest.json");
        assert_eq!(b.run("build", true)["stats"]["reused_pages"], 1);
        b.run("build --no-cache", true);
        assert_eq!(b.out("manifest.json"), before);
        // Backlinks retain the actual source file even when the content is identical.
        assert!(html.contains(if name == "single" {
            ">one.md<"
        } else {
            ">b.md<"
        }));
        pages.push(
            html.replace(">one.md<", ">source<")
                .replace(">a.md<", ">source<")
                .replace(">b.md<", ">source<"),
        );
    }
    assert_eq!(pages[0], pages[1]);
}
#[test]
fn conflicts_point_to_both_files_and_preserve_output() {
    for (name, manifest, source, bad, title) in [
        (
            "wrongchapter",
            SINGLE,
            "one.md",
            "# 错误\n\n## 定义\n",
            "极限",
        ),
        ("wrongsection", SPLIT, "b.md", "## 错误\n", "例子"),
    ] {
        let b = Book::new(name, manifest);
        b.run("build", true);
        let before = b.out("manifest.json");
        b.write(source, bad);
        let r = b.run("build", false);
        assert_eq!(r["diagnostics"].as_array().unwrap().len(), 1, "{r}");
        let d = &r["diagnostics"][0];
        assert_eq!(d["code"], "E0105", "{r}");
        assert_eq!(d["primary"]["source"], source);
        assert_eq!(d["position"]["line"], 1);
        let rel = &d["related"][0];
        assert_eq!(rel["source"], "book.toml");
        let raw = format!("{BOOK}{manifest}");
        let span = rel["start"].as_u64().unwrap() as usize..rel["end"].as_u64().unwrap() as usize;
        assert_eq!(&raw[span], format!("\"{title}\""));
        assert_eq!(b.out("manifest.json"), before);
    }
}
#[test]
fn invalid_structure_is_rejected() {
    let b = Book::new("bad", SPLIT);
    for bad in [
        "",
        "# 定义\n",
        "正文\n## 定义\n",
        "## 定义\n## 例子\n",
        "## 定义\n#### 跳级\n",
        "## 定义\n# 重复\n",
        "## 定义 {#sec-b}\n",
    ] {
        b.write("a.md", bad);
        let r = b.run("check", false);
        assert!(
            r["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E0105"),
            "{r}"
        );
    }
    b.write("book.toml", &format!("{BOOK}{SINGLE}{SPLIT}"));
    assert_eq!(b.run("check", false)["diagnostics"][0]["code"], "E0002");
}

#[test]
fn cross_chapter_links_and_cached_edits() {
    let b = Book::new(
        "cross",
        &format!("{SPLIT}\n[[parts.chapters]]\nid='ch-two'\ntitle='导数'\nsource='two.md'\n"),
    );
    let second = "# 导数\n\n引言。\n\n~~~md\n## 不是节\n~~~\n\n## 微分\n\n见 @thm-demo。\n";
    b.write("two.md", second);
    b.write("a.md", &format!("{A}\n参见 @sec-ch-two-1。\n"));
    let report = b.run("build", true);
    assert_eq!(report["stats"]["sections"], 3);
    let a = b.out("chapters/ch-one.html");
    let c = b.out("chapters/ch-two.html");
    assert!(a.contains("href=\"ch-two.html#sec-ch-two-1\""));
    assert!(c.contains("href=\"ch-one.html#thm-demo\""));
    assert!(a.contains("data-backlink-from=\"sec-ch-two-1\""));
    assert!(c.contains("引言。") && c.contains("2.1</span>微分"));
    assert!(!b.out("index.html").contains("auto-intro-"));
    for path in ["graph.json", "search.json", "symbols.json"] {
        assert!(!b.out(path).contains("auto-intro-"), "{path}");
    }
    b.write("two.md", &second.replace("引言。", "导言已改。"));
    let stats = &b.run("build", true)["stats"];
    assert_eq!(stats["rendered_pages"], 1, "{stats}");
    assert_eq!(stats["reused_pages"], 1);
    assert!(b.out("chapters/ch-two.html").contains("导言已改。"));
    let incremental = b.out("manifest.json");
    b.run("build --no-cache", true);
    assert_eq!(incremental, b.out("manifest.json"));
}

#[test]
fn flat_book_and_authoring() {
    let b = Book::new("flat", "");
    b.write(
        "book.toml",
        "schema_version=2\n[book]\nid='math'\ntitle='分析'\nlayout='chapter'\n",
    );
    for args in [
        "add chapter ch-start --title 开始",
        "add section sec-one --chapter ch-start --title 简介",
    ] {
        assert!(
            Command::new(env!("CARGO_BIN_EXE_texel"))
                .current_dir(&b.0)
                .args(args.split_whitespace())
                .status()
                .unwrap()
                .success()
        );
    }
    b.run("build", true);
    assert!(b.out("chapters/ch-start.html").contains("简介"));
    b.write("book.toml", &format!("{BOOK}{SINGLE}"));
    for text in [
        "## 极限\n",
        "引言\n# 极限\n",
        "# 极限\n# 极限\n",
        "# 极限\n### 跳级\n",
        "# 极限\n##\n",
    ] {
        b.write("one.md", text);
        assert_eq!(b.run("check", false)["diagnostics"][0]["code"], "E0105");
    }
    b.write("one.md", "# 极限\n\n只有正文。\n");
    b.run("build", true);
    assert!(b.out("chapters/ch-one.html").contains("只有正文。"));
    b.write("one.md", "# 极限\n\n## 一 {#sec-x}\n\n## 二 {#sec-x}\n");
    let duplicate = &b.run("check", false)["diagnostics"][0];
    assert_eq!(duplicate["code"], "E0202");
    assert_eq!(duplicate["position"]["line"], 5);
    assert_eq!(duplicate["related"][0]["source"], "one.md");
}

#[test]
fn mixed_inputs_do_not_reserve_author_ids() {
    let b = Book::new(
        "mixed",
        &format!(
            "{SINGLE}\n[[parts.chapters]]\nid='ch-two'\ntitle='导数'\n[[parts.chapters.sections]]\nid='sec-ch-one-body'\ntitle='导数的定义'\nsource='two.md'\n"
        ),
    );
    b.write("two.md", "## 导数的定义\n\n@sec-a");
    b.run("build", true);
    assert!(
        b.out("chapters/ch-two.html")
            .contains("id=\"sec-ch-one-body\"")
    );
}
