"""M42 Parallel Markdown & Notebook compilation acceptance tests (determinism, CLI, & safety).

Verifies:
1. Official `site/` (53 pages, 4 books) compiled with `--jobs 1` vs `--jobs 4` yields
   100% byte-for-byte identical `dist/` files (SHA-256 verified).
2. Large mixed project (36 `.md` chapters + 4 `.ipynb` chapters + 10 blogs) yields
   100% byte-for-byte identical `dist/` under `--jobs 1` vs `--jobs 4`.
3. Invalid `--jobs` values and `notebook.maxConcurrency: 0` fail with exit code 2 / `E0002`.
4. Parallel `--execute --jobs 4` still rejects untrusted `.ipynb` chapters with `E0501`.
5. When host Python has `jupyter_client` + `ipykernel`, real multi-notebook parallel
   `--execute --jobs 3` matches `--jobs 1` byte-for-byte with atomic cache writes.
"""
from __future__ import annotations

import hashlib
import importlib.util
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


def write_file(root: Path, rel: str, content: str) -> None:
    full = root / rel
    full.parent.mkdir(parents=True, exist_ok=True)
    full.write_text(content, encoding="utf-8")


def hash_tree(root: Path) -> dict[str, str]:
    hashes: dict[str, str] = {}
    for p in sorted(root.rglob("*")):
        if p.is_file():
            rel = p.relative_to(root).as_posix()
            hashes[rel] = hashlib.sha256(p.read_bytes()).hexdigest()
    return hashes


def make_notebook(title: str, code: str, stdout_text: str) -> str:
    nb = {
        "nbformat": 4,
        "nbformat_minor": 5,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"}
        },
        "cells": [
            {"cell_type": "markdown", "id": "m1", "metadata": {}, "source": f"# {title}\n\n## Run\n"},
            {
                "cell_type": "code",
                "id": "c1",
                "metadata": {},
                "execution_count": 1,
                "source": code,
                "outputs": [
                    {"output_type": "stream", "name": "stdout", "text": stdout_text},
                ],
            },
        ],
    }
    return json.dumps(nb, indent=2)


