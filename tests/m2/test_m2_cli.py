"""M2 real-binary acceptance tests: T04-T07, T22, T23, and [numbering] config."""
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel")))


def run(*args):
    return subprocess.run([str(BIN), *map(str, args)], capture_output=True, text=True, encoding="utf-8")


def write_files(base: Path, files: dict[str, str]):
    for rel, content in files.items():
        path = base / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")


BASE_CONFIG = """schema_version = 1

[project]
title = "数学分析"
language = "zh-CN"
output = "dist/html"

[math]
renderer = "katex"
strict = true

[theme]
name = "default"
"""

TWO_SECTION_BOOK = """schema_version = 1

[[parts]]
id = "part-calculus"
title = "微积分"

[[parts.chapters]]
id = "ch-analysis"
title = "分析基础"

[[parts.chapters.sections]]
id = "sec-limit"
title = "连续"
source = "notes/limit.md"

[[parts.chapters.sections]]
id = "sec-integral"
title = "积分基本定理"
source = "notes/integral.md"
"""


def test_t04_two_files_forward_and_backward_refs(tmp_path):
    write_files(tmp_path, {
        "texel.toml": BASE_CONFIG,
        "book.toml": TWO_SECTION_BOOK,
        "notes/limit.md": (
            "# 连续\n\n"
            "::: definition {#def-continuity title=\"连续\"}\n"
            "若 $\\lim_{x\\to a} f(x)=f(a)$，则 $f$ 连续。\n"
            ":::\n\n"
            "前向参见 @thm-ftc、@ref(eq-ftc, format=\"number\")、"
            "@ref(thm-ftc, text=\"微积分基本定理\") 与 @refs(thm-ftc, def-continuity)。\n"
        ),
        "notes/integral.md": (
            "# 积分基本定理\n\n"
            ":::: theorem {#thm-ftc title=\"牛顿—莱布尼茨公式\" depends-on=\"def-continuity\"}\n"
            "设 $f$ 连续，$F'=f$，则\n\n"
            "$$\n\\int_a^b f(x)\\,dx = F(b) - F(a)\n$$ {#eq-ftc}\n\n"
            "::: proof {of=\"thm-ftc\"}\n"
            "依据 @def-continuity。\n"
            ":::\n"
            "::::\n"
        ),
    })

    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    out = tmp_path / "dist/html"
    symbols = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    assert symbols["part-calculus"]["number"] == "I"
    assert symbols["ch-analysis"]["number"] == "1"
    assert symbols["sec-limit"]["number"] == "1.1"
    assert symbols["sec-integral"]["number"] == "1.2"
    assert symbols["def-continuity"]["number"] == "1.1.1"
    assert symbols["thm-ftc"]["number"] == "1.2.1"
    assert symbols["eq-ftc"]["number"] == "1.1"
    assert symbols["thm-ftc"]["href"] == "pages/sec-integral.html#thm-ftc"

    resolved = json.loads((out / "resolved.json").read_text(encoding="utf-8"))
    ref_labels = [[item["label"] for item in r["items"]] for r in resolved["refs"]]
    assert ["定理 1.2.1"] in ref_labels
    assert ["1.1"] in ref_labels
    assert ["微积分基本定理"] in ref_labels
    assert ["定理 1.2.1", "定义 1.1.1"] in ref_labels
    assert ["定义 1.1.1"] in ref_labels

    limit_html = (out / "pages/sec-limit.html").read_text(encoding="utf-8")
    assert 'href="sec-integral.html#thm-ftc"' in limit_html
    assert 'href="sec-integral.html#eq-ftc"' in limit_html
    assert 'href="#def-continuity"' in limit_html
    assert "定理 1.2.1" in limit_html
    assert "定义 1.1.1" in limit_html
    assert "微积分基本定理" in limit_html


