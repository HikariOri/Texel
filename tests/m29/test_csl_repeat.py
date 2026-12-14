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