class TestM42ParallelCompilation(unittest.TestCase):
    def test_official_site_jobs_1_vs_jobs_4_byte_identical_dist(self) -> None:
        site_dir = ROOT / "site"
        with tempfile.TemporaryDirectory(prefix="texel-m42-site-") as td:
            out_j1 = Path(td) / "dist-j1"
            out_j4 = Path(td) / "dist-j4"

            r1 = run_texel(
                "build", "--project", str(site_dir), "--output", str(out_j1), "--jobs", "1", "--no-cache", "--json"
            )
            self.assertEqual(r1.returncode, 0, f"jobs=1 failed:\n{r1.stdout}\n{r1.stderr}")

            r4 = run_texel(
                "build", "--project", str(site_dir), "--output", str(out_j4), "--jobs", "4", "--no-cache", "--json"
            )
            self.assertEqual(r4.returncode, 0, f"jobs=4 failed:\n{r4.stdout}\n{r4.stderr}")

            h1 = hash_tree(out_j1)
            h4 = hash_tree(out_j4)
            self.assertGreaterEqual(len(h1), 50)
            self.assertEqual(h1, h4, "Official site dist/ must be byte-for-byte identical between --jobs 1 and --jobs 4")

        dot_texel = site_dir / ".texel"
        if dot_texel.exists():
            shutil.rmtree(dot_texel, ignore_errors=True)

    def test_large_mixed_md_and_nb_project_jobs_1_vs_jobs_4_byte_identical(self) -> None:
        with tempfile.TemporaryDirectory(prefix="texel-m42-mix-") as td:
            proj = Path(td) / "big-site"
            write_file(
                proj,
                "texel.config.ts",
                """export default {
  site: { title: 'Parallel Bench' },
  i18n: { defaultLocale: 'en' },
  math: { renderer: 'katex', mode: 'static' },
  notebook: { maxConcurrency: 2 },
};
""",
            )
            md_names = [f"ch{i:02d}.md" for i in range(1, 37)]
            nb_names = [f"nb{i:02d}.ipynb" for i in range(1, 5)]
            all_chapters = md_names + nb_names
            write_file(
                proj,
                "books/main/index.md",
                "---\nid: main\ntitle: Main Book\nchapters:\n"
                + "\n".join(f"  - {c}" for c in all_chapters)
                + "\n---\n",
            )
            for idx, name in enumerate(md_names, start=1):
                write_file(
                    proj,
                    f"books/main/{name}",
                    f"---\nid: ch-{idx:02d}\n---\n\n# Chapter {idx}\n\n## Detail {{#sec-{idx:02d}}}\n\n"
                    f"::: theorem {{#thm-{idx:02d}}}\n$f_{{{idx}}}(x) = x^{{{idx}}}$.\n:::\n",
                )
            for idx, name in enumerate(nb_names, start=1):
                write_file(
                    proj,
                    f"books/main/{name}",
                    make_notebook(f"Notebook {idx}", f"print('NB', {idx} * 7)", f"NB {idx * 7}\n"),
                )
            for b in range(1, 11):
                write_file(
                    proj,
                    f"blogs/post-{b:02d}/index.md",
                    f"---\ntitle: Post {b:02d}\ndate: 2026-06-{b:02d}\n---\n\n# Post {b:02d}\n\nSee @ref(main::thm-01).\n",
                )

            out_j1 = Path(td) / "out-j1"
            out_j4 = Path(td) / "out-j4"

            r1 = run_texel(
                "build", "--project", str(proj), "--output", str(out_j1), "--jobs", "1", "--no-cache", "--json"
            )
            self.assertEqual(r1.returncode, 0, r1.stdout + r1.stderr)
            r4 = run_texel(
                "build", "--project", str(proj), "--output", str(out_j4), "--jobs", "4", "--no-cache", "--json"
            )
            self.assertEqual(r4.returncode, 0, r4.stdout + r4.stderr)

            self.assertEqual(hash_tree(out_j1), hash_tree(out_j4))

    def test_invalid_jobs_and_max_concurrency_rejected(self) -> None:
        with tempfile.TemporaryDirectory(prefix="texel-m42-inv-") as td:
            proj = Path(td) / "inv"
            write_file(proj, "texel.config.ts", "export default { site: { title: 'T' } };\n")
            write_file(proj, "books/b/index.md", "---\ntitle: B\nchapters:\n  - c.md\n---\n")
            write_file(proj, "books/b/c.md", "# C\n\nBody.\n")

            bad_zero = run_texel("check", "--project", str(proj), "--jobs", "0")
            self.assertEqual(bad_zero.returncode, 2)
            bad_str = run_texel("build", "--project", str(proj), "--jobs", "abc")
            self.assertEqual(bad_str.returncode, 2)

            write_file(
                proj,
                "texel.config.ts",
                "export default { site: { title: 'T' }, notebook: { maxConcurrency: 0 } };\n",
            )
            bad_cfg = run_texel("check", "--project", str(proj), "--json")
            self.assertEqual(bad_cfg.returncode, 2)
            self.assertIn("E0002", bad_cfg.stdout)

    def test_untrusted_notebooks_blocked_under_parallel_execute(self) -> None:
        with tempfile.TemporaryDirectory(prefix="texel-m42-trust-") as td:
            proj = Path(td) / "trust-site"
            write_file(proj, "texel.config.ts", "export default { site: { title: 'Trust' } };\n")
            write_file(
                proj,
                "books/lab/index.md",
                "---\ntitle: Lab\nchapters:\n  - a.ipynb\n  - b.ipynb\n  - c.ipynb\n---\n",
            )
            for name in ("a", "b", "c"):
                write_file(
                    proj,
                    f"books/lab/{name}.ipynb",
                    make_notebook(f"Lab {name}", f"print('{name}')", f"{name}\n"),
                )

            # Trust only `a.ipynb`; `b.ipynb` and `c.ipynb` remain untrusted.
            t_res = run_texel("trust", "--project", str(proj), "books/lab/a.ipynb")
            self.assertEqual(t_res.returncode, 0, t_res.stderr)

            chk = run_texel("check", "--project", str(proj), "--execute", "--jobs", "4", "--json")
            self.assertNotEqual(chk.returncode, 0)
            payload = json.loads(chk.stdout)
            e0501 = [d for d in payload["diagnostics"] if d["code"] == "E0501"]
            self.assertEqual(len(e0501), 2, f"Expected 2 E0501 errors for b & c, got: {payload['diagnostics']}")

    def test_parallel_multi_notebook_execute_real_worker_determinism(self) -> None:
        if importlib.util.find_spec("jupyter_client") is None or importlib.util.find_spec("ipykernel") is None:
            self.skipTest("host Python lacks jupyter_client/ipykernel for real --execute verification")

        with tempfile.TemporaryDirectory(prefix="texel-m42-exec-") as td:
            proj = Path(td) / "exec-site"
            write_file(
                proj,
                "texel.config.ts",
                f"""export default {{
  site: {{ title: 'Parallel Exec' }},
  math: {{ renderer: 'katex', mode: 'static' }},
  notebook: {{
    python: {json.dumps(sys.executable)},
    maxConcurrency: 3,
  }},
}};
""",
            )
            write_file(
                proj,
                "books/lab/index.md",
                "---\ntitle: Lab\nchapters:\n  - n1.ipynb\n  - n2.ipynb\n  - n3.ipynb\n---\n",
            )
            for i in (1, 2, 3):
                write_file(
                    proj,
                    f"books/lab/n{i}.ipynb",
                    make_notebook(f"NB {i}", f"import time; time.sleep(0.2); print('RESULT', {i} * 11)", ""),
                )
                tr = run_texel("trust", "--project", str(proj), f"books/lab/n{i}.ipynb")
                self.assertEqual(tr.returncode, 0, tr.stderr)

            out_j1 = Path(td) / "out-j1"
            out_j3 = Path(td) / "out-j3"
            r1 = run_texel(
                "build", "--project", str(proj), "--output", str(out_j1), "--execute", "--no-cache", "--jobs", "1", "--json"
            )
            self.assertEqual(r1.returncode, 0, r1.stdout + r1.stderr)
            r3 = run_texel(
                "build", "--project", str(proj), "--output", str(out_j3), "--execute", "--no-cache", "--jobs", "3", "--json"
            )
            self.assertEqual(r3.returncode, 0, r3.stdout + r3.stderr)

            self.assertEqual(hash_tree(out_j1), hash_tree(out_j3))
            for i in (1, 2, 3):
                html = (out_j3 / f"books/lab/chapters/ch-n{i}.html").read_text(encoding="utf-8")
                self.assertIn(f"RESULT {i * 11}", html)


if __name__ == "__main__":
    unittest.main()
