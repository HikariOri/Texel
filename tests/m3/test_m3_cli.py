"""M3 real-binary acceptance tests: T08-T12 (figures, tables, BibTeX/CSL, dual math)."""
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel")))

SAFE_SVG = '<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#1d4ed8"/></svg>\n'
EVIL_SVG = '<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"><script>alert(2)</script><rect width="40" height="20"/></svg>\n'

BOOK_SINGLE = """schema_version = 1

[[parts]]
id = "part-main"
title = "正文"

[[parts.chapters]]
id = "ch-one"
title = "第一章"

[[parts.chapters.sections]]
id = "sec-main"
title = "主节"
source = "notes/main.md"
"""

BASE_CFG = """schema_version = 1

[project]
title = "数学出版"
language = "zh-CN"
output = "dist/html"

[math]
renderer = "katex"
strict = true

[theme]
name = "default"
"""


def run(*args):
    return subprocess.run([str(BIN), *map(str, args)], capture_output=True, text=True, encoding="utf-8")


def write_files(base: Path, files: dict[str, str]):
    for rel, content in files.items():
        path = base / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")


def test_t08_figure_group_non_rectangular_and_missing_asset(tmp_path):
    write_files(tmp_path, {
        "texel.toml": BASE_CFG,
        "book.toml": BOOK_SINGLE,
        "notes/a.svg": SAFE_SVG,
        "notes/b.svg": SAFE_SVG,
        "notes/main.md": (
            "# 主节\n\n"
            "::: figure-group {#fig-bad columns=\"1fr 1fr\" areas=\"a b; b a\" caption=\"非矩形\"}\n"
            "![甲](a.svg){#fig-a area=\"a\"}\n"
            "![乙](b.svg){#fig-b area=\"b\"}\n"
            ":::\n"
        ),
    })
    bad_layout = run("check", "--project", tmp_path, "--json")
    assert bad_layout.returncode == 1
    assert "E0701" in [d["code"] for d in json.loads(bad_layout.stdout)["diagnostics"]]

    (tmp_path / "notes/main.md").write_text("# 主节\n\n![缺失](missing.svg){#fig-miss}\n", encoding="utf-8")
    bad_asset = run("check", "--project", tmp_path, "--json")
    assert bad_asset.returncode == 1
    assert "E0702" in [d["code"] for d in json.loads(bad_asset.stdout)["diagnostics"]]


def test_t09_figure_group_subfigures_standalone_and_svg_sanitization(tmp_path):
    write_files(tmp_path, {
        "texel.toml": BASE_CFG,
        "book.toml": BOOK_SINGLE,
        "notes/a.svg": EVIL_SVG,
        "notes/b.svg": SAFE_SVG,
        "notes/c.svg": SAFE_SVG,
        "notes/d.svg": SAFE_SVG,
        "notes/main.md": (
            "# 主节\n\n"
            "::: figure-group {#fig-cmp columns=\"1fr 1fr 1fr\" areas=\"a a b; a a c\" gap=\"16px\" caption=\"对比\"}\n"
            "![主图](a.svg){#fig-a area=\"a\"}\n"
            "![局部](b.svg){#fig-b area=\"b\"}\n"
            "![结果](c.svg){#fig-c area=\"c\"}\n"
            ":::\n\n"
            "![独立图](d.svg){#fig-solo width=\"80%\" align=\"center\" caption=\"面积\"}\n\n"
            "参见 @fig-cmp、@fig-a、@ref(fig-a, format=\"number\") 与 @fig-solo。\n"
        ),
    })
    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    out = tmp_path / "dist/html"
    symbols = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    assert symbols["fig-cmp"]["number"] == "1.1"
    assert symbols["fig-a"]["number"] == "1.1(a)"
    assert symbols["fig-b"]["number"] == "1.1(b)"
    assert symbols["fig-c"]["number"] == "1.1(c)"
    assert symbols["fig-solo"]["number"] == "1.2"

    html = (out / "pages/sec-main.html").read_text(encoding="utf-8")
    assert "图 1.1(a)" in html
    assert "图 1.2" in html
    # Sanitized SVG asset must contain zero script/onload.
    svgs = list((out / "assets").glob("*.svg"))
    assert len(svgs) >= 2
    for svg_file in svgs:
        text = svg_file.read_text(encoding="utf-8")
        assert "<script" not in text.lower()
        assert "onload" not in text.lower()


