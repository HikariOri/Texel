"""Author-facing diagnostics from the real CLI, against temporary source files."""
import json
import os
from pathlib import Path
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()
SITE = """schema_version = 2
[project]
kind = "project"
title = "中文"
[[books]]
id = "math"
path = "draft/book.toml"
"""
BOOK = """schema_version = 2
[book]
id = "math"
title = "极限"
[[chapters]]
id = "ch-one"
title = "极限"
source = "one.md"
"""
BLOG = """schema_version = 2
[blog]
title = "随笔"
[[articles]]
id = "post"
title = "极限"
source = "one.md"
"""
V1 = """schema_version = 1
[[parts]]
id = "part-main"
title = "序"
[[parts.chapters]]
id = "ch-main"
title = "序"
[[parts.chapters.sections]]
id = "sec-main"
title = "极限"
source = "one.md"
"""


def write(root, path, content):
    file = root / path
    file.parent.mkdir(exist_ok=True, parents=True)
    file.write_bytes(content.replace("\n", "\r\n").encode())
    return file


def run(root, *args, code=0):
    result = subprocess.run([BIN, *args], cwd=root, env={**os.environ, "LC_ALL": "zh_CN.UTF-8"},
                            capture_output=True, encoding="utf-8", timeout=20)
    assert result.returncode == code, (result.stdout, result.stderr)
    return result


def diagnostic(root, code):
    result = run(root, "build", "--json", code=code)
    diag, = json.loads(result.stdout)["diagnostics"]
    plain = run(root, "check", code=code).stderr
    assert diag["message"] in plain
    assert diag["hint"] and diag["hint"] in plain
    assert "private-value" not in plain + result.stdout
    return diag, plain


@pytest.mark.parametrize("path,content,key,candidate", [
    ("texel.toml", SITE.replace('title = "中文"', 'titlle = "private-value"'), "titlle", "title"),
    ("texel.toml", SITE + '[math]\n  "rendrer" = "private-value"\n', '"rendrer"', "renderer"),
    ("texel.toml", SITE + '[profile]\nname="甲"\n[[profile.links]]\nlabal="private-value"\n', "labal", "label"),
    ("texel.toml", SITE + '[graph]\nmax_local_nods = 8\n', "max_local_nods", "max_local_nodes"),
    ("texel.toml", SITE + '[math.macros]\nRR="x"\n[environments.note.attributes.tag]\ntype="string"\nreqired=true\n', "reqired", "required"),
    ("texel.toml", SITE + '[numbering.counters.formula]\nformt = "private-value"\n', "formt", "format"),
    ("texel.toml", SITE + '[footer]\ntxet = "private-value"\n', "txet", "text"),
    ("draft/book.toml", BOOK.replace("source =", "soruce ="), "soruce", "source"),
    ("draft/book.toml", BOOK + '[math]\nrenederer = "private-value"\n', "renederer", "renderer"),
    ("texel.toml", 'schema_version=1\n[project]\ntitle="书"\nlangauge="private-value"\n', "langauge", "language"),
    ("book.toml", V1.replace("source =", "sorce ="), "sorce", "source"),
    ("draft/blog.toml", BLOG + '[articles.math]\nstrct = true\n', "strct", "strict"),
])
def test_unknown_field(tmp_path, path, content, key, candidate):
    config = SITE
    if path == "book.toml":
        config = 'schema_version=1\n[project]\ntitle="书"\n'
    elif path == "draft/blog.toml":
        config = SITE.split("[[books]]")[0] + '[blog]\npath="draft/blog.toml"\n'
    write(tmp_path, "texel.toml", config)
    write(tmp_path, "draft/book.toml", BOOK)
    write(tmp_path, "book.toml", "schema_version=1\n")
    write(tmp_path, "draft/one.md", "# 极限\n")
    file = write(tmp_path, path, "# " + key + "\n" + content)
    raw = file.read_bytes()
    d, plain = diagnostic(tmp_path, 2)
    assert (d["code"], d["reason"]) == ("E0002", "unknown_field")
    start = raw.rindex(key.encode())
    assert d["primary"] == dict(source=path, cell=None, start=start, end=start + len(key.encode()))
    before = raw[:start].decode()
    line, col = before.count("\n") + 1, len(before.split("\n")[-1]) + 1
    assert d["position"] == {"line": line, "column": col}
    assert f"{path}:{line}:{col}" in plain
    assert candidate in d["hint"] and key.strip('"') in d["message"]
    assert file.read_bytes() == raw and not (tmp_path / "dist").exists()


