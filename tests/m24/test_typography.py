"""Compile the two complete chapter examples from the typography guide."""
import json
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()
GUIDE = ROOT / "docs/spec/TYPOGRAPHY.md"


@pytest.fixture
def book(tmp_path):
    (tmp_path / "texel.toml").write_text(
        "schema_version=2\n[project]\nkind='book'\ntitle='数学'\nlanguage='zh-CN'\n", encoding="utf-8")
    (tmp_path / "book.toml").write_text(
        "schema_version=2\n[book]\nid='math'\ntitle='数学'\n"
        "[[chapters]]\nid='ch-area'\ntitle='面积'\nsource='area.md'\n", encoding="utf-8")
    return tmp_path


def test_invalid_inline_padding(book):
    (book / "area.md").write_text("# 面积\n\n取 $ x $。\n", encoding="utf-8")
    result = subprocess.run([BIN, "check", "--json"], cwd=book, capture_output=True, encoding="utf-8", timeout=30)
    assert result.returncode == 1
    # The padded pair is rejected before it becomes an inline math node.
    error, = json.loads(result.stdout)["diagnostics"]
    assert error["code"] == "E0101" and error["primary"]["source"] == "area.md"


@pytest.mark.parametrize("renderer", ["dynamic", "katex", "mathjax"])
def test_style_pair(book, renderer):
    if renderer != "dynamic" and (not shutil.which("node") or not (ROOT / "node_modules" / renderer).is_dir()):
        pytest.skip(f"Static rendering needs local Node.js and {renderer}")
    guide = GUIDE.read_text(encoding="utf-8")
    args = ["--math-mode", "dynamic"] if renderer == "dynamic" else ["--math-mode", "static", "--renderer", renderer]
    for heading in ("修改前", "修改后"):
        sample = guide.split(f"### {heading}\n\n````markdown\n")[1].split("\n````\n")[0] + "\n"
        source = book / "area.md"
        source.write_bytes(sample.encode())
        result = subprocess.run([BIN, "build", "--json", *args], cwd=book,
                                capture_output=True, encoding="utf-8", timeout=90)
        assert result.returncode == 0, (result.stdout, result.stderr)
        assert json.loads(result.stdout)["diagnostics"] == []
        assert source.read_bytes() == sample.encode()
        page = (book / "dist/html/chapters/ch-area.html").read_text(encoding="utf-8")
        assert page.count('class="tx-equation-number"') == 1
        assert 'class="tx-equation-number">(1.1)' in page
        assert page.count('data-target="eq-area"') == 1
        assert 'id="eq-area"' in page
        assert '<code>$x+y$</code>' in page and '@ref(eq-ghost)' in page
        assert 'href="https://example.org/a_b?q=1"' in page
        if renderer == "dynamic":
            assert page.count('data-tex=') == 2
        else:
            assert ('class="katex"' if renderer == "katex" else '<svg') in page
