"""Build a self-contained Texel release package.

Usage: python scripts/package.py [--target NAME] [--skip-build]

Produces dist/texel-<version>-<target>.(zip|tar.gz) plus a .sha256 file. The
archive contains the `texel` binary, worker scripts, examples, the manual in
three languages and licenses. Users supply Python or Node dependencies when
executing notebooks or precompiling math.
"""
from __future__ import annotations

import argparse
import hashlib
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXE = "texel.exe" if sys.platform == "win32" else "texel"


def version() -> str:
    text = (ROOT / "crates/cli/Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'^version\s*=\s*"([^"]+)"', text, re.M).group(1)


def default_target() -> str:
    system = {"win32": "windows", "darwin": "macos"}.get(sys.platform, "linux")
    machine = platform.machine().lower().replace("amd64", "x86_64").replace("arm64", "aarch64")
    return f"{system}-{machine}"


def copy_tree(src: Path, dst: Path) -> None:
    ignore = shutil.ignore_patterns("__pycache__", "*.pyc", "dist", ".texel", "node_modules")
    shutil.copytree(src, dst, ignore=ignore)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--target", default=default_target())
    ap.add_argument("--skip-build", action="store_true")
    args = ap.parse_args()

    if not args.skip_build:
        subprocess.run(["cargo", "build", "--release", "--locked", "--bin", "texel"], cwd=ROOT, check=True)
    binary = ROOT / "target/release" / EXE
    if not binary.is_file():
        print(f"missing {binary}", file=sys.stderr)
        return 1

    name = f"texel-{version()}-{args.target}"
    dist = ROOT / "dist"
    stage = dist / name
    if stage.exists():
        shutil.rmtree(stage)
    (stage / "bin").mkdir(parents=True)
    shutil.copy2(binary, stage / "bin" / EXE)
    copy_tree(ROOT / "workers/python/texel_worker", stage / "workers/python/texel_worker")
    shutil.copy2(ROOT / "workers/python/requirements.in", stage / "workers/python/requirements.in")
    (stage / "workers/math").mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "workers/math/render_math.mjs", stage / "workers/math/render_math.mjs")
    copy_tree(ROOT / "examples", stage / "examples")
    copy_tree(ROOT / "docs/manual", stage / "docs/manual")
    (stage / "docs/assets").mkdir(parents=True)
    shutil.copy2(ROOT / "docs/assets/texel-logo.svg", stage / "docs/assets/texel-logo.svg")
    for f in ("README.md", "README.zh-CN.md", "README.ja.md", "LICENSE"):
        shutil.copy2(ROOT / f, stage / f)
    shutil.copy2(ROOT / "docs/milestones/m0/LICENSES.md", stage / "THIRD-PARTY-LICENSES.md")

    if args.target.startswith("windows"):
        archive = dist / f"{name}.zip"
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as z:
            for p in sorted(stage.rglob("*")):
                z.write(p, p.relative_to(dist).as_posix())
    else:
        archive = dist / f"{name}.tar.gz"
        with tarfile.open(archive, "w:gz") as t:
            t.add(stage, arcname=name)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    (dist / f"{archive.name}.sha256").write_text(f"{digest}  {archive.name}\n", encoding="utf-8")
    shutil.rmtree(stage)
    print(archive)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
