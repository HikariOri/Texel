"""M5 acceptance tests: Knowledge graph (T18), declarative environments (T21), backlinks, search, and examples/ E2E."""
from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(
    os.environ.get(
        "TEXEL_BIN",
        ROOT / "target" / "debug" / ("texel.exe" if os.name == "nt" else "texel"),
    )
)


def run(*args: str | Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [str(BIN), *[str(a) for a in args]],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=False,
    )


def write_project(root: Path, texel_toml: str, book_toml: str, files: dict[str, str]) -> None:
    root.mkdir(parents=True, exist_ok=True)
    (root / "texel.toml").write_text(texel_toml, encoding="utf-8")
    (root / "book.toml").write_text(book_toml, encoding="utf-8")
    for rel, content in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")


def test_t18_graph_cycles_relations_dedup_and_unknown_target(tmp_path: Path) -> None:
    proj = tmp_path / "t18"
    book_toml = """schema_version = 1
[[parts]]
id = "part-main"
title = "主部"
[[parts.chapters]]
id = "ch-one"
title = "第一章"
[[parts.chapters.sections]]
id = "sec-a"
title = "甲节"
source = "notes/a.md"
[[parts.chapters.sections]]
id = "sec-b"
title = "乙节"
source = "notes/b.md"
"""
    cfg = """schema_version = 1
[project]
title = "T18 图谱测试"
language = "zh-CN"
[graph]
max_local_nodes = 300
"""
    # 1) Reference cycle ONLY -> valid, no W0601.
    write_project(
        proj,
        cfg,
        book_toml,
        {
            "notes/a.md": "# 甲节\n\n::: theorem {#thm-a title=\"定理甲\" related-to=\"thm-b\"}\n参见 @thm-b 与 @thm-b。\n:::\n",
            "notes/b.md": "# 乙节\n\n::: theorem {#thm-b title=\"定理乙\"}\n参见 @thm-a。\n:::\n",
        },
    )
    res = run("build", "--project", proj, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    payload = json.loads(res.stdout)
    assert payload["status"] == "ok"
    assert not any(d["code"] == "W0601" for d in payload["diagnostics"])

    graph_path = proj / "dist" / "html" / "graph.json"
    assert graph_path.exists()
    graph = json.loads(graph_path.read_text(encoding="utf-8"))
    assert graph["schema_version"] == 1
    assert graph["max_local_nodes"] == 300

    # Nodes sorted stably by id.
    node_ids = [n["id"] for n in graph["nodes"]]
    assert node_ids == sorted(node_ids)
    assert {"part-main", "ch-one", "sec-a", "sec-b", "thm-a", "thm-b"}.issubset(node_ids)

    # Edges sorted stably by (from, to, kind), deduplicated with count.
    edge_keys = [(e["from"], e["to"], e["kind"]) for e in graph["edges"]]
    assert edge_keys == sorted(edge_keys)
    ref_ab = [e for e in graph["edges"] if (e["from"], e["to"], e["kind"]) == ("thm-a", "thm-b", "references")]
    assert len(ref_ab) == 1 and ref_ab[0]["count"] == 2
    assert len(ref_ab[0]["occurrences"]) == 2
    ref_ba = [e for e in graph["edges"] if (e["from"], e["to"], e["kind"]) == ("thm-b", "thm-a", "references")]
    assert len(ref_ba) == 1 and ref_ba[0]["count"] == 1
    # Canonical undirected related_to pair: thm-a -> thm-b.
    rel_ab = [e for e in graph["edges"] if e["kind"] == "related_to"]
    assert [(e["from"], e["to"]) for e in rel_ab] == [("thm-a", "thm-b")]

    # 2) Explicit depends_on cycle + self-loop -> W0601 warning, does not block publish!
    (proj / "notes" / "a.md").write_text(
        "# 甲节\n\n::: theorem {#thm-a title=\"定理甲\" depends-on=\"thm-b\"}\n正文。\n:::\n\n"
        "::: lemma {#lem-self title=\"自依赖引理\" depends-on=\"lem-self\"}\n自环。\n:::\n",
        encoding="utf-8",
    )
    (proj / "notes" / "b.md").write_text(
        "# 乙节\n\n::: theorem {#thm-b title=\"定理乙\" depends-on=\"thm-a\"}\n正文。\n:::\n",
        encoding="utf-8",
    )
    res_cyc = run("build", "--project", proj, "--json")
    assert res_cyc.returncode == 0, res_cyc.stdout + res_cyc.stderr
    cyc_payload = json.loads(res_cyc.stdout)
    w0601 = [d for d in cyc_payload["diagnostics"] if d["code"] == "W0601"]
    assert len(w0601) == 2, cyc_payload["diagnostics"]
    assert all(d["severity"] == "warning" for d in w0601)

    # 3) Unknown relation target -> E0201 error, blocks publish.
    (proj / "notes" / "b.md").write_text(
        "# 乙节\n\n::: theorem {#thm-b depends-on=\"missing-id\"}\n正文。\n:::\n",
        encoding="utf-8",
    )
    res_bad = run("check", "--project", proj, "--json")
    assert res_bad.returncode == 1
    assert any(d["code"] == "E0201" for d in json.loads(res_bad.stdout)["diagnostics"])


def test_t21_custom_declarative_environment_and_validation(tmp_path: Path) -> None:
    proj = tmp_path / "t21"
    book_toml = """schema_version = 1
[[parts]]
id = "part-main"
title = "代数"
[[parts.chapters]]
id = "ch-one"
title = "基础"
[[parts.chapters.sections]]
id = "sec-one"
title = "断言与性质"
source = "notes/one.md"
[[parts.chapters.sections]]
id = "sec-two"
title = "应用"
source = "notes/two.md"
"""
    cfg = """schema_version = 1
[project]
title = "T21 自定义环境"
language = "zh-CN"

[environments.claim]
title = "断言"
numbered = true
counter = "theorem"
style = "claim-box"

[environments.claim.attributes.difficulty]
type = "int"
required = true

[environments.claim.attributes.verified]
type = "bool"

[environments.claim.attributes.author]
type = "string"
"""
    write_project(
        proj,
        cfg,
        book_toml,
        {
            "notes/one.md": (
                "# 断言与性质\n\n"
                "::: definition {#def-base title=\"基底\"}\n基定义。\n:::\n\n"
                ":::: claim {#claim-key title=\"核心断言\" depends-on=\"def-base\" difficulty=3 verified=true author=\"Euler\"}\n"
                "若条件满足，则结论成立。\n\n"
                "::: proof {#prf-key of=\"claim-key\"}\n"
                "由 @def-base 推得。\n"
                ":::\n"
                "::::\n"
            ),
            "notes/two.md": "# 应用\n\n由 @claim-key 与 @ref(claim-key, format=\"number\") 可知结论成立。\n",
        },
    )
    res = run("build", "--project", proj, "--json")
    assert res.returncode == 0, res.stdout + res.stderr

    symbols = json.loads((proj / "dist" / "html" / "symbols.json").read_text(encoding="utf-8"))
    assert symbols["def-base"]["number"] == "1.1.1"
    assert symbols["claim-key"]["number"] == "1.1.2"
    assert symbols["claim-key"]["kind"] == "claim"

    page1 = (proj / "dist" / "html" / "pages" / "sec-one.html").read_text(encoding="utf-8")
    page2 = (proj / "dist" / "html" / "pages" / "sec-two.html").read_text(encoding="utf-8")
    assert "tx-env-claim-box" in page1
    assert "断言" in page1
    assert "断言 1.1.2" in page2
    assert ">1.1.2<" in page2

    graph = json.loads((proj / "dist" / "html" / "graph.json").read_text(encoding="utf-8"))
    edge_triples = {(e["from"], e["to"], e["kind"]) for e in graph["edges"]}
    assert ("claim-key", "def-base", "depends_on") in edge_triples
    assert ("prf-key", "claim-key", "proves") in edge_triples
    assert ("sec-two", "claim-key", "references") in edge_triples

    # Missing required attribute -> E0103.
    (proj / "notes" / "one.md").write_text(
        "# 断言与性质\n\n::: claim {#claim-missing}\n缺少必填属性。\n:::\n",
        encoding="utf-8",
    )
    res_req = run("check", "--project", proj, "--json")
    assert res_req.returncode == 1
    assert any(d["code"] == "E0103" for d in json.loads(res_req.stdout)["diagnostics"])

    # Unknown attribute -> E0103.
    (proj / "notes" / "one.md").write_text(
        "# 断言与性质\n\n::: claim {#claim-unk difficulty=1 bogus=\"x\"}\n未知属性。\n:::\n",
        encoding="utf-8",
    )
    res_unk = run("check", "--project", proj, "--json")
    assert res_unk.returncode == 1
    assert any(d["code"] == "E0103" for d in json.loads(res_unk.stdout)["diagnostics"])

    # Wrong attribute type -> E0103.
    (proj / "notes" / "one.md").write_text(
        "# 断言与性质\n\n::: claim {#claim-type difficulty=\"not-int\"}\n类型错。\n:::\n",
        encoding="utf-8",
    )
    res_type = run("check", "--project", proj, "--json")
    assert res_type.returncode == 1
    assert any(d["code"] == "E0103" for d in json.loads(res_type.stdout)["diagnostics"])

    # Duplicate registration of built-in environment -> E0002.
    (proj / "texel.toml").write_text(
        "schema_version = 1\n[project]\ntitle = \"Bad\"\n[environments.theorem]\ntitle = \"重定义\"\n",
        encoding="utf-8",
    )
    res_dup = run("check", "--project", proj, "--json")
    assert res_dup.returncode == 2
    assert any(d["code"] == "E0002" for d in json.loads(res_dup.stdout)["diagnostics"])

    # Invalid/non-existent counter -> E0301.
    (proj / "texel.toml").write_text(
        "schema_version = 1\n[project]\ntitle = \"Bad\"\n[environments.claim]\ntitle = \"断言\"\nnumbered = true\ncounter = \"nonexistent\"\n",
        encoding="utf-8",
    )
    res_cnt = run("check", "--project", proj, "--json")
    assert res_cnt.returncode == 2
    assert any(d["code"] == "E0301" for d in json.loads(res_cnt.stdout)["diagnostics"])

    # Unsafe CSS style token -> E0002.
    (proj / "texel.toml").write_text(
        "schema_version = 1\n[project]\ntitle = \"Bad\"\n[environments.claim]\ntitle = \"断言\"\nnumbered = false\nstyle = \"x\"><script>\"\n",
        encoding="utf-8",
    )
    res_css = run("check", "--project", proj, "--json")
    assert res_css.returncode == 2
    assert any(d["code"] == "E0002" for d in json.loads(res_css.stdout)["diagnostics"])


def test_graph_cli_local_bfs_truncation_and_backlinks(tmp_path: Path) -> None:
    proj = tmp_path / "local-graph"
    book_toml = """schema_version = 1
[[parts]]
id = "part-main"
title = "图"
[[parts.chapters]]
id = "ch-main"
title = "链"
[[parts.chapters.sections]]
id = "sec-chain"
title = "链条"
source = "notes/chain.md"
"""
    cfg = """schema_version = 1
[project]
title = "局部图测试"
[graph]
max_local_nodes = 3
"""
    md = (
        "# 链条\n\n"
        "::: definition {#def-n0 title=\"节点0\"}\n起点。\n:::\n\n"
        "::: theorem {#thm-n1 title=\"节点1\" depends-on=\"def-n0\"}\n由 @def-n0。\n:::\n\n"
        "::: theorem {#thm-n2 title=\"节点2\" depends-on=\"thm-n1\"}\n由 @thm-n1。\n:::\n\n"
        "::: theorem {#thm-n3 title=\"节点3\" depends-on=\"thm-n2\"}\n由 @thm-n2。\n:::\n\n"
        "::: theorem {#thm-n4 title=\"节点4\" depends-on=\"thm-n3\"}\n由 @thm-n3。\n:::\n"
    )
    write_project(proj, cfg, book_toml, {"notes/chain.md": md})

    # Full graph export via `texel graph` (plain JSON output).
    full = run("graph", "--project", proj)
    assert full.returncode == 0, full.stdout + full.stderr
    full_graph = json.loads(full.stdout)
    assert full_graph["schema_version"] == 1
    assert full_graph["max_local_nodes"] == 3
    assert full_graph["truncated"] is False

    # Depth 1 local graph centered at thm-n2 -> thm-n1, thm-n2, thm-n3 (not truncated at max_local_nodes=3).
    d1 = run("graph", "--project", proj, "--focus", "thm-n2", "--depth", "1", "--json")
    assert d1.returncode == 0, d1.stdout + d1.stderr
    d1_graph = json.loads(d1.stdout)["graph"]
    assert sorted(n["id"] for n in d1_graph["nodes"]) == ["thm-n1", "thm-n2", "thm-n3"]
    assert d1_graph["truncated"] is False

    # Depth 3 local graph centered at thm-n2 with max_local_nodes=3 -> truncated!
    d3 = run("graph", "--project", proj, "--focus", "thm-n2", "--depth", "3", "--json")
    assert d3.returncode == 0, d3.stdout + d3.stderr
    d3_graph = json.loads(d3.stdout)["graph"]
    assert len(d3_graph["nodes"]) == 3
    assert d3_graph["truncated"] is True

    # Backlinks for def-n0 (excludes contains by default).
    bl = run("graph", "--project", proj, "--backlinks", "def-n0", "--json")
    assert bl.returncode == 0, bl.stdout + bl.stderr
    bl_payload = json.loads(bl.stdout)
    backlinks = bl_payload["backlinks"]
    assert all(b["kind"] != "contains" for b in backlinks)
    assert {(b["from"], b["kind"]) for b in backlinks} == {
        ("thm-n1", "depends_on"),
        ("thm-n1", "references"),
    }


def test_examples_graph_backlinks_search_and_determinism(tmp_path: Path) -> None:
    proj_a = tmp_path / "examples-a"
    proj_b = tmp_path / "examples-b"
    shutil.copytree(ROOT / "tests/fixtures/basic", proj_a)
    shutil.copytree(ROOT / "tests/fixtures/basic", proj_b)

    res_a = run("build", "--project", proj_a, "--json")
    assert res_a.returncode == 0, res_a.stdout + res_a.stderr
    res_b = run("build", "--project", proj_b, "--json")
    assert res_b.returncode == 0, res_b.stdout + res_b.stderr

    dist_a = proj_a / "dist" / "html"
    dist_b = proj_b / "dist" / "html"
    assert (dist_a / "manifest.json").read_bytes() == (dist_b / "manifest.json").read_bytes()

    graph = json.loads((dist_a / "graph.json").read_text(encoding="utf-8"))
    nodes_by_id = {n["id"]: n for n in graph["nodes"]}
    assert {"def-continuity", "thm-ftc", "eq-ftc", "sec-limit", "sec-integral", "bib:rudin1976"}.issubset(
        nodes_by_id
    )
    assert nodes_by_id["bib:rudin1976"]["kind"] == "bibliography"

    edges = {(e["from"], e["to"], e["kind"]) for e in graph["edges"]}
    assert ("sec-limit", "thm-ftc", "references") in edges
    assert ("thm-ftc", "def-continuity", "depends_on") in edges
    assert ("sec-integral", "def-continuity", "references") in edges
    assert ("sec-integral", "bib:rudin1976", "cites") in edges
    # Nearest parent-child contains only (sec-integral -> thm-ftc -> eq-ftc).
    assert ("sec-integral", "thm-ftc", "contains") in edges
    assert ("thm-ftc", "eq-ftc", "contains") in edges
    assert ("sec-integral", "eq-ftc", "contains") not in edges

    # Offline search index exists and contains Chinese/English searchable entries.
    search = json.loads((dist_a / "search.json").read_text(encoding="utf-8"))
    assert search["schema_version"] == 1
    search_ids = {item["id"]: item for item in search["items"]}
    assert "thm-ftc" in search_ids
    assert "牛顿—莱布尼茨公式" in (search_ids["thm-ftc"]["title"] or "")
    assert "def-continuity" in search_ids
    assert "bib:rudin1976" in search_ids

    # Static HTML includes graph page, cytoscape offline bundle, and backlinks on pages.
    assert (dist_a / "graph.html").exists()
    assert (dist_a / "assets" / "cytoscape" / "cytoscape.min.js").exists()
    assert (dist_a / "assets" / "cytoscape" / "LICENSE").exists()
    limit_html = (dist_a / "pages" / "sec-limit.html").read_text(encoding="utf-8")
    integral_html = (dist_a / "pages" / "sec-integral.html").read_text(encoding="utf-8")
    assert "tx-backlinks" in limit_html and "sec-integral.html" in limit_html
    assert "tx-backlinks" in integral_html and "sec-limit.html" in integral_html
