"""Acceptance for M16: work dates, localized home groups, owner profile and footer."""
import os
from pathlib import Path
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()
AVATAR = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="5"/></svg>'

SITE = """schema_version = 2

[project]
kind = "project"
title = "个人站点"
description = "笔记与短文"
language = "{language}"

[profile]
name = "林知"
bio = "研究数值分析"
avatar = "avatar.svg"

[[profile.links]]
label = "GitHub"
url = "https://github.com/example"

[[profile.links]]
label = "邮箱"
url = "mailto:me@example.org"

[footer]
text = "© 2026 林知 <CC BY 4.0>"

[[books]]
id = "algebra"
path = "algebra/book.toml"

[[books]]
id = "plain"
path = "plain/book.toml"

[blog]
path = "blog/blog.toml"
"""

BOOK = """schema_version = 2

[book]
id = "algebra"
title = "线性代数"
subtitle = "从矩阵到谱"
authors = ["林知", "周行"]
date = "2026-01-15"
updated = "2026-12-01"
description = "读书笔记"

[[chapters]]
id = "ch-one"
title = "矩阵"
source = "one.md"
"""

PLAIN = """schema_version = 2

[book]
id = "plain"
title = "空白之书"

[[chapters]]
id = "ch-plain"
title = "开始"
source = "plain.md"
"""

BLOG = """schema_version = 2

[blog]
title = "随笔"
collection = true

[[articles]]
id = "svd"
title = "奇异值分解"
source = "svd.md"
date = "2026-12-12"
author = "林知"
tags = ["线性代数", "分解"]
summary = "从谱定理出发"

[[articles]]
id = "bare"
title = "无元数据"
source = "bare.md"
"""


def write(root: Path, files: dict[str, str]) -> Path:
    for rel, text in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return root


def site(tmp_path: Path, language: str = "zh-CN", **overrides: str) -> Path:
    files = {
        "texel.toml": SITE.format(language=language),
        "avatar.svg": AVATAR,
        "algebra/book.toml": BOOK,
        "algebra/one.md": "# 矩阵\n\n## 定义 {#sec-def}\n\n正文。\n",
        "plain/book.toml": PLAIN,
        "plain/plain.md": "# 开始\n\n正文。\n",
        "blog/blog.toml": BLOG,
        "blog/svd.md": "## 分解\n\n正文。\n",
        "blog/bare.md": "正文。\n",
    }
    files.update(overrides)
    return write(tmp_path / "site", files)


