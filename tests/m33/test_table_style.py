"""M33 acceptance tests: configurable three-line vs normal table styles."""
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(
    os.environ.get(
        "TEXEL_BIN",
        ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"),
    )
)


def write_tree(root: Path, files: dict[str, str]) -> Path:
    for rel, content in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
    return root


def run_cli(*args, cwd=ROOT):
    return subprocess.run(
        [str(BIN), *[str(a) for a in args]],
        cwd=cwd,
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=60,
    )


def make_v1_book(root: Path, extra_cfg: str = "", body: str = "") -> Path:
    return write_tree(
        root,
        {
            "texel.toml": (
                "schema_version = 1\n"
                "[project]\n"
                'title = "表格测试"\n'
                'language = "zh-CN"\n'
                "[math]\n"
                'renderer = "katex"\n'
                + extra_cfg
            ),
            "book.toml": (
                "schema_version = 1\n"
                "[[parts]]\n"
                'id = "part-1"\n'
                'title = "一"\n'
                "[[parts.chapters]]\n"
                'id = "ch-1"\n'
                'title = "章"\n'
                "[[parts.chapters.sections]]\n"
                'id = "sec-1"\n'
                'title = "表格"\n'
                'source = "notes/main.md"\n'
            ),
            "notes/main.md": "# 表格\n\n" + body,
        },
    )


def test_default_three_line_and_per_table_normal_override(tmp_path):
    body = (
        "| A | B |\n"
        "|---|---:|\n"
        "| 1 | 2 |\n\n"
        '::: table {#tbl-normal caption="普通表" style="normal"}\n'
        "| 函数 | 导数 |\n"
        "|---|---|\n"
        "| $x^2$ | $2x$ |\n"
        ":::\n\n"
        "::: table {style=normal}\n"
        "| X | Y |\n"
        "|---|---|\n"
        "| 3 | 4 |\n"
        ":::\n\n"
        "见 @tbl-normal。\n"
    )
    proj = make_v1_book(tmp_path, body=body)
    res = run_cli("build", "--project", proj, "--json")
    assert res.returncode == 0, res.stdout + res.stderr

    html = (proj / "dist/html/pages/sec-1.html").read_text(encoding="utf-8")
    assert 'class="tx-table tx-table-three-line" data-table-style="three-line"' in html
    assert 'class="tx-table tx-table-normal" data-table-style="normal"' in html
    assert html.count('data-table-style="three-line"') == 1
    assert html.count('data-table-style="normal"') == 2

    # IR omits `style` when not explicitly overridden on a table, and records explicit overrides.
    ir = json.loads((proj / "dist/html/ir.json").read_text(encoding="utf-8"))
    blocks = ir["parts"][0]["chapters"][0]["sections"][0]["blocks"]
    tables = [b for b in blocks if b["kind"] == "table"]
    assert len(tables) == 3
    assert "style" not in tables[0]
    assert tables[1]["style"] == "normal"
    assert tables[2]["style"] == "normal"


def test_global_normal_and_per_table_three_line_override(tmp_path):
    body = (
        "| A | B |\n"
        "|---|---|\n"
        "| 1 | 2 |\n\n"
        '::: table {#tbl-three caption="特例三线表" style="three-line"}\n'
        "| 符号 | 含义 |\n"
        "|---|---|\n"
        "| $n$ | 维度 |\n"
        ":::\n"
    )
    proj = make_v1_book(tmp_path, extra_cfg='\n[table]\nstyle = "normal"\n', body=body)
    res = run_cli("build", "--project", proj, "--json")
    assert res.returncode == 0, res.stdout + res.stderr

    html = (proj / "dist/html/pages/sec-1.html").read_text(encoding="utf-8")
    assert html.count('class="tx-table tx-table-normal" data-table-style="normal"') == 1
    assert html.count('class="tx-table tx-table-three-line" data-table-style="three-line"') == 1


