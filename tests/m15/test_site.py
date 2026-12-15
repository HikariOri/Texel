"""Official v2 site with localized guides and a shared textbook demo."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()
SITE = ROOT / "site"
TEXTBOOK = ROOT / "examples/textbook"
GUIDE_CHAPTERS = [
    "ch-overview", "ch-quickstart", "ch-config", "ch-writing",
    "ch-notebooks", "ch-graph-search", "ch-themes-math", "ch-cli-diagnostics",
]
IGNORED = shutil.ignore_patterns("dist", ".texel")


def toml(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def sources(root: Path) -> dict[str, bytes]:
    files = {}
    for path in root.rglob("*"):
        rel = path.relative_to(root)
        if path.is_file() and rel.parts[0] not in {"dist", ".texel"} and rel.as_posix() != "texel.toml":
            files[rel.as_posix()] = path.read_bytes().replace(b"\r\n", b"\n")
    return files


def build(tmp_path: Path, *args: str) -> Path:
    project = tmp_path / "site"
    shutil.copytree(SITE, project, ignore=IGNORED)
    for command in ("check", "build"):
        result = subprocess.run([BIN, command, "--project", project, *args], capture_output=True, encoding="utf-8", timeout=300)
        assert result.returncode == 0, (command, result.stdout, result.stderr)
        assert "W0" not in result.stdout + result.stderr, result.stdout + result.stderr
    return project / "dist/html"


def test_site_is_v2_project_without_v1_leftovers():
    config = toml(SITE / "texel.toml")
    assert config["schema_version"] == 2
    assert config["project"]["kind"] == "project"
    assert config["project"].get("output", "dist/html") == "dist/html"
    assert [(b["id"], b["path"]) for b in config["books"]] == [
        ("guide", "guide/book.toml"), ("guide-en", "guide-en/book.toml"),
        ("guide-ja", "guide-ja/book.toml"), ("notes", "textbook/book.toml")]
    assert config["math"]["renderer"] == "katex"
    for key in ("favicon", "logo"):
        assert (SITE / config["appearance"][key]).is_file()
    assert not (SITE / "book.toml").exists()
    assert not (SITE / "notes").exists()
    guide = toml(SITE / "guide/book.toml")
    assert guide["book"]["id"] == "guide"
    ids = [c["id"] for part in guide["parts"] for c in part["chapters"]]
    assert ids == GUIDE_CHAPTERS


def sync(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run([sys.executable, ROOT / "scripts/sync_site_demo.py", *args],
                          capture_output=True, encoding="utf-8", timeout=60)


def test_demo_book_is_an_exact_copy_of_textbook():
    assert sources(SITE / "textbook") == sources(TEXTBOOK), "run python scripts/sync_site_demo.py"
    assert sync("--check").returncode == 0
    site, textbook = toml(SITE / "texel.toml"), toml(TEXTBOOK / "texel.toml")
    assert textbook["math"]["macros"].items() <= site["math"]["macros"].items()
    assert textbook["environments"].keys() <= site["environments"].keys()
    keys = lambda path: set(re.findall(r"@[a-z]+\{([a-z0-9]+),", path.read_text(encoding="utf-8")))
    assert keys(TEXTBOOK / "references.bib") <= keys(SITE / "references.bib")


def test_sync_script_copies_textbook_and_removes_stale_files(tmp_path):
    for rel in ("examples/textbook", "site/textbook"):
        shutil.copytree(ROOT / rel, tmp_path / rel, ignore=IGNORED)
    shutil.copy(ROOT / "examples/textbook/texel.toml", tmp_path / "examples/textbook/texel.toml")
    (tmp_path / "examples/textbook/analysis/limits.md").write_text("# 极限与连续\n\n已修改\n", encoding="utf-8")
    (tmp_path / "examples/textbook/extra").mkdir()
    (tmp_path / "examples/textbook/extra/new.md").write_text("## 新节\n", encoding="utf-8")
    (tmp_path / "site/textbook/stale/old.md").parent.mkdir()
    (tmp_path / "site/textbook/stale/old.md").write_text("old", encoding="utf-8")
    (tmp_path / "site/textbook/dist").mkdir()
    (tmp_path / "site/textbook/dist/keep.html").write_text("keep", encoding="utf-8")
    check = sync("--check", "--root", str(tmp_path))
    assert check.returncode == 1
    for line in ("update site/textbook/analysis/limits.md", "add site/textbook/extra/new.md",
                 "remove site/textbook/stale/old.md"):
        assert line in check.stdout
    assert sync("--root", str(tmp_path)).returncode == 0
    assert sources(tmp_path / "site/textbook") == sources(tmp_path / "examples/textbook")
    assert not (tmp_path / "site/textbook/stale").exists()
    assert not (tmp_path / "site/textbook/texel.toml").exists()
    assert (tmp_path / "site/textbook/dist/keep.html").is_file()
    assert sync("--check", "--root", str(tmp_path)).returncode == 0


def check_links(out: Path) -> None:
    broken = []
    pattern = re.compile(r'(?:href|src)="([^"]+)"')
    ids: dict[Path, set[str]] = {}
    for page in out.rglob("*.html"):
        for link in pattern.findall(page.read_text(encoding="utf-8")):
            if re.match(r"^(?:[a-z]+:|//|#|data:)", link):
                continue
            target, _, fragment = unquote(link).partition("#")
            target = target.split("?", 1)[0]
            path = (page.parent / target).resolve()
            if not path.exists():
                broken.append(f"{page.relative_to(out).as_posix()} -> {link}")
                continue
            if fragment and path.suffix == ".html":
                if path not in ids:
                    ids[path] = set(re.findall(r'id="([^"]+)"', path.read_text(encoding="utf-8")))
                if fragment not in ids[path]:
                    broken.append(f"{page.relative_to(out).as_posix()} -> {link}")
    assert broken == []


def test_site_builds_with_cross_book_links(tmp_path):
    out = build(tmp_path)
    index = (out / "index.html").read_text(encoding="utf-8")
    books = (out / "books/index.html").read_text(encoding="utf-8")
    assert 'href="books/index.html"' in index
    assert 'class="tx-logo"' in index
    assert "guide/index.html" in books and "notes/index.html" in books
    guides = ("guide", "guide-en", "guide-ja")
    for guide in guides:
        assert f"{guide}/index.html" in books
        for chapter in GUIDE_CHAPTERS:
            page = out / f"books/{guide}/chapters/{chapter}.html"
            html = page.read_text(encoding="utf-8")
            for other in guides:
                if other != guide:
                    assert f'data-target="{other}::{chapter}" href="../../../books/{other}/chapters/{chapter}.html"' in html, page.name
            if chapter in ("ch-overview", "ch-notebooks"):
                assert "books/notes/chapters/ch-integral.html#sec-ftc" in html
    for chapter in ("ch-limits", "ch-derivative", "ch-integral", "ch-groups", "ch-linear", "ch-markdown"):
        assert (out / f"books/notes/chapters/{chapter}.html").is_file(), chapter
    overview = (out / "books/guide/chapters/ch-overview.html").read_text(encoding="utf-8")
    assert "../../../books/notes/chapters/ch-integral.html#sec-ftc" in overview
    notebooks = (out / "books/guide/chapters/ch-notebooks.html").read_text(encoding="utf-8")
    assert "../../../books/notes/chapters/ch-integral.html#sec-ftc" in notebooks
    assert not (out / "pages").exists() and not (out / "parts").exists()
    check_links(out)


def test_pages_workflow_publishes_site_output():
    workflow = (ROOT / ".github/workflows/pages.yml").read_text(encoding="utf-8")
    assert "texel check --project site" in workflow
    assert "texel build --project site" in workflow
    assert "path: site/dist/html" in workflow
