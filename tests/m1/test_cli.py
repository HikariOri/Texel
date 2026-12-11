"""Real binary acceptance: no mocks, no network, user sources remain unchanged."""
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel")))


def run(*args):
    return subprocess.run([str(BIN), *map(str, args)], capture_output=True, text=True, encoding="utf-8")


def snapshot_tree(root: Path) -> dict[str, bytes]:
    return {p.relative_to(root).as_posix(): p.read_bytes() for p in sorted(root.rglob("*")) if p.is_file()}


def test_init_check_build_and_failed_publish(tmp_path):
    assert run("init", tmp_path).returncode == 0
    # Refuses to overwrite non-empty directory.
    assert run("init", tmp_path).returncode == 2
    source = tmp_path / "notes/intro.md"
    original = source.read_bytes()
    check = run("check", "--project", tmp_path, "--json")
    assert check.returncode == 0, check.stdout + check.stderr
    check_json = json.loads(check.stdout)
    assert check_json["status"] == "ok"
    assert check_json["diagnostics"] == []
    assert not (tmp_path / "dist").exists()

    build = run("build", "--project", tmp_path, "--json")
    assert build.returncode == 0, build.stdout + build.stderr
    build_json = json.loads(build.stdout)
    assert str(tmp_path) not in build.stdout
    assert build_json["manifest"]["schema_version"] == 1
    assert "manifest.json" not in [f["path"] for f in build_json["manifest"]["files"]]

    output = tmp_path / "dist/html"
    before = snapshot_tree(output)
    assert "index.html" in before
    assert "pages/sec-intro.html" in before
    assert "ir.json" in before
    assert "manifest.json" in before
    assert not any(p.startswith("assets/mathjax/") for p in before)
    assert not any(p.startswith("assets/katex/") for p in before)
    assert "https://cdn.jsdelivr.net/npm/mathjax@4.1.3" in (output / "assets/texel.js").read_text(encoding="utf-8")
    assert source.read_bytes() == original

    # Re-building is byte-for-byte deterministic.
    assert run("build", "--project", tmp_path).returncode == 0
    assert before == snapshot_tree(output)

    # T03: unclosed block and duplicate attribute fail and preserve previous dist.
    for fixture, code in [("unclosed.md", "E0101"), ("duplicate.md", "E0102")]:
        source.write_bytes((ROOT / "tests/m1/fixtures" / fixture).read_bytes())
        failed = run("build", "--project", tmp_path, "--json")
        assert failed.returncode == 1
        assert code in [d["code"] for d in json.loads(failed.stdout)["diagnostics"]]
        assert before == snapshot_tree(output)


def test_t01_markdown_and_t02_nested_fixtures(tmp_path):
    assert run("init", tmp_path).returncode == 0
    source = tmp_path / "notes/intro.md"
    output = tmp_path / "dist/html"

    # T01: ordinary Markdown + GFM + code protection + table raw TeX + raw HTML escaped
    source.write_bytes((ROOT / "tests/m1/fixtures/markdown.md").read_bytes())
    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    html = (output / "pages/sec-intro.html").read_text(encoding="utf-8")
    assert "<script>alert(1)</script>" not in html
    assert "&lt;script&gt;alert(1)&lt;/script&gt;" in html
    assert r'data-tex="\|x\|"' in html
    assert "::: theorem" in html
    assert "@thm-hidden" in html

    # T02: nested 4-colon / 3-colon + Chinese CRLF + quoted brace in attr
    source.write_bytes((ROOT / "tests/m1/fixtures/nested.md").read_bytes())
    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    ir = json.loads((output / "ir.json").read_text(encoding="utf-8"))
    blocks = ir["parts"][0]["chapters"][0]["sections"][0]["blocks"]
    assert blocks[0]["kind"] == "environment"
    assert blocks[0]["env"] == "theorem"
    assert blocks[0]["meta"]["id"] == "thm-a"
    assert blocks[0]["meta"]["title"] == "中文 } 标题"
    assert blocks[0]["body"][1]["kind"] == "environment"
    assert blocks[0]["body"][1]["env"] == "proof"
    assert blocks[0]["body"][1]["meta"]["relations"] == [{"kind": "of", "target": "thm-a"}]


def test_output_conflict_and_unsupported_gates(tmp_path):
    assert run("init", tmp_path).returncode == 0
    assert run("build", "--project", tmp_path).returncode == 0
    output = tmp_path / "dist/html"

    # Unknown file in dist/html must block overwrite.
    extra = output / "user-notes.txt"
    extra.write_text("keep me", encoding="utf-8")
    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 1
    assert "E0003" in [d["code"] for d in json.loads(res.stdout)["diagnostics"]]
    assert extra.read_text(encoding="utf-8") == "keep me"
    extra.unlink()

    # Modified managed file must block overwrite.
    index = output / "index.html"
    orig_index = index.read_bytes()
    index.write_text("<!-- user edit -->", encoding="utf-8")
    res = run("build", "--project", tmp_path, "--json")
    assert res.returncode == 1
    assert "E0003" in [d["code"] for d in json.loads(res.stdout)["diagnostics"]]
    assert index.read_text(encoding="utf-8") == "<!-- user edit -->"
    index.write_bytes(orig_index)

    # Restoring exact managed contents allows rebuild again.
    assert run("build", "--project", tmp_path).returncode == 0

    # Unknown CLI command exits 2 with E0002.
    res = run("nonexistent-subcmd", "--json")
    assert res.returncode == 2
    assert "E0002" in [d["code"] for d in json.loads(res.stdout)["diagnostics"]]