def test_v2_project_book_and_article_table_override_precedence(tmp_path):
    write_tree(
        tmp_path,
        {
            "texel.toml": (
                "schema_version = 2\n"
                "[project]\n"
                'kind = "project"\n'
                'title = "多作品表格"\n'
                "[table]\n"
                'style = "normal"\n'
                "[[books]]\n"
                'id = "book-a"\n'
                'path = "books/a/book.toml"\n'
                "[[books]]\n"
                'id = "book-b"\n'
                'path = "books/b/book.toml"\n'
                "[blog]\n"
                'path = "blog/blog.toml"\n'
            ),
            "books/a/book.toml": (
                "schema_version = 2\n"
                "[book]\n"
                'id = "book-a"\n'
                'title = "继承全局普通表"\n'
                "[[chapters]]\n"
                'id = "ch-a"\n'
                'title = "第一章"\n'
                'source = "ch.md"\n'
            ),
            "books/a/ch.md": "# 第一章\n\n| A | B |\n|---|---|\n| 1 | 2 |\n",
            "books/b/book.toml": (
                "schema_version = 2\n"
                "[book]\n"
                'id = "book-b"\n'
                'title = "书籍级三线表"\n'
                "[table]\n"
                'style = "three-line"\n'
                "[[chapters]]\n"
                'id = "ch-b"\n'
                'title = "第一章"\n'
                'source = "ch.md"\n'
            ),
            "books/b/ch.md": (
                "# 第一章\n\n"
                "| A | B |\n"
                "|---|---|\n"
                "| 1 | 2 |\n\n"
                '::: table {#tbl-b-norm style="normal" caption="书中单个普通表"}\n'
                "| C | D |\n"
                "|---|---|\n"
                "| 3 | 4 |\n"
                ":::\n"
            ),
            "blog/blog.toml": (
                "schema_version = 2\n"
                "[blog]\n"
                'title = "博客"\n'
                "[[articles]]\n"
                'id = "post-default"\n'
                'title = "继承文章"\n'
                'source = "p1.md"\n'
                "[[articles]]\n"
                'id = "post-three"\n'
                'title = "文章覆写三线表"\n'
                'source = "p2.md"\n'
                "[articles.table]\n"
                'style = "three-line"\n'
            ),
            "blog/p1.md": "# 继承文章\n\n| K | V |\n|---|---|\n| x | 1 |\n",
            "blog/p2.md": "# 文章覆写三线表\n\n| K | V |\n|---|---|\n| x | 1 |\n",
        },
    )
    res = run_cli("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr

    book_a = (tmp_path / "dist/html/books/book-a/chapters/ch-a.html").read_text(encoding="utf-8")
    book_b = (tmp_path / "dist/html/books/book-b/chapters/ch-b.html").read_text(encoding="utf-8")
    post_1 = (tmp_path / "dist/html/articles/post-default/index.html").read_text(encoding="utf-8")
    post_2 = (tmp_path / "dist/html/articles/post-three/index.html").read_text(encoding="utf-8")

    assert 'data-table-style="normal"' in book_a
    assert 'data-table-style="three-line"' not in book_a

    assert book_b.count('data-table-style="three-line"') == 1
    assert book_b.count('data-table-style="normal"') == 1

    assert 'data-table-style="normal"' in post_1
    assert 'data-table-style="three-line"' in post_2


def test_notebook_table_inherits_config_and_supports_cell_directive(tmp_path):
    nb = {
        "nbformat": 4,
        "nbformat_minor": 5,
        "metadata": {},
        "cells": [
            {
                "cell_type": "code",
                "id": "cell-1",
                "execution_count": 1,
                "metadata": {},
                "source": [
                    "#| label: tbl-nb-default\n",
                    "#| tbl-cap: 继承默认样式的表格\n",
                    "df\n",
                ],
                "outputs": [
                    {
                        "output_type": "display_data",
                        "data": {
                            "text/html": [
                                "<table><thead><tr><th>x</th><th>y</th></tr></thead>"
                                "<tbody><tr><td>1</td><td>2</td></tr></tbody></table>"
                            ]
                        },
                        "metadata": {},
                    }
                ],
            },
            {
                "cell_type": "code",
                "id": "cell-2",
                "execution_count": 2,
                "metadata": {},
                "source": [
                    "#| label: tbl-nb-override\n",
                    "#| tbl-cap: 覆写为三线表的表格\n",
                    "#| tbl-style: three-line\n",
                    "df2\n",
                ],
                "outputs": [
                    {
                        "output_type": "display_data",
                        "data": {
                            "text/html": [
                                "<table><thead><tr><th>a</th><th>b</th></tr></thead>"
                                "<tbody><tr><td>3</td><td>4</td></tr></tbody></table>"
                            ]
                        },
                        "metadata": {},
                    }
                ],
            },
        ],
    }
    write_tree(
        tmp_path,
        {
            "texel.toml": (
                "schema_version = 1\n"
                "[project]\n"
                'title = "NB 表格"\n'
                "[table]\n"
                'style = "normal"\n'
            ),
            "book.toml": (
                "schema_version = 1\n"
                "[[parts]]\n"
                'id = "part-1"\n'
                'title = "一"\n'
                "[[parts.chapters]]\n"
                'id = "ch-1"\n'
                'title = "章"\n'
                "[[parts.chapters.sections]]\n"
                'id = "sec-nb"\n'
                'title = "实验"\n'
                'source = "notes/exp.ipynb"\n'
            ),
            "notes/exp.ipynb": json.dumps(nb, ensure_ascii=False),
        },
    )
    res = run_cli("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    html = (tmp_path / "dist/html/pages/sec-nb.html").read_text(encoding="utf-8")
    assert 'class="tx-table tx-table-normal" data-table-style="normal" data-numbered="true" id="tbl-nb-default"' in html
    assert 'class="tx-table tx-table-three-line" data-table-style="three-line" data-numbered="true" id="tbl-nb-override"' in html


def test_invalid_table_style_diagnostics(tmp_path):
    # 1. Invalid config style -> E0002
    proj_cfg = make_v1_book(tmp_path / "bad_cfg", extra_cfg='\n[table]\nstyle = "fancy"\n', body="正文。\n")
    res_cfg = run_cli("check", "--project", proj_cfg, "--json")
    assert res_cfg.returncode != 0
    diag_cfg = json.loads(res_cfg.stdout)["diagnostics"]
    assert any(d["code"] == "E0002" for d in diag_cfg), diag_cfg

    # 2. Unknown key in [table] -> E0002 with suggestion `style`
    proj_typo = make_v1_book(tmp_path / "bad_key", extra_cfg='\n[table]\nstyl = "normal"\n', body="正文。\n")
    res_typo = run_cli("check", "--project", proj_typo, "--json")
    assert res_typo.returncode != 0
    diag_typo = json.loads(res_typo.stdout)["diagnostics"]
    assert diag_typo[0]["code"] == "E0002"
    assert "style" in (diag_typo[0].get("hint") or ""), diag_typo

    # 3. Invalid per-table container attribute -> E0103
    proj_attr = make_v1_book(
        tmp_path / "bad_attr",
        body='::: table {style="striped"}\n| A | B |\n|---|---|\n| 1 | 2 |\n:::\n',
    )
    res_attr = run_cli("check", "--project", proj_attr, "--json")
    assert res_attr.returncode != 0
    diag_attr = json.loads(res_attr.stdout)["diagnostics"]
    assert any(d["code"] == "E0103" for d in diag_attr), diag_attr


def test_incremental_rebuild_updates_table_style_on_config_change(tmp_path):
    body = "| A | B |\n|---|---|\n| 1 | 2 |\n"
    proj = make_v1_book(tmp_path, body=body)
    res1 = run_cli("build", "--project", proj, "--json")
    assert res1.returncode == 0, res1.stdout + res1.stderr
    html1 = (proj / "dist/html/pages/sec-1.html").read_text(encoding="utf-8")
    assert 'data-table-style="three-line"' in html1

    # Change only texel.toml [table].style without touching notes/main.md
    cfg_path = proj / "texel.toml"
    cfg_path.write_text(
        cfg_path.read_text(encoding="utf-8") + '\n[table]\nstyle = "normal"\n',
        encoding="utf-8",
    )
    res2 = run_cli("build", "--project", proj, "--json")
    assert res2.returncode == 0, res2.stdout + res2.stderr
    html2 = (proj / "dist/html/pages/sec-1.html").read_text(encoding="utf-8")
    assert 'data-table-style="normal"' in html2
    assert 'data-table-style="three-line"' not in html2
