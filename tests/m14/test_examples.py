"""Run every command listed in examples/README.md against temporary copies of the examples.

Commands are parsed from ``sh`` blocks and passed to the real binary without a shell.
"""
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys

import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()
EXAMPLES = ROOT / "examples"
EXPECTED = ["minimal-book", "minimal-blog", "textbook", "site"]
SCANNED = ["README.md", "README.zh-CN.md", "README.ja.md", "docs/manual", "examples", "site", "scripts", "tests", "crates"]


def catalogue() -> dict[str, list[list[str]]]:
    text = (EXAMPLES / "README.md").read_text(encoding="utf-8")
    entries = {}
    for name, body in re.findall(r"^## `([a-z0-9-]+)`\n(.*?)(?=^## |\Z)", text, re.M | re.S):
        commands = []
        for block in re.findall(r"```sh\n(.*?)\n```", body, re.S):
            for line in block.splitlines():
                if line.startswith("texel "):
                    commands.append(shlex.split(line.split(" #", 1)[0]))
        entries[name] = commands
    return entries


def local_kernel(base: Path) -> dict[str, str]:
    kernel = base / ".test-jupyter/kernels/texel-examples"
    kernel.mkdir(parents=True)
    (kernel / "kernel.json").write_text(json.dumps({
        "argv": [sys.executable, "-m", "ipykernel_launcher", "-f", "{connection_file}"],
        "display_name": "Texel examples",
        "language": "python",
    }), encoding="utf-8")
    return {
        **os.environ,
        "JUPYTER_PATH": str(base / ".test-jupyter"),
        "JUPYTER_RUNTIME_DIR": str(base / ".test-runtime"),
        "TEXEL_WORKER_DIR": str(ROOT / "workers/python"),
        "PYTHONIOENCODING": "utf-8",
    }


def copy_example(name: str, base: Path) -> Path:
    target = base / "examples" / name
    shutil.copytree(EXAMPLES / name, target, ignore=shutil.ignore_patterns("dist", ".texel"))
    return target


def static_math_available() -> bool:
    """Static math needs Node.js plus the locked mathjax/katex packages next to the worker."""
    node = shutil.which("node")
    if node is None:
        return False
    probe = subprocess.run([node, "-e", "require.resolve('mathjax'); require.resolve('katex')"],
                           cwd=ROOT / "workers/math", capture_output=True, timeout=30)
    return probe.returncode == 0


def run(cwd: Path, args: list[str], env=None) -> str:
    result = subprocess.run([BIN, *args], cwd=cwd, env=env, capture_output=True, encoding="utf-8", timeout=180)
    assert result.returncode == 0, (args, result.stdout, result.stderr)
    return result.stdout


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def test_catalogue_lists_every_example():
    present = sorted(p.name for p in EXAMPLES.iterdir() if (p / "texel.toml").is_file())
    assert present == sorted(EXPECTED)
    entries = catalogue()
    assert list(entries) == EXPECTED
    for name, commands in entries.items():
        assert commands, name
        for args in commands:
            assert args[0] == "texel" and f"examples/{name}" in args, (name, args)


def test_repository_links_only_existing_examples():
    stale = []
    for item in SCANNED:
        path = ROOT / item
        files = [path] if path.is_file() else [p for p in path.rglob("*") if p.suffix in {".md", ".py", ".js", ".rs"}]
        for file in files:
            if {"node_modules", "target", "dist", ".texel"} & set(file.parts):
                continue
            for name in re.findall(r"examples/([a-z0-9][a-z0-9-]*)", read(file)):
                if not (EXAMPLES / name / "texel.toml").is_file():
                    stale.append(f"{file.relative_to(ROOT).as_posix()}: examples/{name}")
    assert stale == []
    readme = read(EXAMPLES / "README.md")
    for link in re.findall(r"\]\(([^)#:]+)(?:#[^)]*)?\)", readme):
        assert (EXAMPLES / link).exists(), link


