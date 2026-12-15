"""Exercise bundled CSL decoding in fresh CLI processes without executing notebooks."""
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel")))


def test_repeated_textbook(tmp_path):
    book = tmp_path / "book"
    shutil.copytree(ROOT / "examples/textbook", book, ignore=shutil.ignore_patterns("dist", ".texel"))
    for iteration in range(int(os.environ.get("TEXEL_CSL_RUNS", "8"))):
        result = subprocess.run([BIN, "check", "--project", book], capture_output=True, timeout=30)
        assert result.returncode == 0, (iteration, result.returncode, result.stderr[-300:])


def test_bundled_style_archive_paths(tmp_path):
    styles = ("gb-t-7714-2015-numeric", "apa", "ieee")
    rendered_refs = {}
    for style in styles:
        book = tmp_path / style
        shutil.copytree(ROOT / "examples/textbook", book, ignore=shutil.ignore_patterns("dist", ".texel"))
        manifest = book / "texel.toml"
        text = manifest.read_text(encoding="utf-8")
        assert 'sources = ["references.bib"]' in text
        manifest.write_text(
            text.replace(
                'sources = ["references.bib"]',
                f'sources = ["references.bib"]\nstyle = "{style}"',
                1,
            ),
            encoding="utf-8",
        )
        for cmd in (
            ["check", "--project", book],
            ["build", "--project", book, "--output", "out", "--no-cache"],
        ):
            result = subprocess.run([BIN, *cmd], capture_output=True, timeout=30)
            assert result.returncode == 0, (style, cmd[0], result.returncode, result.stderr[-300:])
        refs_html = (book / "out" / "references.html").read_text(encoding="utf-8")
        assert 'data-bib-key="rudin1976"' in refs_html
        rendered_refs[style] = refs_html
    assert rendered_refs["apa"] != rendered_refs["gb-t-7714-2015-numeric"]
    assert rendered_refs["ieee"] != rendered_refs["gb-t-7714-2015-numeric"]
