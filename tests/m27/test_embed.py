"""Local videos through the actual CLI."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()


@pytest.fixture
def book(tmp_path):
    return shutil.copytree(Path(__file__).parent / "fixture", tmp_path / "book",
                           ignore=shutil.ignore_patterns("dist", ".texel"))


def run(book, command="build", code=0):
    p = subprocess.run([BIN, command, "--json"], cwd=book, capture_output=True, timeout=30)
    assert p.returncode == code, p.stdout
    return json.loads(p.stdout)["diagnostics"]


@pytest.mark.parametrize("ext", ["mp4", "webm"])
def test_content_assets(book, ext):
    source = book / "notes/wave.md"
    source.write_text(source.read_text(encoding="utf-8").replace(".webm", "." + ext), encoding="utf-8")
    assert run(book, "check") == []
    assert not (book / "dist").exists()
    assert run(book) == []
    out = book / "dist/html"
    page = (out / "chapters/ch-wave.html").read_text(encoding="utf-8")
    for name in ("wave." + ext, "cover.png"):
        data = (book / name).read_bytes()
        asset = hashlib.sha256(data).hexdigest() + Path(name).suffix
        assert (out / "assets" / asset).read_bytes() == data
        assert "../assets/" + asset in page
    assert '<video controls' in page and 'autoplay' not in page
    assert 'aria-label="正弦行波"' in page and 'max-width:80%' in page
    assert 'data-target="fig-wave"' in page and '图 1.1' in page
    before = (out / "manifest.json").read_bytes()
    run(book)
    assert (out / "manifest.json").read_bytes() == before
    (book / "cover.png").unlink()
    assert any(d["code"] == "E0702" for d in run(book, code=1))
    assert (out / "manifest.json").read_bytes() == before


@pytest.mark.parametrize("old,new,code", [
    ("../wave.webm", "../missing.mp4", "E0702"),
    ("../wave.webm", "../../outside.webm", "E0702"),
    ("../wave.webm", "https://example.org/demo.mp4", "E0702"),
    ("../wave.webm", "../cover.png", "E0702"),
    ("../wave.webm", "../broken.mp4", "E0702"),
    ("../cover.png", "../wave.webm", "E0702"),
    ("80%", "101%", "E0701"),
    ('type="video"', 'type="iframe"', "E0103"),
    ('src="../wave.webm"', '', "E0103"),
    ('width="80%"', 'autoplay=true', "E0103"),
    ("}\n:::", "}\ntext\n:::", "E0103"),
])
def test_reject(book, old, new, code):
    (book / "broken.mp4").write_bytes(b"<script>alert(1)</script>")
    source = book / "notes/wave.md"
    text = source.read_text(encoding="utf-8")
    source.write_text(text.replace(old, new), encoding="utf-8")
    errors = run(book, "check", 1)
    assert any(d["code"] == code and d["primary"]["source"] == "notes/wave.md" for d in errors)
    assert not (book / "dist").exists()


def test_repeated_video_and_unnumbered_title(book):
    source = book / "notes/wave.md"
    with source.open("a", encoding="utf-8") as f:
        f.write('\n\n::: embed {type="video" src="../wave.webm" title="同一资源" numbered=false}\n:::\n')
    assert run(book) == []
    out = book / "dist/html"
    assert len(list((out / "assets").glob("*.webm"))) == 1
    html = (out / "chapters/ch-wave.html").read_text(encoding="utf-8")
    assert html.count("<video controls") == 2 and html.count(' poster="') == 1
    assert '图 1.2' not in html and '同一资源' in html


@pytest.mark.parametrize("ext", ["mp4", "webm"])
def test_serve_range(book, ext):
    import urllib.error
    import urllib.request

    source = book / "notes/wave.md"
    source.write_text(source.read_text(encoding="utf-8").replace(".webm", "." + ext), encoding="utf-8")
    process = subprocess.Popen([BIN, "serve", "--port", "0", "--json"], cwd=book,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        url = json.loads(process.stdout.readline())["url"]
        data = (book / ("wave." + ext)).read_bytes()
        asset = url + "assets/" + hashlib.sha256(data).hexdigest() + "." + ext
        for header, start, end in [("0-31", 0, 32), ("-16", len(data)-16, len(data)), ("100-", 100, len(data))]:
            req = urllib.request.Request(asset, headers={"Range": "bytes=" + header})
            with urllib.request.urlopen(req, timeout=5) as response:
                assert response.status == 206
                assert response.headers["Content-Type"] == "video/" + ext
                assert response.headers["Content-Range"] == f"bytes {start}-{end-1}/{len(data)}"
                assert response.read() == data[start:end]
        with pytest.raises(urllib.error.HTTPError) as exc:
            urllib.request.urlopen(urllib.request.Request(asset, headers={"Range": "bytes=999999-"}), timeout=5)
        assert exc.value.code == 416
    finally:
        process.terminate()
        process.wait(timeout=5)
