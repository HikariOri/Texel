"""M39 Texel v2 retirement & migration acceptance suite (compatible with both pytest and unittest).

Verifies:
1. Zero v1 Rust HTML/CLI/TOML artifacts remain in `crates/` or `Cargo.toml`.
2. Zero `texel.toml` / `book.toml` / `blog.toml` remain in `examples/` or `site/`.
3. All 4 migrated `examples/` and `site/` compile cleanly via `packages/texel/dist/cli.js`.
4. Real Jupyter Notebook trust/untrusted-protection, HTML/SVG sanitization, and `texel format` work in v2.
"""
from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CLI_JS = ROOT / "packages/texel/dist/cli.js"


def engine_env() -> dict[str, str]:
    env = os.environ.copy()
    exe = "texel-engine.exe" if sys.platform == "win32" else "texel-engine"
    rel = ROOT / "target/release" / exe
    dbg = ROOT / "target/debug" / exe
    if "TEXEL_ENGINE_BIN" not in env:
        env["TEXEL_ENGINE_BIN"] = str(rel if rel.exists() else dbg)
    return env


def run_texel(*args: str, cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["node", str(CLI_JS), *args],
        cwd=str(cwd or ROOT),
        env=engine_env(),
        text=True,
        encoding="utf-8",
        capture_output=True,
        check=False,
    )


class TestTexelV2Migration(unittest.TestCase):
    def test_rust_workspace_has_zero_html_cli_or_toml_dependencies(self) -> None:
        self.assertFalse((ROOT / "crates/render-html").exists(), "crates/render-html must be removed in M39")
        self.assertFalse((ROOT / "crates/cli").exists(), "crates/cli must be removed in M39")

        cargo_toml = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        self.assertNotIn("render-html", cargo_toml)
        self.assertNotIn('"crates/cli"', cargo_toml)
        self.assertNotIn("toml =", cargo_toml)

        for rs_file in (ROOT / "crates").rglob("*.rs"):
            txt = rs_file.read_text(encoding="utf-8")
            self.assertNotIn("<!DOCTYPE html>", txt, f"HTML leaked into Rust source: {rs_file}")
            self.assertNotIn("texel_render_html", txt, f"v1 render-html reference leaked in {rs_file}")

    def test_examples_and_site_have_zero_legacy_toml_manifests(self) -> None:
        for folder in (ROOT / "examples", ROOT / "site"):
            for name in ("texel.toml", "book.toml", "blog.toml"):
                found = list(folder.rglob(name))
                self.assertEqual(found, [], f"Legacy {name} still exists: {found}")

    def test_migrated_v2_examples_and_official_site_build_cleanly(self) -> None:
        cases = [
            ("examples/minimal-book", 4, False),
            ("examples/minimal-blog", 4, False),
            ("examples/site", 12, True),
            ("examples/textbook", 15, False),
            ("site", 50, True),
        ]
        for rel_project, min_pages, expect_graph in cases:
            with self.subTest(project=rel_project):
                src = ROOT / rel_project
                with tempfile.TemporaryDirectory(prefix="texel-m39-") as td:
                    out_dir = Path(td) / "dist"
                    res = run_texel("build", "--project", str(src), "--output", str(out_dir), "--json")
                    self.assertEqual(
                        res.returncode,
                        0,
                        f"{rel_project} build failed:\nSTDOUT:\n{res.stdout}\nSTDERR:\n{res.stderr}",
                    )
                    payload = json.loads(res.stdout)
                    self.assertTrue(payload["ok"])
                    self.assertGreaterEqual(payload["pages"], min_pages)
                    self.assertTrue((out_dir / "index.html").is_file())
                    self.assertEqual((out_dir / "graph.html").is_file(), expect_graph)
                    self.assertTrue((out_dir / "search-data.js").is_file())
                dot_texel = src / ".texel"
                if dot_texel.exists():
                    shutil.rmtree(dot_texel, ignore_errors=True)

    def test_v2_notebook_untrusted_blocked_and_trusted_sanitizes(self) -> None:
        with tempfile.TemporaryDirectory(prefix="texel-m39-nb-") as td:
            proj = Path(td) / "nb-proj"
            book_dir = proj / "books/lab"
            book_dir.mkdir(parents=True)
            (proj / "texel.config.ts").write_text(
                "export default { site: { title: 'NB Test' }, math: { renderer: 'katex' } };\n",
                encoding="utf-8",
            )
            (book_dir / "index.md").write_text(
                "---\ntitle: Lab\nchapters:\n  - exp.ipynb\n---\n\nNotebook test.\n",
                encoding="utf-8",
            )
            nb_content = {
                "nbformat": 4,
                "nbformat_minor": 5,
                "metadata": {
                    "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"}
                },
                "cells": [
                    {"cell_type": "markdown", "id": "m1", "metadata": {}, "source": "# Lab Chapter\n\n## Run\n"},
                    {
                        "cell_type": "code",
                        "id": "c1",
                        "metadata": {},
                        "execution_count": 1,
                        "source": "print('UNTRUSTED_CHECK', 6 * 7)",
                        "outputs": [
                            {
                                "output_type": "display_data",
                                "data": {
                                    "text/html": "<script>alert(1)</script><table><tr><th>k</th></tr><tr><td>42</td></tr></table>"
                                },
                                "metadata": {},
                            }
                        ],
                    },
                ],
            }
            (book_dir / "exp.ipynb").write_text(json.dumps(nb_content), encoding="utf-8")

            # 1. `--execute` MUST refuse untrusted notebook (E0501)
            untrusted = run_texel("check", "--project", str(proj), "--execute", "--json")
            self.assertNotEqual(untrusted.returncode, 0)
            diag_codes = [d["code"] for d in json.loads(untrusted.stdout)["diagnostics"]]
            self.assertIn("E0501", diag_codes)

            # 2. Cached outputs compile cleanly and `<script>` is sanitized out
            cached_build = run_texel("build", "--project", str(proj), "--json")
            self.assertEqual(cached_build.returncode, 0, cached_build.stdout + cached_build.stderr)
            ch_files = list((proj / "dist/books/lab/chapters").glob("*.html"))
            self.assertEqual(len(ch_files), 1)
            ch_html = ch_files[0].read_text(encoding="utf-8")
            self.assertNotIn("<script>alert(1)</script>", ch_html)
            self.assertIn("42", ch_html)

            # 3. `texel trust` records trust without needing `texel.toml`
            trust_res = run_texel("trust", "--project", str(proj), "books/lab/exp.ipynb")
            self.assertEqual(trust_res.returncode, 0, trust_res.stderr)
            self.assertTrue((proj / ".texel/trust.json").is_file())

    def test_v2_format_check_and_write_preserves_math(self) -> None:
        with tempfile.TemporaryDirectory(prefix="texel-m39-fmt-") as td:
            proj = Path(td) / "fmt-proj"
            proj.mkdir()
            md = proj / "note.md"
            md.write_text("使用Rust编写$x+1$公式。\n", encoding="utf-8")

            chk = run_texel("format", "--project", str(proj), "--check", "note.md")
            self.assertNotEqual(chk.returncode, 0)

            wrt = run_texel("format", "--project", str(proj), "--write", "note.md")
            self.assertEqual(wrt.returncode, 0)
            self.assertEqual(md.read_text(encoding="utf-8"), "使用 Rust 编写 $x+1$ 公式。\n")


if __name__ == "__main__":
    unittest.main()
