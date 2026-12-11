"""M6 acceptance tests: T19 full/incremental determinism, T20 source/output conflict, watch, and serve."""
from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import time
import urllib.error
import urllib.request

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


BOOK_3SEC = """schema_version = 1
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
[[parts.chapters.sections]]
id = "sec-c"
title = "丙节"
source = "notes/c.md"
"""

CFG_BASE = """schema_version = 1
[project]
title = "M6 增量测试"
language = "zh-CN"
output = "dist/html"
"""


def test_t19_incremental_vs_full_determinism_dirty_propagation_and_corrupt_cache(tmp_path: Path) -> None:
    proj = tmp_path / "inc"
    twin = tmp_path / "full"
    files = {
        "notes/a.md": "# 甲节\n\n::: theorem {#thm-a title=\"原定理\"}\n内容甲。\n:::\n",
        "notes/b.md": "# 乙节\n\n参见 @thm-a。\n",
        "notes/c.md": "# 丙节\n\n独立页面，不引用其他节。\n",
    }
    write_project(proj, CFG_BASE, BOOK_3SEC, files)

    # 1. Cold build.
    b1 = run("build", "--project", proj, "--json")
    assert b1.returncode == 0, b1.stdout + b1.stderr
    p1 = json.loads(b1.stdout)
    assert p1["stats"]["reused_pages"] == 0
    assert p1["stats"]["rendered_pages"] >= 3
    m1 = (proj / "dist" / "html" / "manifest.json").read_bytes()

    # 2. No-change incremental build: reuses all section pages + parse cache, identical manifest.
    b2 = run("build", "--project", proj, "--json")
    assert b2.returncode == 0, b2.stdout + b2.stderr
    p2 = json.loads(b2.stdout)
    assert p2["stats"]["parse_cache_hits"] >= 3
    assert p2["stats"]["reused_pages"] >= 3
    assert p2["stats"]["rendered_pages"] == 0
    assert (proj / "dist" / "html" / "manifest.json").read_bytes() == m1

    # 3. Edit sec-a: insert anonymous theorem shifting thm-a from 1.1.1 -> 1.1.2.
    # sec-a & sec-b (referencing thm-a) must re-render; independent sec-c must be reused!
    new_a = "# 甲节\n\n::: theorem\n匿名定理。\n:::\n\n::: theorem {#thm-a title=\"更新定理\"}\n内容甲更新。\n:::\n"
    (proj / "notes" / "a.md").write_text(new_a, encoding="utf-8")
    b3 = run("build", "--project", proj, "--json")
    assert b3.returncode == 0, b3.stdout + b3.stderr
    p3 = json.loads(b3.stdout)
    assert p3["stats"]["reused_pages"] >= 1
    assert p3["stats"]["rendered_pages"] >= 2
    assert "定理 1.1.2" in (proj / "dist" / "html" / "pages" / "sec-b.html").read_text(encoding="utf-8")

    # 4. Clean full build in twin project -> byte-for-byte identical manifest.json & all files!
    files_updated = dict(files)
    files_updated["notes/a.md"] = new_a
    write_project(twin, CFG_BASE, BOOK_3SEC, files_updated)
    b_full = run("build", "--project", twin, "--no-cache", "--json")
    assert b_full.returncode == 0, b_full.stdout + b_full.stderr
    m_inc = (proj / "dist" / "html" / "manifest.json").read_bytes()
    m_full = (twin / "dist" / "html" / "manifest.json").read_bytes()
    assert m_inc == m_full

    # 5. Corrupt cache files -> compiler discards corrupt cache cleanly and produces exact same manifest.
    cache_dir = proj / ".texel" / "cache"
    assert cache_dir.is_dir()
    for f in cache_dir.glob("*.json"):
        f.write_text("{corrupt json", encoding="utf-8")
    b_recover = run("build", "--project", proj, "--json")
    assert b_recover.returncode == 0, b_recover.stdout + b_recover.stderr
    assert (proj / "dist" / "html" / "manifest.json").read_bytes() == m_full


