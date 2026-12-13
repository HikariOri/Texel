"""Cross-locale contracts for the shipped CLI. Reuse one project and its caches."""
import json
import os
from pathlib import Path
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()
LANGS = ("zh-Hant-TW", "en_GB.UTF-8", "ja_JP.UTF-8")
CONFIG = "schema_version=2\r\n[project]\r\nkind='book'\r\ntitle='数学'\r\nlanguage='zh-CN'\r\n"


@pytest.fixture
def book(tmp_path):
    (tmp_path / "texel.toml").write_bytes(CONFIG.encode())
    (tmp_path / "book.toml").write_bytes(
        "schema_version=2\r\n[book]\r\nid='math'\r\ntitle='数学'\r\n[[chapters]]\r\nid='ch-one'\r\ntitle='極限'\r\nsource='one.md'\r\n".encode())
    (tmp_path / "one.md").write_bytes("# 極限\r\n".encode())
    return tmp_path


def run(root, *args, code=1, **locale):
    env = os.environ.copy()
    for name in ("LC_ALL", "LC_MESSAGES", "LANG"):
        env.pop(name, None)
    p = subprocess.run([BIN, *args], cwd=root, env={**env, **locale}, encoding="utf-8",
                       capture_output=True, timeout=20)
    assert p.returncode == code, (p.stdout, p.stderr)
    return p


def compare(root, code, *args):
    messages = []
    hints = []
    baseline = None
    for lang in LANGS:
        data = json.loads(run(root, *args, "--json", code=code, LC_ALL=lang).stdout)
        stderr = run(root, *args, code=code, LC_ALL=lang).stderr
        assert data["diagnostics"]
        for d in data["diagnostics"]:
            message = d.pop("message")
            assert message in stderr
            messages.append(message)
            if hint := d.pop("hint", None):
                assert hint in stderr
                hints.append(hint)
        if baseline is None:
            baseline = data["diagnostics"]
        assert baseline == data["diagnostics"]
    assert len(set(messages)) == len(messages)
    assert len(set(hints)) == len(hints)
    return messages, hints


def test_title_and_related_location(book):
    (book / "one.md").write_bytes("\r\n# 导数\r\n".encode())
    _, hints = compare(book, 1, "check")
    assert len(hints) == 3 and all("極限" in h and "导数" in h and "H1" in h for h in hints)


def test_unknown_field(book):
    (book / "texel.toml").write_bytes((CONFIG + "[math]\r\nrendrer='private-value'\r\n").encode())
    messages, hints = compare(book, 2, "build")
    assert all("rendrer" in m and "private-value" not in m for m in messages)
    assert len(hints) == 3 and all("renderer" in h for h in hints)


@pytest.mark.parametrize("body", ["$bad", "@ref(thm-missing)", "::: unknown\n:::"])
def test_cached_source_errors(book, body):
    (book / "one.md").write_bytes(("# 極限\n\n" + body + "\n").encode())
    compare(book, 1, "build")


def test_warning_and_missing_target_suggestion(book):
    source = "# 極限\n\n::: theorem {#fig-sample}\nproof\n:::\n"
    (book / "one.md").write_bytes(source.encode())
    messages, _ = compare(book, 0, "check")
    assert all("fig-sample" in msg for msg in messages)
    (book / "one.md").write_bytes((source + "\n@ref(fig-sampl)\n").encode())
    _, hints = compare(book, 1, "check")
    assert len(hints) == 3 and all("fig-sample" in hint for hint in hints)


def test_invalid_cli_option(book):
    messages, _ = compare(book, 2, "graph", "--depth", "4")
    assert all("--depth" in msg for msg in messages)


def test_nested_path_error(book):
    config = CONFIG + "output='../outside'\r\n"
    (book / "texel.toml").write_bytes(config.encode())
    zh, en, ja = compare(book, 2, "check")[0]
    assert "路径" in zh and "Paths" in en and "パス" in ja


def test_precedence_and_fallback(book):
    (book / "texel.toml").write_bytes(b"bad = [")

    def error(**locale):
        return json.loads(run(book, "check", "--json", code=2, **locale).stdout)["diagnostics"][0]["message"]

    zh, en, ja = [error(LANG=lang) for lang in LANGS]
    assert "无效" in zh and "invalid" in en.lower() and "無効" in ja
    assert error(LC_ALL="JA-jp", LC_MESSAGES="zh", LANG="en") == ja
    assert error(LC_ALL=" ", LC_MESSAGES="zh_CN", LANG="ja") == zh
    for unsupported in ["fr_CA", "C.UTF-8", "POSIX", "jargon", "zho"]:
        assert error(LC_ALL=unsupported, LANG="ja") == en


def test_reader_language_and_output_are_independent(book):
    snapshots = []
    for lang in LANGS:
        run(book, "build", code=0, LC_ALL=lang)
        output = book / "dist/html"
        snapshots.append({p.relative_to(output): p.read_bytes() for p in output.rglob("*") if p.is_file()})
    assert snapshots[0] and snapshots[0] == snapshots[1] == snapshots[2]
