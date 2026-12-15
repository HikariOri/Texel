import os
from pathlib import Path
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel")))

BOOK_TOML = """schema_version = 2

[book]
id = "algebra"
title = "线性代数"
subtitle = "矩阵与谱"
authors = ["林知"]
date = "2026-01-10"
updated = "2026-03-01"
tags = ["数学", "教材"]

[[parts]]
id = "part-main"
title = "基础"

[[parts.chapters]]
id = "ch-main"
title = "特征值"
source = "main.md"
tags = ["特征值", "数学"]
"""

BOOK_MD = """# 特征值

## 谱定理 {#sec-spec}

::: theorem {#thm-base title="实对称阵谱定理"}
任意实对称矩阵均可正交对角化。
:::
"""

BLOG_TOML = """schema_version = 2

[blog]
title = "随笔"

[[articles]]
id = "first"
title = "2026 笔记方法"
source = "first.md"
date = "2026-03-10"
updated = "2026-04-02"
summary = "记录数学写作与站点工作流。"
tags = ["设计", "数学"]

[[articles]]
id = "earlier"
title = "2025 旧文回顾"
source = "earlier.md"
date = "2025-11-20"
summary = "去年秋天的线性代数随笔。"
tags = ["数学"]

[[articles]]
id = "undated"
title = "随手记"
source = "undated.md"
tags = ["杂谈"]
"""

ABOUT_MD = """# 关于我

我是林知，研究数学与静态编译系统，常在笔记中引用 @ref(algebra::thm-base)。

> [!note]
> 联系方式与开源项目均列在页面顶部。

内联公式 $e^{i\\pi}+1=0$。
"""


def write_tree(root: Path, files: dict[str, str]) -> Path:
    for rel, content in files.items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(content, encoding="utf-8")
    return root


def make_site(root: Path, extra_root_toml: str = "", blog_toml: str = BLOG_TOML) -> Path:
    texel_toml = f"""schema_version = 2

[project]
kind = "project"
title = "林知的主页"
description = "数学笔记与随笔"
language = "zh-CN"

[profile]
name = "林知"
bio = "整理数学分析与代数笔记。"

[[profile.links]]
label = "GitHub"
url = "https://github.com/example"

[about]
path = "about.md"
title = "关于"

[footer]
text = "© 2026 林知"

[[books]]
id = "algebra"
path = "algebra/book.toml"

[blog]
path = "blog/blog.toml"

[math]
renderer = "mathjax"
mode = "dynamic"
{extra_root_toml}
"""
    return write_tree(
        root,
        {
            "texel.toml": texel_toml,
            "about.md": ABOUT_MD,
            "algebra/book.toml": BOOK_TOML,
            "algebra/main.md": BOOK_MD,
            "blog/blog.toml": blog_toml,
            "blog/first.md": "# 2026 笔记方法\n\n## 正文 {#sec-body}\n\n" + ("这是一段用于测试字数与阅读时长计算的中文正文，包含 English words 和公式 $x^2+y^2=1$。\n\n" * 10),
            "blog/earlier.md": "# 2025 旧文回顾\n\n简短回顾 @ref(algebra::thm-base)。\n",
            "blog/undated.md": "# 随手记\n\n一条没有日期的短笔记。\n",
        },
    )