def test_t20_source_output_conflict_protection(tmp_path: Path) -> None:
    proj = tmp_path / "conflict"
    write_project(
        proj,
        CFG_BASE,
        BOOK_3SEC,
        {
            "notes/a.md": "# 甲节\n\n正文。\n",
            "notes/b.md": "# 乙节\n\n正文。\n",
            "notes/c.md": "# 丙节\n\n正文。\n",
            "styles/custom.csl": "<style/>",
        },
    )

    # Output overlapping style path -> E0002.
    (proj / "texel.toml").write_text(
        'schema_version = 1\n[project]\ntitle = "X"\noutput = "styles"\n'
        '[bibliography]\nstyle = "styles/custom.csl"\n',
        encoding="utf-8",
    )
    r_style = run("build", "--project", proj, "--json")
    assert r_style.returncode == 2
    assert any(d["code"] == "E0002" for d in json.loads(r_style.stdout)["diagnostics"])
    assert (proj / "styles" / "custom.csl").read_text(encoding="utf-8") == "<style/>"

    # Output pointing to an existing regular file -> fails without overwriting file.
    conflict_file = proj / "existing-file"
    conflict_file.write_text("KEEP ME", encoding="utf-8")
    (proj / "texel.toml").write_text(
        'schema_version = 1\n[project]\ntitle = "X"\noutput = "existing-file"\n',
        encoding="utf-8",
    )
    r_file = run("build", "--project", proj, "--json")
    assert r_file.returncode == 1
    assert conflict_file.read_text(encoding="utf-8") == "KEEP ME"

    # Normal build, then place unmanaged user file inside dist/html -> refuses overwrite.
    (proj / "texel.toml").write_text(CFG_BASE, encoding="utf-8")
    assert run("build", "--project", proj).returncode == 0
    unmanaged = proj / "dist" / "html" / "user-secret.txt"
    unmanaged.write_text("DO NOT DELETE", encoding="utf-8")
    r_unmanaged = run("build", "--project", proj, "--json")
    assert r_unmanaged.returncode == 1
    assert any(d["code"] == "E0003" for d in json.loads(r_unmanaged.stdout)["diagnostics"])
    assert unmanaged.read_text(encoding="utf-8") == "DO NOT DELETE"


def test_watch_cli_rebuilds_incrementally_on_source_change(tmp_path: Path) -> None:
    proj = tmp_path / "watch"
    write_project(
        proj,
        CFG_BASE,
        BOOK_3SEC,
        {
            "notes/a.md": "# 甲节\n\n初始内容。\n",
            "notes/b.md": "# 乙节\n\n内容乙。\n",
            "notes/c.md": "# 丙节\n\n内容丙。\n",
        },
    )

    # `--once` performs one clean build and exits 0.
    once = run("watch", "--project", proj, "--once", "--json")
    assert once.returncode == 0, once.stdout + once.stderr
    assert json.loads(once.stdout)["status"] == "ok"

    # Live watch with `--max-cycles 2`: initial build + 1 rebuild upon file change.
    proc = subprocess.Popen(
        [str(BIN), "watch", "--project", str(proj), "--debounce-ms", "100", "--max-cycles", "2", "--json"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
    )
    try:
        assert proc.stdout is not None
        first_line = proc.stdout.readline()
        assert first_line, proc.stderr.read() if proc.stderr else ""
        first_evt = json.loads(first_line)
        assert first_evt["status"] == "ok"

        time.sleep(0.25)
        (proj / "notes" / "a.md").write_text("# 甲节\n\n热更新内容！\n", encoding="utf-8")

        second_line = proc.stdout.readline()
        assert second_line
        second_evt = json.loads(second_line)
        assert second_evt["status"] == "ok"
        assert second_evt["stats"]["reused_pages"] >= 2
        proc.wait(timeout=10)
        assert proc.returncode == 0
        assert "热更新内容！" in (proj / "dist" / "html" / "pages" / "sec-a.html").read_text(encoding="utf-8")
    finally:
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=5)


def test_serve_cli_serves_dist_safely_and_blocks_traversal(tmp_path: Path) -> None:
    proj = tmp_path / "serve"
    shutil.copytree(ROOT / "tests/fixtures/basic", proj)
    proc = subprocess.Popen(
        [str(BIN), "serve", "--project", str(proj), "--port", "0", "--json"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
    )
    try:
        assert proc.stdout is not None
        ready_line = proc.stdout.readline()
        assert ready_line, proc.stderr.read() if proc.stderr else ""
        info = json.loads(ready_line)
        assert info["status"] == "serving"
        url = info["url"].rstrip("/")
        assert url.startswith("http://127.0.0.1:")

        with urllib.request.urlopen(f"{url}/pages/sec-limit.html", timeout=5) as resp:
            assert resp.status == 200
            html = resp.read().decode("utf-8")
            assert "def-continuity" in html

        with urllib.request.urlopen(f"{url}/graph.html", timeout=5) as resp:
            assert resp.status == 200

        # Traversal outside dist/html must return 404.
        try:
            urllib.request.urlopen(f"{url}/../../texel.toml", timeout=5)
            raise AssertionError("expected 404 for traversal")
        except urllib.error.HTTPError as err:
            assert err.code == 404
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
