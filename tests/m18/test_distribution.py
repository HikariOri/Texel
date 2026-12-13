"""Check the actual release layout and build outside the source checkout."""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tomllib
import zipfile

from scripts import package

ROOT = Path(__file__).resolve().parents[2]


def check_archive(archive: Path, dest: Path):
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    assert Path(f"{archive}.sha256").read_text().strip() == f"{digest}  {archive.name}"
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as bundle:
            bundle.extractall(dest)
    else:
        with tarfile.open(archive) as bundle:
            bundle.extractall(dest, filter="data")
    root, = dest.iterdir()
    for name in (
        "LICENSE", "package.json", "pnpm-lock.yaml", "workers/math/render_math.mjs",
        "workers/python/requirements.lock", "workers/python/texel_worker/__main__.py",
    ):
        assert (root / name).is_file(), name
        assert (root / name).read_bytes() == (ROOT / name).read_bytes()
    assert not any(p.name in {"dist", ".texel", "node_modules", "__pycache__"} for p in root.rglob("*"))
    inventory = (root / "THIRD-PARTY-LICENSES.md").read_text(encoding="utf-8")
    locked = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    for dep in locked["package"]:
        if "source" in dep or dep["name"] == "citationberg":
            assert f'| {dep["name"]} | {dep["version"]} |' in inventory
    assert str(ROOT) not in inventory and ROOT.as_posix() not in inventory
    for link in re.findall(r"\]\((licenses/[^)]+)\)", inventory):
        assert (root / link).is_file(), link
    for source, name in (
        ("vendor/citationberg/LICENSE-MIT", "citationberg-0.7.0/LICENSE-MIT"),
        ("vendor/citationberg/LICENSE-APACHE", "citationberg-0.7.0/LICENSE-APACHE"),
        ("vendor/citationberg/NOTICE", "citationberg-0.7.0/NOTICE"),
        ("vendor/citationberg/TEXEL-PATCH.md", "citationberg-0.7.0/TEXEL-PATCH.md"),
        ("crates/render-html/assets/HAYAGRIVA-NOTICE", "hayagriva-0.10.1/NOTICE"),
        ("crates/render-html/assets/cytoscape/LICENSE", "cytoscape/LICENSE"),
    ):
        assert (root / "licenses" / name).read_text(encoding="utf-8") == (ROOT / source).read_text(encoding="utf-8")
    return root


def test_release_archive(tmp_path):
    binary = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / package.EXE))
    archive = package.build_archive(binary, tmp_path, package.default_target())
    root = check_archive(archive, tmp_path / "unpacked")
    again = package.build_archive(binary, tmp_path / "repeat", package.default_target())
    assert archive.read_bytes() == again.read_bytes()
    # Move the CLI away from both sets of workers before reading saved outputs.
    standalone = tmp_path / package.EXE
    shutil.copy2(root / "bin" / package.EXE, standalone)
    project = tmp_path / "book"
    shutil.copytree(root / "examples/textbook", project)
    env = dict(os.environ, PATH="", TEXEL_NODE_BIN="missing-node")
    for key in ("TEXEL_WORKER_DIR", "TEXEL_MATH_WORKER", "PYTHONPATH"):
        env.pop(key, None)
    subprocess.run([standalone, "build"], cwd=project, env=env, check=True, timeout=60)
    out = project / "dist/html"
    assert "0.841471 0.841471" in (out / "chapters/ch-integral.html").read_text(encoding="utf-8")
    assert 'data-bib-key="rudin1976"' in (out / "references.html").read_text(encoding="utf-8")
    for path in ("cytoscape/LICENSE", "cytoscape/cytoscape.min.js", "HAYAGRIVA-NOTICE"):
        assert (out / "assets" / path).read_bytes() == (ROOT / "crates/render-html/assets" / path).read_bytes()