def test_t05_duplicate_id_missing_ref_and_invalid_proof_of(tmp_path):
    write_files(tmp_path, {
        "texel.toml": BASE_CONFIG,
        "book.toml": TWO_SECTION_BOOK,
        "notes/limit.md": (
            "# 连续\n\n"
            "::: definition {#def-dup}\n定义一。\n:::\n\n"
            "缺少 @thm-ftcc。\n"
        ),
        "notes/integral.md": (
            "# 积分基本定理\n\n"
            "::: theorem {#def-dup}\n重复 ID。\n:::\n\n"
            "::: theorem {#thm-ftc}\n定理。\n:::\n\n"
            "::: proof {of=\"def-dup\"}\n指向非定理类。\n:::\n"
        ),
    })

    res = run("check", "--project", tmp_path, "--json")
    assert res.returncode == 1
    diags = json.loads(res.stdout)["diagnostics"]
    e0202 = [d for d in diags if d["code"] == "E0202"]
    assert len(e0202) == 1
    assert e0202[0]["primary"]["source"] == "notes/integral.md"
    assert len(e0202[0]["related"]) == 1
    assert e0202[0]["related"][0]["source"] == "notes/limit.md"

    e0201 = [d for d in diags if d["code"] == "E0201"]
    assert len(e0201) == 1
    assert "thm-ftc" in (e0201[0].get("hint") or "")

    e0204 = [d for d in diags if d["code"] == "E0204"]
    assert len(e0204) == 1
    assert not (tmp_path / "dist").exists()


def test_t06_anonymous_theorem_and_reordered_sections(tmp_path):
    write_files(tmp_path, {
        "texel.toml": BASE_CONFIG,
        "book.toml": TWO_SECTION_BOOK,
        "notes/limit.md": (
            "# 连续\n\n"
            "::: theorem\n匿名定理。\n:::\n\n"
            "::: definition {#def-continuity}\n连续定义。\n:::\n"
        ),
        "notes/integral.md": (
            "# 积分基本定理\n\n"
            "::: theorem {#thm-ftc}\n参见 @def-continuity。\n:::\n"
        ),
    })

    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    out = tmp_path / "dist/html"
    symbols = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    # Anonymous theorem takes 1.1.1, so def-continuity becomes 1.1.2.
    assert symbols["def-continuity"]["number"] == "1.1.2"
    assert symbols["thm-ftc"]["number"] == "1.2.1"
    assert symbols["thm-ftc"]["href"] == "pages/sec-integral.html#thm-ftc"
    limit_html = (out / "pages/sec-limit.html").read_text(encoding="utf-8")
    assert 'id="auto-sec-limit-' in limit_html

    # Reorder sections: integral first, limit second -> numbers update, IDs/hrefs stay stable.
    reordered = TWO_SECTION_BOOK.replace(
        'id = "sec-limit"\ntitle = "连续"\nsource = "notes/limit.md"\n\n[[parts.chapters.sections]]\nid = "sec-integral"\ntitle = "积分基本定理"\nsource = "notes/integral.md"',
        'id = "sec-integral"\ntitle = "积分基本定理"\nsource = "notes/integral.md"\n\n[[parts.chapters.sections]]\nid = "sec-limit"\ntitle = "连续"\nsource = "notes/limit.md"',
    )
    (tmp_path / "book.toml").write_text(reordered, encoding="utf-8")
    res2 = run("build", "--project", tmp_path, "--json")
    assert res2.returncode == 0, res2.stdout + res2.stderr
    symbols2 = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    assert symbols2["thm-ftc"]["number"] == "1.1.1"
    assert symbols2["def-continuity"]["number"] == "1.2.2"
    assert symbols2["thm-ftc"]["href"] == "pages/sec-integral.html#thm-ftc"


def test_t07_unnumbered_does_not_consume_counter_and_format_number_is_e0205(tmp_path):
    write_files(tmp_path, {
        "texel.toml": BASE_CONFIG,
        "book.toml": TWO_SECTION_BOOK,
        "notes/limit.md": (
            "# 连续\n\n"
            "::: theorem {#thm-skip title=\"补充定理\" numbered=false}\n不编号。\n:::\n\n"
            "::: theorem {#thm-first}\n首个编号定理。\n:::\n\n"
            "默认引用 @thm-skip。\n"
        ),
        "notes/integral.md": "# 积分基本定理\n\n正文。\n",
    })

    ok = run("build", "--project", tmp_path, "--json")
    assert ok.returncode == 0, ok.stdout + ok.stderr
    symbols = json.loads((tmp_path / "dist/html/symbols.json").read_text(encoding="utf-8"))
    assert symbols["thm-skip"]["number"] is None
    assert symbols["thm-first"]["number"] == "1.1.1"
    limit_html = (tmp_path / "dist/html/pages/sec-limit.html").read_text(encoding="utf-8")
    assert "定理 补充定理" in limit_html

    # Now request format="number" on unnumbered object -> E0205.
    (tmp_path / "notes/integral.md").write_text(
        "# 积分基本定理\n\n非法数字引用 @ref(thm-skip, format=\"number\")。\n",
        encoding="utf-8",
    )
    bad = run("check", "--project", tmp_path, "--json")
    assert bad.returncode == 1
    codes = [d["code"] for d in json.loads(bad.stdout)["diagnostics"]]
    assert "E0205" in codes


