"""Reader documentation in the checkout and the compiled v2 site."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

import pytest

ROOT = Path(__file__).resolve().parents[2]
MANUAL = ROOT / "docs/manual"
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()


@pytest.mark.parametrize("language", ["en", "ja"])
def test_translated_book_builds(tmp_path, language):
    text = (MANUAL / language / "02-project.md").read_text(encoding="utf-8")
    samples = re.findall(r"```(?:toml|markdown)\n(.*?)\n```", text, re.S)
    for filename, body in zip(("texel.toml", "book.toml", "limits.md"), samples[:3], strict=True):
        (tmp_path / filename).write_text(body + "\n", encoding="utf-8")
    original = samples[0]
    for override, expected in [("", "1.1"), (samples[3], "1.1.1"), (samples[4], "E1-1")]:
        (tmp_path / "texel.toml").write_text(original + "\n" + override, encoding="utf-8")
        subprocess.run([BIN, "build", "--project", tmp_path], check=True, timeout=30)
        html = (tmp_path / "dist/html/chapters/ch-limits.html").read_text(encoding="utf-8")
        assert f'class="tx-equation-number">({expected})' in html


def test_translated_navigation():
    for name in ("README.md", "README.en.md", "README.ja.md"):
        for parent in (ROOT / "docs", ROOT / "examples"):
            text = (parent / name).read_text(encoding="utf-8")
            for other in ("README.md", "README.en.md", "README.ja.md"):
                if other != name:
                    assert f"]({other})" in text
    for filename, subdir, catalogue in [
        ("README.md", "en/", "README.en.md"),
        ("README.ja.md", "ja/", "README.ja.md"),
        ("README.zh-CN.md", "", "README.md"),
    ]:
        text = (ROOT / filename).read_text(encoding="utf-8")
        assert f"](docs/manual/{subdir}README.md)" in text
        assert f"](examples/{catalogue})" in text
    for page in MANUAL.rglob("*.md"):
        nav = page.read_text(encoding="utf-8").split("\n\n")[1]
        links = re.findall(r"\]\(([^)]+)\)", nav)
        targets = {(page.parent / link).resolve() for link in links if Path(link).name == page.name}
        assert targets == set(MANUAL.rglob(page.name)) - {page}


def test_manual_and_catalogue_translations():
    for language in ("en", "ja"):
        localized = MANUAL / language
        assert {p.name for p in localized.glob("*.md")} == {p.name for p in MANUAL.glob("*.md")}
        for source in MANUAL.glob("*.md"):
            translation = (localized / source.name).read_text(encoding="utf-8")
            chinese = source.read_text(encoding="utf-8")
            assert translation != chinese
            assert f"../{source.name}" in translation
            assert f"{language}/{source.name}" in chinese
            if source.name == "08-diagnostics.md":
                codes = lambda text: set(re.findall(r"\b[EW]\d{4}\b", text))
                assert codes(translation) == codes(chinese)
            if source.name == "06-cli.md":
                usage = lambda text: re.findall(r"```text\n(.*?)\n```", text, re.S)
                assert usage(translation) == usage(chinese)
        def commands(filename):
            text = (ROOT / "examples" / filename).read_text(encoding="utf-8")
            return [line.split(" #")[0].rstrip() for line in text.splitlines() if line.startswith("texel ")]
        assert commands(f"README.{language}.md") == commands("README.md")


def test_guides_share_chapter_ids():
    books = tomllib.loads((ROOT / "site/texel.toml").read_text(encoding="utf-8"))["books"]
    paths = {book["id"]: ROOT / "site" / book["path"] for book in books}
    def chapters(book):
        manifest = tomllib.loads(paths[book].read_text(encoding="utf-8"))
        return [chapter["id"] for part in manifest["parts"] for chapter in part["chapters"]]
    for lang in ("en", "ja"):
        assert chapters(f"guide-{lang}") == chapters("guide")
    subprocess.run([sys.executable, ROOT / "scripts/sync_site_guides.py", "--check"], check=True)
