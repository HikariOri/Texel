"""Check the published reference against the real binary without evaluating shell snippets."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()
MANUAL = ROOT / "docs/manual"
BOOK = ROOT / "tests/m13/fixtures/equations"


def run(cwd, *args, ok=True):
    result = subprocess.run([BIN, *args], cwd=cwd, capture_output=True, encoding="utf-8", timeout=30)
    assert (result.returncode == 0) == ok, (args, result.stdout, result.stderr)
    return result.stdout


def test_cli_reference_matches_help(tmp_path):
    help_text = run(tmp_path, "--help").split("Commands:\n")[1].split("Options:")[0]
    commands = set(re.findall(r"^  (\w+)\s", help_text, re.M)) - {"help"}
    manual = (MANUAL / "06-cli.md").read_text(encoding="utf-8")
    usage = {}
    for block in re.findall(r"```text\n(.*?)\n```", manual, re.S):
        for line in block.replace("\n    ", " ").splitlines():
            if line.startswith("texel "):
                usage[line.split()[1]] = set(re.findall(r"--[\w-]+", line))
    assert commands == set(usage)
    for command in sorted(commands):
        options = run(tmp_path, command, "--help").split("Options:")[1]
        flags = set(re.findall(r"^ +(--[\w-]+)", options, re.M))
        assert usage[command] == flags, command
        assert "texel " + command in (ROOT / "site/guide/chapters/cli-diagnostics.md").read_text(encoding="utf-8")


def test_documented_authoring(tmp_path):
    run(tmp_path, "create", "library", "--project", "--dry-run")
    assert not (tmp_path / "library").exists()
    run(tmp_path, "create", "library", "--project")
    site = tmp_path / "library"
    run(site, "add", "book", "algebra")
    run(site, "add", "chapter", "matrices", "--book", "algebra")
    run(site, "add", "section", "spectral", "--book", "algebra", "--chapter", "matrices")
    run(site, "add", "blog", "svd")
    run(site, "check")
    assert not (site / "dist").exists()
    run(site, "build", "--book", "algebra")
    assert (site / "dist/books/algebra/chapters/matrices.html").is_file()
    run(site, "watch", "--blog", "svd", "--once")
    assert (site / "dist/articles/svd/index.html").is_file()
    run(site, "build", "--book", "algebra", "--all-blogs", ok=False)
    run(tmp_path, "create", "bad", "--book", "--collection", ok=False)
    assert not (tmp_path / "bad").exists()
    run(tmp_path, "create", "posts", "--blog", "--collection")
    assert (tmp_path / "posts/blog.toml").is_file()
    run(tmp_path, "init", "my-notes")
    graph = run(tmp_path, "graph", "--project", "my-notes", "--focus", "thm-sample", "--json")
    assert "thm-sample" in graph


def test_first_book_from_manual(tmp_path):
    doc = (MANUAL / "02-project.md").read_text(encoding="utf-8")
    sample = doc.split("## 最小示例\n")[1].split("## 根配置 texel.toml")[0]
    files = re.findall(r"```(?:toml|markdown)\n(.*?)\n```", sample, re.S)
    assert len(files) == 3
    for name, text in zip(("texel.toml", "book.toml", "limits.md"), files):
        (tmp_path / name).write_text(text + "\n", encoding="utf-8")
    run(tmp_path, "check")
    run(tmp_path, "build")
    page = tmp_path / "dist/html/chapters/ch-limits.html"
    assert 'class="tx-equation-number">(1.1)' in page.read_text(encoding="utf-8")


@pytest.mark.parametrize(("variant", "numbers"), [
    ("默认", ["1.1", None, "1.2", "1.3", "2.1"]),
    ("按节重置", ["1.1.1", None, "1.1.2", "1.2.1", "2.1.1"]),
    ("自定义格式", ["E1-1", None, "E1-2", "E1-3", "E2-1"]),
])
def test_equation_examples(tmp_path, variant, numbers):
    project = shutil.copytree(BOOK, tmp_path / "book", ignore=shutil.ignore_patterns("dist", ".texel"))
    doc = (MANUAL / "02-project.md").read_text(encoding="utf-8")
    if variant != "默认":
        snippet = doc.split(f"### {variant}\n", 1)[-1].split("```toml\n", 1)[-1].split("```")[0]
        assert snippet.startswith("[numbering.counters.equation]")
        with (project / "texel.toml").open("a", encoding="utf-8") as config:
            config.write("\n" + snippet)
    run(project, "build")
    out = project / "dist/html"
    symbols = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    ids = ("eq-first", "eq-skip", "eq-next", "eq-last", "eq-product")
    assert [symbols[key]["number"] for key in ids] == numbers
    html = (out / "chapters/ch-products.html").read_text(encoding="utf-8")
    assert f'href="ch-sums.html#eq-last">公式 ({numbers[3]})</a>' in html
    assert "cdn.jsdelivr.net" in html
    manifest = (out / "manifest.json").read_bytes()
    with (project / "book.toml").open("a", encoding="utf-8") as book:
        book.write('\n[numbering.counters.equation]\nscope="section"\nformat="{n}"\nmembers=["equation"]\n')
    failed = json.loads(run(project, "build", "--json", ok=False))
    assert failed["diagnostics"][0]["code"] == "E0301"
    assert (out / "manifest.json").read_bytes() == manifest