@pytest.mark.parametrize("name", EXPECTED)
def test_listed_commands_reproduce(tmp_path, name):
    project = copy_example(name, tmp_path)
    env = None
    for args in catalogue()[name]:
        command = args[1]
        if command == "serve" or (command == "watch" and "--once" not in args):
            continue
        if "static" in args and not static_math_available():
            continue
        if "--execute" in args and env is None:
            env = local_kernel(tmp_path)
            python = sys.executable.replace("\\", "\\\\")
            with (project / "texel.toml").open("a", encoding="utf-8") as config:
                config.write(f'\n[notebook]\npython = "{python}"\nkernel_name = "texel-examples"\n')
        run(tmp_path, args[1:], env)
    check_outputs(name, project)


def check_outputs(name: str, project: Path) -> None:
    out = project / "dist/html"
    if name == "minimal-book":
        assert 'class="tx-equation-number">(1.1)' in read(out / "chapters/ch-limits.html")
    elif name == "minimal-blog":
        index = read(out / "index.html")
        assert "e^{i\\pi}+1=0" in index and "tx-entry" not in index
    elif name == "textbook":
        symbols = json.loads(read(out / "symbols.json"))
        numbers = {key: symbols[key]["number"] for key in (
            "def-limit", "thm-product", "tbl-derivatives", "thm-ftc", "eq-ftc", "thm-lagrange", "thm-det", "fig-circle")}
        assert numbers == {
            "def-limit": "1.1.1", "thm-product": "2.2.1", "tbl-derivatives": "2.1", "thm-ftc": "3.1.1",
            "eq-ftc": "3.1", "thm-lagrange": "4.1.5", "thm-det": "5.1.1", "fig-circle": "5.1",
        }
        part = read(out / "parts/part-algebra.html")
        assert part.index("ch-groups.html") < part.index("ch-linear.html")
        integral = read(out / "chapters/ch-integral.html")
        assert "0.841471 0.841471" in integral and "代码被隐藏，仅显示输出" in integral
        assert "print('代码被隐藏" not in integral
        assert 'class="tx-env tx-env-technique' in read(out / "chapters/ch-limits.html")
        assert 'data-bib-key="rudin1976"' in read(out / "references.html")
        assert (out / "pages/notation.html").is_file()
        edges = {(e["from"], e["to"], e["kind"]) for e in json.loads(read(out / "graph.json"))["edges"]}
        assert ("thm-ftc", "def-continuity", "depends_on") in edges
        assert (project / "dist/mathjax/chapters/ch-limits.html").is_file()
    elif name == "site":
        index = read(out / "index.html")
        books_page = read(out / "books/index.html")
        blog_page = read(out / "blog/index.html")
        assert 'href="books/index.html"' in index and 'href="blog/index.html"' in index
        assert 'class="tx-logo"' in index and 'class="tx-banner"' in index
        assert '<p class="tx-profile-name">林知</p>' in index and 'class="tx-avatar"' in index
        assert "线性代数" in books_page and '<p class="tx-subtitle">从对称矩阵到奇异值</p>' in books_page
        assert '更新于 <time datetime="2026-12-12">' in books_page
        assert "理解奇异值分解" in blog_page and "线性代数" in blog_page
        footer = '<footer class="tx-footer"><p>© 2026 林知 · 本站内容采用 CC BY 4.0 许可</p></footer>'
        assert footer in index and footer in read(out / "articles/geometry/index.html")
        assert 'id="thm-spectral"' in read(out / "books/algebra/chapters/ch-matrices.html")
        assert "ch-matrices.html#thm-spectral" in read(out / "articles/svd/index.html")
        assert (project / "dist/books/algebra/chapters/ch-matrices.html").is_file()
        assert (project / "dist/articles/svd/index.html").is_file()
        assert (project / "dist/blog/index.html").is_file()
        assert (out / "about/index.html").is_file()
        assert (out / "books/index.html").is_file()
        assert (out / "blog/index.html").is_file()
        assert (out / "blog/archives/index.html").is_file()
        assert (out / "tags/index.html").is_file()
        assert '更新于 <time datetime="2026-12-15">' in read(out / "articles/svd/index.html")


def test_textbook_build_is_deterministic(tmp_path):
    manifests = []
    for copy in ("a", "b"):
        project = copy_example("textbook", tmp_path / copy)
        run(project, ["build"])
        manifests.append((project / "dist/html/manifest.json").read_bytes())
    assert manifests[0] == manifests[1]