def test_t22_cross_part_toc_and_global_chapter_numbering(tmp_path):
    book = """schema_version = 1

[[parts]]
id = "part-one"
title = "第一部分"

[[parts.chapters]]
id = "ch-one"
title = "第一章"

[[parts.chapters.sections]]
id = "sec-a"
title = "甲节"
source = "notes/a.md"

[[parts]]
id = "part-two"
title = "第二部分"

[[parts.chapters]]
id = "ch-two"
title = "第二章"

[[parts.chapters.sections]]
id = "sec-b"
title = "乙节"
source = "notes/b.md"
"""
    write_files(tmp_path, {
        "texel.toml": BASE_CONFIG,
        "book.toml": book,
        "notes/a.md": "# 甲节\n\n## 小标题 {#sub-a}\n\n跨部分引用 @thm-b 与 @ch-two。\n",
        "notes/b.md": "# 乙节\n\n::: theorem {#thm-b}\n第二部分定理。\n:::\n",
    })

    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    out = tmp_path / "dist/html"
    symbols = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    assert symbols["part-one"]["number"] == "I"
    assert symbols["part-two"]["number"] == "II"
    assert symbols["ch-one"]["number"] == "1"
    assert symbols["ch-two"]["number"] == "2"
    assert symbols["sec-b"]["number"] == "2.1"
    assert symbols["thm-b"]["number"] == "2.1.1"
    assert symbols["sub-a"]["number"] == "1.1.1"

    index_html = (out / "index.html").read_text(encoding="utf-8")
    assert "parts/part-one.html" in index_html
    assert "parts/part-two.html" in index_html
    assert "chapters/ch-two.html" in index_html
    assert "pages/sec-b.html" in index_html

    part_one_html = (out / "parts/part-one.html").read_text(encoding="utf-8")
    part_one_main = part_one_html[part_one_html.index("<main"):part_one_html.index("</main>")]
    assert "ch-one.html" in part_one_main
    assert "ch-two.html" not in part_one_main

    ch_two_html = (out / "chapters/ch-two.html").read_text(encoding="utf-8")
    ch_two_main = ch_two_html[ch_two_html.index("<main"):ch_two_html.index("</main>")]
    assert "sec-b.html" in ch_two_main
    assert "sec-a.html" not in ch_two_main


def test_t23_unicode_paths_succeed_and_case_collision_is_rejected(tmp_path):
    book_unicode = """schema_version = 1

[[parts]]
id = "part-u"
title = "微积分"

[[parts.chapters]]
id = "ch-u"
title = "分析"

[[parts.chapters.sections]]
id = "sec-u"
title = "连续性"
source = "notes/微积分/连续.md"
"""
    write_files(tmp_path, {
        "texel.toml": BASE_CONFIG,
        "book.toml": book_unicode,
        "notes/微积分/连续.md": "# 连续性\n\nUnicode 路径测试。\n",
    })
    ok = run("build", "--project", tmp_path, "--json")
    assert ok.returncode == 0, ok.stdout + ok.stderr

    book_collide = """schema_version = 1

[[parts]]
id = "part-u"
title = "微积分"

[[parts.chapters]]
id = "ch-u"
title = "分析"

[[parts.chapters.sections]]
id = "sec-u1"
title = "甲"
source = "notes/Limit.md"

[[parts.chapters.sections]]
id = "sec-u2"
title = "乙"
source = "notes/limit.md"
"""
    (tmp_path / "book.toml").write_text(book_collide, encoding="utf-8")
    bad = run("check", "--project", tmp_path, "--json")
    assert bad.returncode == 2
    assert "E0002" in [d["code"] for d in json.loads(bad.stdout)["diagnostics"]]