def test_t10_three_line_table_with_math_and_caption_above(tmp_path):
    write_files(tmp_path, {
        "texel.toml": BASE_CFG,
        "book.toml": BOOK_SINGLE,
        "notes/main.md": (
            "# 主节\n\n"
            "::: table {#tbl-deriv caption=\"导数公式 $f'(x)$\"}\n"
            "| 函数 | 范数与导数 |\n"
            "|---|---:|\n"
            "| $x^2$ | $\\|x\\|$ 与 $2x$ |\n"
            ":::\n\n"
            "参见 @tbl-deriv。\n"
        ),
    })
    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    out = tmp_path / "dist/html"
    symbols = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    assert symbols["tbl-deriv"]["number"] == "1.1"
    html = (out / "pages/sec-main.html").read_text(encoding="utf-8")
    assert "<caption" in html
    assert html.index("<caption") < html.index("<thead>")
    assert r'data-tex="\|x\|"' in html
    assert "表 1.1" in html


def test_t11_bibtex_duplicate_missing_locator_and_csl_styles(tmp_path):
    bib = (ROOT / "tests/fixtures/csl/references.bib").read_text(encoding="utf-8")
    cfg_zh = BASE_CFG + '\n[bibliography]\nsources = ["references.bib"]\nscope = "book"\n'
    write_files(tmp_path, {
        "texel.toml": cfg_zh,
        "book.toml": BOOK_SINGLE,
        "references.bib": bib,
        "notes/main.md": "# 主节\n\n参见 [@zh, pp. 8-10; @rudin] 以及再次引用 [@zh]。\n",
    })
    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    out = tmp_path / "dist/html"
    assert (out / "references.html").exists()
    assert (out / "assets/HAYAGRIVA-NOTICE").exists()
    refs_html = (out / "references.html").read_text(encoding="utf-8")
    assert "张三" in refs_html
    assert "RUDIN" in refs_html or "Rudin" in refs_html

    # APA style shows locator pp. 8-10.
    cfg_apa = BASE_CFG.replace('language = "zh-CN"', 'language = "en-US"') + (
        '\n[bibliography]\nsources = ["references.bib"]\nstyle = "apa"\nscope = "book"\n'
    )
    (tmp_path / "texel.toml").write_text(cfg_apa, encoding="utf-8")
    res_apa = run("build", "--project", tmp_path, "--json")
    assert res_apa.returncode == 0, res_apa.stdout + res_apa.stderr
    page_apa = (out / "pages/sec-main.html").read_text(encoding="utf-8")
    assert "8–10" in page_apa or "8-10" in page_apa

    # Missing bib key -> E0401.
    (tmp_path / "notes/main.md").write_text("# 主节\n\n参见 [@nonexistent]。\n", encoding="utf-8")
    miss = run("check", "--project", tmp_path, "--json")
    assert miss.returncode == 1
    assert "E0401" in [d["code"] for d in json.loads(miss.stdout)["diagnostics"]]

    # Duplicate bib key -> E0402.
    (tmp_path / "references.bib").write_text(bib + "\n" + bib, encoding="utf-8")
    (tmp_path / "notes/main.md").write_text("# 主节\n\n参见 [@zh]。\n", encoding="utf-8")
    dup = run("check", "--project", tmp_path, "--json")
    assert dup.returncode == 1
    assert "E0402" in [d["code"] for d in json.loads(dup.stdout)["diagnostics"]]


def test_t12_katex_and_mathjax_share_identical_anchors_and_numbers(tmp_path):
    write_files(tmp_path, {
        "texel.toml": BASE_CFG,
        "book.toml": BOOK_SINGLE,
        "notes/main.md": (
            "# 主节\n\n"
            "::: theorem {#thm-ftc title=\"基本定理\"}\n"
            "$$\n\\int_a^b f(x)\\,dx = F(b) - F(a)\n$$ {#eq-ftc}\n"
            ":::\n"
        ),
    })
    assert run("build", "--project", tmp_path, "--renderer", "katex").returncode == 0
    out = tmp_path / "dist/html"
    sym_katex = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    html_katex = (out / "pages/sec-main.html").read_text(encoding="utf-8")
    assert not (out / "assets/katex").exists()
    assert "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.js" in html_katex
    assert "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/contrib/copy-tex.min.js" in html_katex

    assert run("build", "--project", tmp_path, "--renderer", "mathjax").returncode == 0
    sym_mj = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    html_mj = (out / "pages/sec-main.html").read_text(encoding="utf-8")
    assert not (out / "assets/mathjax").exists()
    assert "https://cdn.jsdelivr.net/npm/mathjax@4.1.3" in (out / "assets/texel.js").read_text(encoding="utf-8")
    assert sym_katex == sym_mj
    assert 'id="thm-ftc"' in html_katex and 'id="thm-ftc"' in html_mj
    assert 'id="eq-ftc"' in html_katex and 'id="eq-ftc"' in html_mj
    assert '<span class="tx-equation-number">(1.1)</span>' in html_katex
    assert '<span class="tx-equation-number">(1.1)</span>' in html_mj