def test_inline_table_unicode_column_and_no_duplicate_suggestion(tmp_path):
    text = SITE
    text += '[profile]\nname="站长"\nlinks=[{label="中文", labl="private-value", url="https://example.org"}]\n'
    write(tmp_path, "texel.toml", text)
    d, _ = diagnostic(tmp_path, 2)
    assert d["position"]["column"] == text.splitlines()[-1].index("labl") + 1
    assert "labl" in d["message"] and "label" not in d["hint"]


def test_use_source_order_and_skip_unrelated_candidates(tmp_path):
    write(tmp_path, "texel.toml", SITE + '[math]\nzzz="private-value"\nabc="private-value"\n')
    d, _ = diagnostic(tmp_path, 2)
    assert "zzz" in d["message"] and "删除" in d["hint"]
    write(tmp_path, "texel.toml", SITE + '[math]\nstrict="private-value"\n')
    d, = json.loads(run(tmp_path, "check", "--json", code=2).stdout)["diagnostics"]
    assert "reason" not in d and "related_positions" not in d


def test_ambiguous_suggestion_is_omitted(tmp_path):
    # "mond" is two edits away from both "mode" and "font".
    write(tmp_path, "texel.toml", SITE + '[math]\nmond="private-value"\n')
    d, _ = diagnostic(tmp_path, 2)
    assert "[math]" in d["message"] and "mond" in d["message"]
    assert "mode" not in d["hint"] and "font" not in d["hint"]


@pytest.mark.parametrize("kind,manifest,level", [
    ("v1", V1, 1),
    ("blog", BLOG, 1),
    ("book", BOOK.replace('source = "one.md"', '[[chapters.sections]]\nid="sec-one"\ntitle = "极限"\nsource="one.md"'), 2),
])
def test_other_title_declarations(tmp_path, kind, manifest, level):
    config = 'schema_version=1\n[project]\ntitle="书"\n' if kind == "v1" else f'schema_version=2\n[project]\ntitle="书"\nkind="{kind}"\n'
    write(tmp_path, "texel.toml", config)
    path = "blog.toml" if kind == "blog" else "book.toml"
    write(tmp_path, path, manifest)
    write(tmp_path, "one.md", "#" * level + " 导数\n")
    d, plain = diagnostic(tmp_path, 1)
    line = manifest[:manifest.rindex('"极限"')].count("\n") + 1
    assert f"{path}:{line}:9" in plain and f"H{level}" in d["hint"]
    assert d["related_positions"] == [{"line": line, "column": 9}]
    if kind == "blog":
        assert "book.toml" not in plain


def test_conflict_shows_both_locations_and_preserves_output(tmp_path):
    write(tmp_path, "texel.toml", SITE)
    manifest = write(tmp_path, "draft/book.toml", BOOK)
    write(tmp_path, "draft/one.md", "# 极限\n")
    run(tmp_path, "build")
    output = tmp_path / "dist/html/manifest.json"
    old = output.read_bytes()
    source = write(tmp_path, "draft/one.md", "\n# 导数 {#ch-one}\n")
    d, plain = diagnostic(tmp_path, 1)
    assert (d["code"], d["reason"]) == ("E0105", "title_mismatch")
    assert "draft/one.md:2:1" in plain and "draft/book.toml:7:9" in plain
    assert d["related_positions"] == [{"line": 7, "column": 9}]
    assert d["related"][0]["start"] == manifest.read_bytes().rindex('"极限"'.encode())
    assert all(token in d["hint"] for token in ("导数", "极限", "title", "H1"))
    assert output.read_bytes() == old and source.read_bytes() == "\r\n# 导数 {#ch-one}\r\n".encode()
    write(tmp_path, "draft/book.toml", BOOK.replace('title = "极限"\nsource', 'title = "导数"\nsource'))
    run(tmp_path, "build")
