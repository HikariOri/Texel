"""M4 real-binary & real-ipykernel acceptance tests: T13-T17 and examples/ end-to-end."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

import psutil

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel")))
WORKER_DIR = ROOT / "workers/python"

PNG_B64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jRZkAAAAASUVORK5CYII="


def setup_local_kernel(base: Path) -> tuple[dict[str, str], str]:
    """Bind a local kernelspec to the current test Python (same pattern as ADR 0003)."""
    kdir = base / ".test-jupyter/kernels/mbtest"
    kdir.mkdir(parents=True, exist_ok=True)
    (kdir / "kernel.json").write_text(json.dumps({
        "argv": [sys.executable, "-m", "ipykernel_launcher", "-f", "{connection_file}"],
        "display_name": "Texel Test Python",
        "language": "python",
    }), encoding="utf-8")
    env = {
        **os.environ,
        "JUPYTER_PATH": str(base / ".test-jupyter"),
        "JUPYTER_RUNTIME_DIR": str(base / ".test-runtime"),
        "TEXEL_WORKER_DIR": str(WORKER_DIR),
        "PYTHONIOENCODING": "utf-8",
    }
    return env, "mbtest"


def run(env: dict[str, str], *args):
    return subprocess.run(
        [str(BIN), *map(str, args)],
        capture_output=True,
        text=True,
        encoding="utf-8",
        env=env,
    )


def make_ipynb(cells: list[dict]) -> str:
    return json.dumps({
        "nbformat": 4,
        "nbformat_minor": 5,
        "metadata": {},
        "cells": cells,
    }, ensure_ascii=False, indent=2) + "\n"


def code_cell(cid: str, source: str, outputs: list[dict] | None = None) -> dict:
    return {
        "cell_type": "code",
        "id": cid,
        "metadata": {},
        "execution_count": None,
        "source": source,
        "outputs": outputs or [],
    }


def md_cell(cid: str, source: str) -> dict:
    return {
        "cell_type": "markdown",
        "id": cid,
        "metadata": {},
        "source": source,
    }


def write_project(base: Path, kernel_name: str, nb_text: str, *, total_timeout: int = 45, cell_timeout: int = 20):
    py = sys.executable.replace("\\", "\\\\")
    (base / "texel.toml").write_text(
        f'schema_version = 1\n[project]\ntitle = "Notebook 测试"\nlanguage = "zh-CN"\noutput = "dist/html"\n'
        f'[math]\nrenderer = "katex"\nstrict = true\n'
        f'[notebook]\npython = "{py}"\nkernel_name = "{kernel_name}"\ntimeout_sec = {cell_timeout}\ntotal_timeout_sec = {total_timeout}\n'
        f'[theme]\nname = "default"\n',
        encoding="utf-8",
    )
    (base / "book.toml").write_text(
        'schema_version = 1\n[[parts]]\nid = "part-main"\ntitle = "正文"\n'
        '[[parts.chapters]]\nid = "ch-nb"\ntitle = "实验"\n'
        '[[parts.chapters.sections]]\nid = "sec-nb"\ntitle = "计算"\nsource = "notes/calc.ipynb"\n',
        encoding="utf-8",
    )
    (base / "notes").mkdir(parents=True, exist_ok=True)
    (base / "notes/calc.ipynb").write_text(nb_text, encoding="utf-8")


def snapshot_tree(root: Path) -> dict[str, bytes]:
    return {p.relative_to(root).as_posix(): p.read_bytes() for p in sorted(root.rglob("*")) if p.is_file()}


def test_v2_notebook_in_chapter(tmp_path):
    env, kernel = setup_local_kernel(tmp_path)
    write_project(tmp_path, kernel, make_ipynb([
        md_cell("intro", "### 乘法\n"),
        code_cell("calc", "print(6 * 7)\n"),
    ]))
    for name, marker, header in [
        ("texel.toml", "[project]", '[project]\nkind = "book"'),
        ("book.toml", "[[parts]]", '[book]\nid = "math"\ntitle = "数学"\n[[parts]]'),
    ]:
        path = tmp_path / name
        text = path.read_text(encoding="utf-8").replace("schema_version = 1", "schema_version = 2")
        path.write_text(text.replace(marker, header), encoding="utf-8")

    source = tmp_path / "notes/calc.ipynb"
    before = source.read_bytes()
    untrusted = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert untrusted.returncode == 1 and "E0501" in untrusted.stdout, untrusted.stdout
    assert run(env, "trust", "notes/calc.ipynb", "--project", tmp_path).returncode == 0
    result = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert result.returncode == 0, result.stdout + result.stderr
    output = tmp_path / "dist/html"
    html = (output / "chapters/ch-nb.html").read_text(encoding="utf-8")
    assert 'id="sec-nb"' in html and "计算" in html and "乘法" in html
    assert ">42\n<" in html or ">42<" in html
    assert not (output / "pages/sec-nb.html").exists()
    assert source.read_bytes() == before

    source.write_text(make_ipynb([md_cell("bad", "说明\n\n## 重复节标题\n")]), encoding="utf-8")
    failed = run(env, "check", "--project", tmp_path, "--json")
    err = json.loads(failed.stdout)["diagnostics"][0]
    assert err["code"] == "E0105" and err["primary"]["cell"] == "bad"
    assert err["position"]["line"] == 3


def test_t13_shared_state_trust_gate_readonly_and_cache(tmp_path):
    env, kernel = setup_local_kernel(tmp_path)
    nb_path = tmp_path / "notes/calc.ipynb"
    nb = make_ipynb([
        md_cell("m1", "# 计算\n"),
        code_cell("c1", "x = 2\n"),
        code_cell("c2", "print(x + 1)\n"),
    ])
    write_project(tmp_path, kernel, nb)
    original_bytes = nb_path.read_bytes()

    # Untrusted --execute must fail with E0501 and not execute.
    untrusted = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert untrusted.returncode == 1
    assert "E0501" in [d["code"] for d in json.loads(untrusted.stdout)["diagnostics"]]
    assert not (tmp_path / "dist").exists()

    # Trust the notebook, then execute with real kernel -> output 3.
    tr = run(env, "trust", "notes/calc.ipynb", "--project", tmp_path, "--json")
    assert tr.returncode == 0, tr.stdout + tr.stderr
    built = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert built.returncode == 0, built.stdout + built.stderr
    html = (tmp_path / "dist/html/pages/sec-nb.html").read_text(encoding="utf-8")
    assert ">3\n<" in html or ">3<" in html
    assert nb_path.read_bytes() == original_bytes
    assert list((tmp_path / ".texel/cache").glob("nb-*.json"))

    # Second build --execute hits cache and produces byte-identical output.
    before = snapshot_tree(tmp_path / "dist/html")
    built2 = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert built2.returncode == 0, built2.stdout + built2.stderr
    assert snapshot_tree(tmp_path / "dist/html") == before

    # Editing code invalidates trust -> E0501 again.
    nb_path.write_text(make_ipynb([
        md_cell("m1", "# 计算\n"),
        code_cell("c1", "x = 5\n"),
        code_cell("c2", "print(x + 1)\n"),
    ]), encoding="utf-8")
    after_edit = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert after_edit.returncode == 1
    assert "E0501" in [d["code"] for d in json.loads(after_edit.stdout)["diagnostics"]]


def test_t14_echo_output_eval_directives(tmp_path):
    env, kernel = setup_local_kernel(tmp_path)
    c1 = code_cell("c1", "#| echo: false\nsecret_code_token = 42\nprint('visible-output')\n")
    # metadata.texel sets echo=true, but #| echo: false must take precedence.
    c1["metadata"]["texel"] = {"echo": True}
    nb = make_ipynb([
        md_cell("m1", "# 计算\n"),
        c1,
        code_cell(
            "c2",
            "#| output: false\n"
            "from IPython.display import display, Markdown\n"
            "display(Markdown('::: theorem {#thm-hidden}\\n隐藏定理\\n:::'))\n",
        ),
        code_cell(
            "c3",
            "#| eval: false\n"
            "not_executed = 999\n"
            "raise RuntimeError('eval-false-boom')\n",
        ),
        code_cell(
            "c4",
            "#| echo: false\n"
            "#| warning: false\n"
            "import sys\n"
            "print('hidden-stderr-msg', file=sys.stderr)\n"
            "print('stdout-still-shown')\n",
        ),
    ])
    write_project(tmp_path, kernel, nb)
    assert run(env, "trust", "notes/calc.ipynb", "--project", tmp_path).returncode == 0
    res = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    html = (tmp_path / "dist/html/pages/sec-nb.html").read_text(encoding="utf-8")
    plain_text = re.sub(r"<[^>]+>", "", html)
    assert "secret_code_token" not in html
    assert "visible-output" in html
    assert "not_executed = 999" in plain_text
    assert "hidden-stderr-msg" not in html
    assert "stdout-still-shown" in html
    symbols = json.loads((tmp_path / "dist/html/symbols.json").read_text(encoding="utf-8"))
    assert "thm-hidden" not in symbols


def test_t15_timeout_and_cell_error_kill_process_tree_and_preserve_dist(tmp_path):
    env, kernel = setup_local_kernel(tmp_path)
    # First build a valid output so we can verify preservation on failure.
    write_project(tmp_path, kernel, make_ipynb([md_cell("m1", "# 计算\n\n初始内容。\n")]))
    assert run(env, "build", "--project", tmp_path).returncode == 0
    before = snapshot_tree(tmp_path / "dist/html")

    # Replace with a hanging cell that spawns a child Python process.
    hang_code = (
        "import os, subprocess, sys, json, time\n"
        "child = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(120)'])\n"
        "open('pids.json', 'w').write(json.dumps([os.getpid(), child.pid]))\n"
        "time.sleep(120)\n"
    )
    write_project(
        tmp_path,
        kernel,
        make_ipynb([md_cell("m1", "# 计算\n"), code_cell("c1", hang_code)]),
        total_timeout=12,
        cell_timeout=120,
    )
    assert run(env, "trust", "notes/calc.ipynb", "--project", tmp_path).returncode == 0
    started = time.monotonic()
    timed_out = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert time.monotonic() - started < 28
    assert timed_out.returncode == 1
    assert "E0502" in [d["code"] for d in json.loads(timed_out.stdout)["diagnostics"]]
    assert snapshot_tree(tmp_path / "dist/html") == before

    # Verify both kernel PID and spawned child PID actually exited.
    pids_file = tmp_path / "notes/pids.json"
    assert pids_file.exists(), "kernel never ran; timeout was not actually exercised"
    for pid in json.loads(pids_file.read_text(encoding="utf-8")):
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            try:
                if psutil.Process(pid).status() == psutil.STATUS_ZOMBIE:
                    break
            except psutil.NoSuchProcess:
                break
            time.sleep(0.05)
        else:
            raise AssertionError(f"leaked process pid={pid}")

    # Cell runtime exception -> E0502, previous dist preserved.
    write_project(
        tmp_path,
        kernel,
        make_ipynb([md_cell("m1", "# 计算\n"), code_cell("c1", "raise ValueError('boom')\n")]),
    )
    assert run(env, "trust", "notes/calc.ipynb", "--project", tmp_path).returncode == 0
    crashed = run({**env, "LC_ALL": "ja_JP.UTF-8"}, "build", "--project", tmp_path, "--execute", "--json")
    assert crashed.returncode == 1
    error = next(d for d in json.loads(crashed.stdout)["diagnostics"] if d["code"] == "E0502")
    assert "実行に失敗" in error["message"] and "ValueError: boom" in error["message"]
    assert snapshot_tree(tmp_path / "dist/html") == before


def test_t16_and_t17_mime_markdown_png_svg_html_xss_and_path_traversal(tmp_path):
    env, kernel = setup_local_kernel(tmp_path)
    nb = make_ipynb([
        md_cell("m1", "# 计算\n\n前向引用 @thm-mime 与 @fig-gen。\n"),
        code_cell(
            "c1",
            "from IPython.display import display, Markdown, HTML, SVG\n"
            "display(Markdown('::: theorem {#thm-mime title=\"动态定理\"}\\n由代码生成 $x^2$。\\n:::'))\n"
            "display(HTML('<script>window.__nbXss=1</script><table><thead><tr><th>A</th></tr></thead><tbody><tr><td>1</td></tr></tbody></table>'))\n"
            "display(SVG('<svg xmlns=\"http://www.w3.org/2000/svg\" onload=\"alert(1)\"><script>alert(2)</script><rect width=\"10\" height=\"10\"/></svg>'))\n",
        ),
        code_cell(
            "c2",
            "#| label: fig-gen\n"
            "#| fig-cap: 生成图\n"
            "import base64\n"
            "from IPython.display import display, Image\n"
            f"display(Image(data=base64.b64decode('{PNG_B64}')))\n",
        ),
    ])
    write_project(tmp_path, kernel, nb)
    assert run(env, "trust", "notes/calc.ipynb", "--project", tmp_path).returncode == 0
    res = run(env, "build", "--project", tmp_path, "--execute", "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    out = tmp_path / "dist/html"
    symbols = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    assert symbols["thm-mime"]["number"] == "1.1.1"
    assert symbols["fig-gen"]["number"] == "1.2"

    html = (out / "pages/sec-nb.html").read_text(encoding="utf-8")
    assert "<script>window.__nbXss=1</script>" not in html
    assert "定理 1.1.1" in html
    assert "图 1.2" in html
    assert list((out / "assets").glob("*.png"))
    for svg_file in (out / "assets").glob("*.svg"):
        svg_text = svg_file.read_text(encoding="utf-8")
        assert "<script" not in svg_text.lower()
        assert "onload" not in svg_text.lower()

    # T17 path traversal inside notebook markdown cell -> E0702.
    write_project(tmp_path, kernel, make_ipynb([md_cell("m1", "# 计算\n\n![evil](../../secret.png)\n")]))
    trav = run(env, "check", "--project", tmp_path, "--json")
    assert trav.returncode == 1
    assert "E0702" in [d["code"] for d in json.loads(trav.stdout)["diagnostics"]]


def test_examples_book_compiles_stored_and_executed(tmp_path):
    env, kernel = setup_local_kernel(tmp_path)
    proj = tmp_path / "examples"
    shutil.copytree(ROOT / "tests/fixtures/basic", proj)

    # 1. Default stored-output build (no Python spawned, sources untouched).
    nb_orig = (proj / "notes/integral.ipynb").read_bytes()
    res = run(env, "build", "--project", proj, "--json")
    assert res.returncode == 0, res.stdout + res.stderr
    assert (proj / "notes/integral.ipynb").read_bytes() == nb_orig
    out = proj / "dist/html"
    symbols = json.loads((out / "symbols.json").read_text(encoding="utf-8"))
    assert symbols["def-continuity"]["number"] == "1.1.1"
    assert symbols["thm-ftc"]["number"] == "1.2.1"
    assert symbols["eq-ftc"]["number"] == "1.1"
    limit_html = (out / "pages/sec-limit.html").read_text(encoding="utf-8")
    assert 'href="sec-integral.html#thm-ftc"' in limit_html
    integral_html = (out / "pages/sec-integral.html").read_text(encoding="utf-8")
    assert "print(2 + 1)" not in integral_html
    assert ">3\n<" in integral_html or ">3<" in integral_html
    assert (out / "references.html").exists()

    # 2. Trusted --execute build using local test kernel produces same output 3 and same symbols.
    py = sys.executable.replace("\\", "\\\\")
    cfg = (proj / "texel.toml").read_text(encoding="utf-8")
    (proj / "texel.toml").write_text(
        cfg + f'\n[notebook]\npython = "{py}"\nkernel_name = "{kernel}"\n',
        encoding="utf-8",
    )
    assert run(env, "trust", "notes/integral.ipynb", "--project", proj).returncode == 0
    res_exec = run(env, "build", "--project", proj, "--execute", "--json")
    assert res_exec.returncode == 0, res_exec.stdout + res_exec.stderr
    assert json.loads((out / "symbols.json").read_text(encoding="utf-8")) == symbols
    assert (proj / "notes/integral.ipynb").read_bytes() == nb_orig
