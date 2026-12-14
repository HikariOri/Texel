"""Compile the real graph fixture twice; inspect publishing and deterministic data."""
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel")))


def test_native_graph_build(tmp_path):
    project = tmp_path / "graph"
    shutil.copytree(Path(__file__).parent / "fixture", project,
                    ignore=shutil.ignore_patterns("dist", ".texel"))
    source = {p.name: p.read_bytes() for p in (project / "notes").glob("*.md")}
    subprocess.run([BIN, "build", "--project", project], check=True, capture_output=True)
    out = project / "dist/html"
    graph = json.loads((out / "graph.json").read_text(encoding="utf-8"))
    assert len(graph["nodes"]) == 310
    assert len([e for e in graph["edges"] if e["kind"] == "depends_on"]) == 320
    page = (out / "graph.html").read_text(encoding="utf-8")
    assert 'src="assets/graph-canvas.js"' in page
    assert "cytoscape" not in page.lower()
    assert not (out / "assets/cytoscape").exists()
    assert (out / "assets/graph-canvas.js").read_bytes() == (ROOT / "crates/render-html/assets/graph-canvas.js").read_bytes()
    first = {p.relative_to(out): p.read_bytes() for p in out.rglob("*") if p.is_file()}
    # Force a full rebuild rather than accepting an unchanged incremental output.
    shutil.rmtree(project / ".texel")
    subprocess.run([BIN, "build", "--project", project], check=True, capture_output=True)
    assert first == {p.relative_to(out): p.read_bytes() for p in out.rglob("*") if p.is_file()}
    assert {p.name: p.read_bytes() for p in (project / "notes").glob("*.md")} == source
