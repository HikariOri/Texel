"""Build a Texel release archive from the offline Cargo workspace.

Usage: python scripts/package.py [--target NAME] [--skip-build]

Produces dist/texel-<version>-<target>.(zip|tar.gz) plus a .sha256 file. The
archive contains the `texel` binary, worker scripts, examples, the manual in
three languages and licenses. Users supply Python or Node dependencies when
executing notebooks or precompiling math. Even --skip-build needs the locked
Cargo sources for license collection.
"""
from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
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


def copy_licenses(stage: Path) -> None:
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--offline"], cwd=ROOT,
    ))
    licenses = stage / "licenses"
    assets = ROOT / "crates/render-html/assets/cytoscape"
    (licenses / "cytoscape").mkdir(parents=True)
    for name in ("LICENSE", "NOTICE.md"):
        shutil.copyfile(assets / name, licenses / "cytoscape" / name)
    lines = [
        "# Third-party components", "",
        "Cytoscape.js is embedded under [MIT](licenses/cytoscape/LICENSE). "
        "See the [asset notice](licenses/cytoscape/NOTICE.md).",
        "Hayagriva's bundled CSL styles and locales are CC BY-SA 3.0. See its NOTICE below.",
        "Python and Node dependencies are supplied separately. See workers/python/requirements.lock "
        "and pnpm-lock.yaml.", "",
        "## Locked Rust dependencies", "",
        "Includes development and platform-specific packages. Links point to license files "
        "and notices shipped at each package root.", "",
        "| Package | Version | Declared license | Files |", "|---|---|---|---|",
    ]
    members = set(metadata["workspace_members"])
    for pkg in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if pkg["id"] in members:
            continue
        name, version = pkg["name"], pkg["version"]
        if not pkg["license"]:
            raise ValueError(f"Review missing license declaration for {name} {version}")
        source = Path(pkg["manifest_path"]).parent
        links = []
        for file in sorted(source.iterdir(), key=lambda p: p.name):
            if not file.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "UNLICENSE", "TEXEL-PATCH")):
                continue
            if file.is_symlink() or not file.is_file():
                continue
            dest = licenses / f"{name}-{version}" / file.name
            dest.parent.mkdir(exist_ok=True)
            shutil.copyfile(file, dest)
            links.append(f"[{file.name}]({dest.relative_to(stage).as_posix()})")
        files = " ".join(links) or "No license file at package root"
        lines.append(f'| {name} | {version} | {pkg["license"]} | {files} |')
    (stage / "THIRD-PARTY-LICENSES.md").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


def stage_files(binary: Path, stage: Path) -> None:
    (stage / "bin").mkdir(parents=True)
    shutil.copy2(binary, stage / "bin" / EXE)
    copy_tree(ROOT / "workers/python/texel_worker", stage / "workers/python/texel_worker")
    shutil.copy2(ROOT / "workers/python/requirements.in", stage / "workers/python/requirements.in")
    shutil.copy2(ROOT / "workers/python/requirements.lock", stage / "workers/python/requirements.lock")
    (stage / "workers/math").mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "workers/math/render_math.mjs", stage / "workers/math/render_math.mjs")
    copy_tree(ROOT / "examples", stage / "examples")
    copy_tree(ROOT / "docs/manual", stage / "docs/manual")
    (stage / "docs/assets").mkdir(parents=True)
    shutil.copy2(ROOT / "docs/assets/texel-logo.svg", stage / "docs/assets/texel-logo.svg")
    for f in ("README.md", "README.zh-CN.md", "README.ja.md", "LICENSE", "package.json", "pnpm-lock.yaml"):
        shutil.copy2(ROOT / f, stage / f)
    copy_licenses(stage)


def build_archive(binary: Path, dist: Path, target: str) -> Path:
    if not re.fullmatch(r"[a-zA-Z0-9_.-]+", target):
        raise ValueError("Invalid release target")
    name = f"texel-{version()}-{target}"
    dist.mkdir(parents=True, exist_ok=True)
    windows = target.startswith("windows")
    archive = dist / (name + (".zip" if windows else ".tar.gz"))
    with tempfile.TemporaryDirectory(dir=dist) as tmp:
        stage = Path(tmp) / name
        stage_files(binary, stage)
        files = sorted(p for p in stage.rglob("*") if p.is_file())
        # Archive only regular files. Omit checkout timestamps, uid and host names.
        if windows:
            with zipfile.ZipFile(archive, "w") as z:
                for path in files:
                    info = zipfile.ZipInfo(path.relative_to(tmp).as_posix())
                    z.writestr(info, path.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
        else:
            with gzip.GzipFile(archive, "wb", mtime=0) as stream, tarfile.open(fileobj=stream, mode="w") as t:
                for path in files:
                    info = tarfile.TarInfo(path.relative_to(tmp).as_posix())
                    info.mode = 0o755 if path == stage / "bin" / EXE else 0o644
                    info.size = path.stat().st_size
                    with path.open("rb") as src:
                        t.addfile(info, src)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    (dist / f"{archive.name}.sha256").write_text(f"{digest}  {archive.name}\n", encoding="utf-8", newline="\n")
    return archive


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--target", default=default_target())
    ap.add_argument("--skip-build", action="store_true")
    args = ap.parse_args()
    if not args.skip_build:
        subprocess.run(["cargo", "build", "--release", "--locked", "--offline", "--bin", "texel"], cwd=ROOT, check=True)
    binary = ROOT / "target/release" / EXE
    if not binary.is_file():
        print("Missing release binary", file=sys.stderr)
        return 1
    print(build_archive(binary, ROOT / "dist", args.target).relative_to(ROOT))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