def texel(project: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run([BIN, *args, "--project", project], capture_output=True, encoding="utf-8", timeout=120)


def built(project: Path) -> Path:
    result = texel(project, "build")
    assert result.returncode == 0, result.stdout + result.stderr
    return project / "dist/html"


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def test_home_shows_metadata_profile_and_localized_groups(tmp_path):
    out = built(site(tmp_path))
    index = read(out / "index.html")
    books_page = read(out / "books/index.html")
    blog_page = read(out / "blog/index.html")
    assert '<a href="books/index.html">书籍</a><a href="blog/index.html">随笔</a>' in index
    assert "Books" not in index and "Articles" not in index
    assert "tx-books" not in index and "tx-articles" not in index
    assert "<h1>书籍</h1>" in books_page
    book = books_page[books_page.index('href="algebra/index.html"'):books_page.index('href="plain/index.html"')]
    assert '<p class="tx-subtitle">从矩阵到谱</p>' in book
    assert '<span class="tx-authors">林知、周行</span>' in book
    assert '<time datetime="2026-01-15">2026-01-15</time>' in book
    assert '<span class="tx-updated">更新于 <time datetime="2026-12-01">2026-12-01</time></span>' in book
    plain = books_page[books_page.index('href="plain/index.html"'):books_page.index("</ul>")]
    assert "tx-meta" not in plain and "tx-subtitle" not in plain
    article = blog_page[blog_page.index('href="../articles/svd/index.html"'):blog_page.index('href="../articles/bare/index.html"')]
    assert "线性代数" in article and "分解" in article
    assert '<time datetime="2026-12-12">2026-12-12</time>' in article
    assert '<p class="tx-description">从谱定理出发</p>' in article
    profile = index[index.index('<section class="tx-profile">'):index.index("</section>")]
    assert 'class="tx-avatar" src="assets/' in profile
    assert '<p class="tx-profile-name">林知</p><p class="tx-profile-bio">研究数值分析</p>' in profile
    assert '<a rel="me noopener" href="https://github.com/example">GitHub</a>' in profile
    assert '<a rel="me noopener" href="mailto:me@example.org">邮箱</a>' in profile


def test_work_pages_show_dates_and_every_page_has_footer(tmp_path):
    out = built(site(tmp_path))
    book = read(out / "books/algebra/index.html")
    assert '<p class="tx-subtitle">从矩阵到谱</p>' in book
    assert '更新于 <time datetime="2026-12-01">' in book
    svd = read(out / "articles/svd/index.html")
    assert '<ul class="tx-tags">' in svd and ">线性代数<" in svd and ">分解<" in svd
    assert "../../tags/index.html#tag-" in svd
    assert "tx-meta" not in read(out / "articles/bare/index.html")
    footer = '<footer class="tx-footer"><p>© 2026 林知 &lt;CC BY 4.0&gt;</p></footer>'
    for page in ("index.html", "graph.html", "books/algebra/index.html", "books/algebra/chapters/ch-one.html",
                 "books/algebra/graph.html", "articles/svd/index.html", "articles/bare/index.html"):
        html = read(out / page)
        assert html.count(footer) == 1, page
        assert html.index(footer) > html.rindex("</main>"), page


def test_english_site_uses_english_labels(tmp_path):
    out = built(site(tmp_path, language="en"))
    index = read(out / "index.html")
    books_page = read(out / "books/index.html")
    assert '<a href="books/index.html">Books</a><a href="blog/index.html">随笔</a>' in index
    assert "<h1>Books</h1>" in books_page
    assert '<span class="tx-authors">林知, 周行</span>' in books_page
    assert '<span class="tx-updated">Updated <time datetime="2026-12-01">' in books_page


def test_standalone_book_supports_dates_and_footer(tmp_path):
    project = write(tmp_path / "book", {
        "texel.toml": 'schema_version = 2\n[project]\nkind = "book"\ntitle = "线性代数"\n[footer]\ntext = "版权所有"\n',
        "book.toml": BOOK,
        "one.md": "# 矩阵\n\n## 定义 {#sec-def}\n\n正文。\n",
    })
    out = built(project)
    index = read(out / "index.html")
    assert '<time datetime="2026-01-15">' in index
    assert '<footer class="tx-footer"><p>版权所有</p></footer>' in read(out / "chapters/ch-one.html")


@pytest.mark.parametrize("name, overrides", [
    ("updated-before-date", {"algebra/book.toml": BOOK.replace('updated = "2026-12-01"', 'updated = "2025-12-01"')}),
    ("bad-month", {"algebra/book.toml": BOOK.replace('date = "2026-01-15"', 'date = "2026-13-01"')}),
    ("slashes", {"algebra/book.toml": BOOK.replace('date = "2026-01-15"', 'date = "2026/01/15"')}),
    ("datetime", {"algebra/book.toml": BOOK.replace('date = "2026-01-15"', 'date = "2026-01-15T08:00:00"')}),
    ("script-link", {"texel.toml": SITE.format(language="zh-CN").replace("https://github.com/example", "javascript:alert(1)")}),
    ("empty-label", {"texel.toml": SITE.format(language="zh-CN").replace('label = "GitHub"', 'label = " "')}),
    ("empty-name", {"texel.toml": SITE.format(language="zh-CN").replace('name = "林知"', 'name = ""')}),
    ("empty-footer", {"texel.toml": SITE.format(language="zh-CN").replace('text = "© 2026 林知 <CC BY 4.0>"', 'text = ""')}),
    ("unknown-field", {"texel.toml": SITE.format(language="zh-CN").replace('bio = "研究数值分析"', 'bio = "x"\nemail = "x"')}),
    ("missing-avatar", {"avatar.svg": ""} ),
])
def test_invalid_metadata_is_rejected(tmp_path, name, overrides):
    project = site(tmp_path, **overrides)
    if name == "missing-avatar":
        (project / "avatar.svg").unlink()
    result = texel(project, "check")
    assert result.returncode != 0, name
    assert "error[E0" in result.stdout + result.stderr, result.stdout + result.stderr
    assert not (project / "dist").exists()


def test_profile_is_rejected_for_standalone_book(tmp_path):
    project = write(tmp_path / "book", {
        "texel.toml": 'schema_version = 2\n[project]\nkind = "book"\ntitle = "书"\n[profile]\nname = "林知"\n',
        "book.toml": PLAIN.replace('source = "plain.md"', 'source = "plain.md"'),
        "plain.md": "# 开始\n\n正文。\n",
    })
    result = texel(project, "check")
    assert result.returncode != 0
    assert "E0002" in result.stdout + result.stderr
