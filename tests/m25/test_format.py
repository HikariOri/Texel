"""Exercise the real formatter, including byte-preserving writeback."""
import os
from pathlib import Path
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
BIN = Path(os.environ.get("TEXEL_BIN", ROOT / "target/debug" / ("texel.exe" if os.name == "nt" else "texel"))).resolve()


def run(root, *args, code=0):
    p = subprocess.run([BIN, "format", *args, "--project", root], capture_output=True, timeout=15)
    assert p.returncode == code, (p.stdout, p.stderr)
    return p.stdout


def test_roundtrip(tmp_path):
    path = tmp_path / "one.md"
    original = """# Python入门

用Python取3次，读取10MB，比例20%，转过90°。豆瓣FM。

若$x+y$成立，见@ref(eq-demo)。保留 `示例ABC`、[链接](https://example.org/中文ABC)。

::: theorem {#thm-demo title="第1定理"}
运行Rust程序。
:::

$$
x+y
$$ {#eq-demo}

```text
用Python取3次 @ref(eq-ghost)
```

> 引文ABC

保留 https://example.org/地址ABC

- 中文API接口  \n  第2行""".replace("\n", "\r\n")
    expected = (original.replace("用Python取3次，读取10MB，比例20%，转过90°", "用 Python 取 3 次，读取 10 MB，比例 20%，转过 90°")
                .replace("若$x+y$成立，见@", "若 $x+y$ 成立，见 @")
                .replace("运行Rust程序", "运行 Rust 程序")
                .replace("中文API接口", "中文 API 接口").replace("第2行", "第 2 行"))
    path.write_bytes(original.encode())
    assert run(tmp_path, "one.md") == expected.encode()
    run(tmp_path, "one.md", "--check", code=1)
    assert path.read_bytes() == original.encode()
    run(tmp_path, "one.md", "--write")
    assert path.read_bytes() == expected.encode()
    run(tmp_path, "one.md", "--check")
    run(tmp_path, "one.md", "--write")
    assert path.read_bytes() == expected.encode()


@pytest.mark.parametrize("name", ["../escape.md", "book.ipynb", "bad.md"])
def test_refuses_unsafe_or_invalid(tmp_path, name):
    root = tmp_path / "project"
    root.mkdir()
    path = root / name
    content = "中文API\n\n$bad" if name == "bad.md" else "中文API"
    path.write_bytes(content.encode())
    run(root, name, "--write", code=1 if name == "bad.md" else 2)
    assert path.read_bytes() == content.encode()


def test_custom_environment_and_protected_regions(tmp_path):
    (tmp_path / "texel.toml").write_text('[environments.technique]\ntitle="方法"\n', encoding="utf-8")
    text = '''::: technique {#tech-demo title="第1种"}
在Linux下测试。
:::

<span title="test 中文ABC">保留ABC</span>

路径 ./文件A/图B.png

见 @ref(eq-demo, text="示例A")。

| 示例 | 公式 |
| --- | --- |
| 运行ABC | $a+b$ |
'''
    path = tmp_path / "sample.md"
    path.write_bytes(text.encode())
    assert run(tmp_path, path.name) == text.replace("在Linux下", "在 Linux 下").replace("运行ABC", "运行 ABC").encode()
    run(tmp_path, path.name, "--check", "--write", code=2)
    assert path.read_bytes() == text.encode()


def test_real_book_is_stable_after_format(tmp_path):
    import shutil

    root = shutil.copytree(ROOT / "examples/textbook", tmp_path / "book",
                           ignore=shutil.ignore_patterns("dist", ".texel"))
    name = "algebra/linear/matrices.md"
    file = root / name
    file.write_bytes(file.read_bytes() + "\n用Python验证 @eq-det。\n".encode())

    def build():
        p = subprocess.run([BIN, "build", "--project", root], capture_output=True, timeout=60)
        assert p.returncode == 0, p.stderr
        return (root / "dist/html/chapters/ch-linear.html").read_text(encoding="utf-8")

    before = build()
    run(root, name, "--write")
    run(root, name, "--check")
    after = build()
    assert "用 Python 验证" in after
    for marker in ('id="eq-det"', 'data-target="eq-det"', 'class="tx-equation-number"'):
        assert before.count(marker) == after.count(marker) > 0