def run_texel(project: Path, *args: str):
    return subprocess.run(
        [str(BIN), *args, "--project", str(project)],
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def test_personal_site_about_updated_stats_and_aggregate_pages(tmp_path):
    site = make_site(tmp_path / "site")
    res = run_texel(site, "build")
    assert res.returncode == 0, res.stdout + res.stderr
    out = site / "dist/html"

    # 0. Homepage stays pure homepage without mixing book/article listings; chapter omits redundant top TOC.
    home_html = (out / "index.html").read_text(encoding="utf-8")
    assert 'href="books/index.html"' in home_html and 'href="blog/index.html"' in home_html
    assert "tx-books" not in home_html and "tx-articles" not in home_html

    # 1. About page compiles with full Texel pipeline & cross-work ref + backlink.
    about_html = (out / "about/index.html").read_text(encoding="utf-8")
    assert 'class="tx-shell-home' in about_html
    assert "tx-callout-note" in about_html
    assert "../books/algebra/chapters/ch-main.html#thm-base" in about_html
    book_index = (out / "books/algebra/index.html").read_text(encoding="utf-8")
    assert "tx-tags" in book_index and "教材" in book_index
    assert "../../tags/index.html#tag-" in book_index
    book_ch = (out / "books/algebra/chapters/ch-main.html").read_text(encoding="utf-8")
    assert "../../about/index.html" in book_ch
    assert "tx-chapter-toc" not in book_ch
    assert "tx-chapter-tags" in book_ch and "特征值" in book_ch
    assert "../../../tags/index.html#tag-" in book_ch

    # 2. Article updated date & deterministic reading stats appear across pages.
    post_html = (out / "articles/first/index.html").read_text(encoding="utf-8")
    assert '更新于 <time datetime="2026-04-02">2026-04-02</time>' in post_html
    assert 'class="tx-reading-stats"' in post_html
    assert "分钟" in post_html
    assert "../../tags/index.html#tag-" in post_html

    # 3. Dedicated books/, blog/, blog/archives/, and unified tags/ pages exist and link properly.
    books_html = (out / "books/index.html").read_text(encoding="utf-8")
    assert 'href="algebra/index.html"' in books_html
    assert "线性代数" in books_html
    assert "教材" in books_html and "../tags/index.html#tag-" in books_html

    blog_html = (out / "blog/index.html").read_text(encoding="utf-8")
    assert "2026 笔记方法" in blog_html and "2025 旧文回顾" in blog_html
    assert blog_html.index("2026 笔记方法") < blog_html.index("2025 旧文回顾")
    assert '更新于 <time datetime="2026-04-02">2026-04-02</time>' in blog_html
    assert 'class="tx-reading-stats"' in blog_html

    archives_html = (out / "blog/archives/index.html").read_text(encoding="utf-8")
    assert "2026" in archives_html and "2025" in archives_html and "未标日期" in archives_html
    assert archives_html.index("2026") < archives_html.index("2025") < archives_html.index("未标日期")
    assert 'href="../../articles/first/index.html"' in archives_html

    tags_html = (out / "tags/index.html").read_text(encoding="utf-8")
    assert "数学" in tags_html and "设计" in tags_html and "杂谈" in tags_html
    assert "教材" in tags_html and "特征值" in tags_html
    assert 'href="../articles/first/index.html"' in tags_html
    assert 'href="../books/algebra/index.html"' in tags_html
    assert 'href="../books/algebra/chapters/ch-main.html"' in tags_html

    # 4. Byte-level determinism across repeated builds.
    snap1 = {p.relative_to(out).as_posix(): p.read_bytes() for p in sorted(out.rglob("*.html"))}
    res2 = run_texel(site, "build", "--no-cache")
    assert res2.returncode == 0, res2.stdout + res2.stderr
    snap2 = {p.relative_to(out).as_posix(): p.read_bytes() for p in sorted(out.rglob("*.html"))}
    assert snap1 == snap2


def test_custom_nav_rewrites_relative_links_across_depths(tmp_path):
    nav_toml = """
[[nav]]
label = "专栏"
href = "blog/index.html"

[[nav]]
label = "关于我"
href = "about/index.html"

[[nav]]
label = "GitHub"
href = "https://github.com/example"
"""
    site = make_site(tmp_path / "custom-nav", extra_root_toml=nav_toml)
    res = run_texel(site, "build")
    assert res.returncode == 0, res.stdout + res.stderr
    out = site / "dist/html"

    home = (out / "index.html").read_text(encoding="utf-8")
    about = (out / "about/index.html").read_text(encoding="utf-8")
    archives = (out / "blog/archives/index.html").read_text(encoding="utf-8")

    assert '<a href="blog/index.html">专栏</a>' in home
    assert '<a href="about/index.html">关于我</a>' in home
    assert '<a href="../blog/index.html">专栏</a>' in about
    assert '<a href="../../about/index.html">关于我</a>' in archives
    assert 'href="https://github.com/example"' in archives


@pytest.mark.parametrize(
    "case, mutate",
    [
        ("updated-before-date", lambda d: (d / "blog/blog.toml").write_text(BLOG_TOML.replace('updated = "2026-04-02"', 'updated = "2026-02-01"'), encoding="utf-8")),
        ("bad-updated-format", lambda d: (d / "blog/blog.toml").write_text(BLOG_TOML.replace('updated = "2026-04-02"', 'updated = "2026/04/02"'), encoding="utf-8")),
        ("about-escape", lambda d: (d / "texel.toml").write_text((d / "texel.toml").read_text(encoding="utf-8").replace('path = "about.md"', 'path = "../about.md"'), encoding="utf-8")),
        ("about-not-md", lambda d: (d / "texel.toml").write_text((d / "texel.toml").read_text(encoding="utf-8").replace('path = "about.md"', 'path = "about.ipynb"'), encoding="utf-8")),
        ("nav-js-url", lambda d: (d / "texel.toml").write_text((d / "texel.toml").read_text(encoding="utf-8") + '\n[[nav]]\nlabel = "XSS"\nhref = "javascript:alert(1)"\n', encoding="utf-8")),
        ("nav-empty-label", lambda d: (d / "texel.toml").write_text((d / "texel.toml").read_text(encoding="utf-8") + '\n[[nav]]\nlabel = "  "\nhref = "about/index.html"\n', encoding="utf-8")),
        ("nav-parent-traversal", lambda d: (d / "texel.toml").write_text((d / "texel.toml").read_text(encoding="utf-8") + '\n[[nav]]\nlabel = "Out"\nhref = "../secret.html"\n', encoding="utf-8")),
        ("empty-article-tag", lambda d: (d / "blog/blog.toml").write_text(BLOG_TOML.replace('tags = ["杂谈"]', 'tags = ["  "]'), encoding="utf-8")),
        ("empty-book-tag", lambda d: (d / "algebra/book.toml").write_text(BOOK_TOML.replace('tags = ["数学", "教材"]', 'tags = [""]'), encoding="utf-8")),
        ("empty-chapter-tag", lambda d: (d / "algebra/book.toml").write_text(BOOK_TOML.replace('tags = ["特征值", "数学"]', 'tags = [" "]'), encoding="utf-8")),
    ],
)
def test_invalid_personal_site_configs_fail_with_e0002(tmp_path, case, mutate):
    site = make_site(tmp_path / case)
    mutate(site)
    res = run_texel(site, "check")
    assert res.returncode != 0, res.stdout + res.stderr
    assert "E0002" in (res.stdout + res.stderr)


def test_standalone_book_and_book_only_site_support_book_and_chapter_tags(tmp_path):
    standalone = write_tree(
        tmp_path / "standalone",
        {
            "texel.toml": 'schema_version = 2\n[project]\nkind = "book"\ntitle = "分析讲义"\nlanguage = "zh-CN"\n',
            "book.toml": """schema_version = 2

[book]
id = "analysis"
title = "分析讲义"
tags = ["分析", "分析"]

[[chapters]]
id = "ch-limits"
title = "极限"
source = "limits.md"
tags = ["数列", "分析"]

[[chapters]]
id = "ch-plain"
title = "实数"
source = "plain.md"
""",
            "limits.md": "# 极限\n\n## 数列极限 {#sec-seq}\n\n正文。\n",
            "plain.md": "# 实数\n\n正文。\n",
        },
    )
    res = run_texel(standalone, "build")
    assert res.returncode == 0, res.stdout + res.stderr
    out = standalone / "dist/html"
    index_html = (out / "index.html").read_text(encoding="utf-8")
    ch_limits = (out / "chapters/ch-limits.html").read_text(encoding="utf-8")
    ch_plain = (out / "chapters/ch-plain.html").read_text(encoding="utf-8")
    tags_html = (out / "tags.html").read_text(encoding="utf-8")
    assert 'href="tags.html#tag-' in index_html
    assert index_html.count(">分析<") == 1
    assert "tx-chapter-tags" in ch_limits and 'href="../tags.html#tag-' in ch_limits
    assert "tx-chapter-tags" not in ch_plain
    assert "数列" in tags_html and "分析" in tags_html
    assert 'href="index.html"' in tags_html and 'href="chapters/ch-limits.html"' in tags_html

    book_only_site = write_tree(
        tmp_path / "books-only",
        {
            "texel.toml": """schema_version = 2
[project]
kind = "project"
title = "书库"
language = "zh-CN"

[[books]]
id = "algebra"
path = "algebra/book.toml"
""",
            "algebra/book.toml": BOOK_TOML,
            "algebra/main.md": BOOK_MD,
        },
    )
    res2 = run_texel(book_only_site, "build")
    assert res2.returncode == 0, res2.stdout + res2.stderr
    out2 = book_only_site / "dist/html"
    assert (out2 / "tags/index.html").is_file()
    site_tags = (out2 / "tags/index.html").read_text(encoding="utf-8")
    assert "教材" in site_tags and "特征值" in site_tags
    assert 'href="../books/algebra/index.html"' in site_tags
    assert 'href="../books/algebra/chapters/ch-main.html"' in site_tags
    assert 'href="tags/index.html"' in (out2 / "index.html").read_text(encoding="utf-8")


def test_about_rejected_on_standalone_book(tmp_path):
    book = write_tree(
        tmp_path / "book",
        {
            "texel.toml": 'schema_version = 2\n[project]\nkind = "book"\ntitle = "书"\n[about]\npath = "about.md"\n',
            "book.toml": BOOK_TOML,
            "main.md": BOOK_MD,
            "about.md": "# 关于\n\n内容。\n",
        },
    )
    res = run_texel(book, "check")
    assert res.returncode != 0
    assert "E0002" in (res.stdout + res.stderr)
