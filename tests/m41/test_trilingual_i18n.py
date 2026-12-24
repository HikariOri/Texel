"""M41 Trilingual frontend i18n (zh-CN / en / ja) & work-level `lang` acceptance tests.

Verifies:
1. Single multi-language site hosting zh-CN, en, and ja books + blogs renders exact
   `<html lang>`, structural prefixes (`第 I 部分` / `Part I` / `第 I 部`, `第 1 章` /
   `Chapter 1` / `第 1 章`, `附录 A` / `Appendix A` / `付録 A`), math environments,
   figure/table captions, cross-references, and reading-time labels in each work's language.
2. Global `i18n.defaultLocale` controls site-wide pages (home, bookshelf, blog feed,
   archives, tags, global Knowledge Graph) and works without explicit `lang`.
3. Intra-book multi-language is strictly forbidden: declaring `lang` or `locale` in a
   Part `index.md` or atomic Chapter `*.md` fails with `E0002` (`intra_book_lang_forbidden`).
"""
from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CLI_JS = ROOT / "packages/texel/dist/cli.js"


def engine_env() -> dict[str, str]:
    env = os.environ.copy()
    exe = "texel-engine.exe" if sys.platform == "win32" else "texel-engine"
    rel = ROOT / "target/release" / exe
    dbg = ROOT / "target/debug" / exe
    if "TEXEL_ENGINE_BIN" not in env:
        env["TEXEL_ENGINE_BIN"] = str(rel if rel.exists() else dbg)
    return env


def run_texel(*args: str, cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["node", str(CLI_JS), *args],
        cwd=str(cwd or ROOT),
        env=engine_env(),
        text=True,
        encoding="utf-8",
        capture_output=True,
        check=False,
    )


def write_file(root: Path, rel: str, content: str) -> None:
    full = root / rel
    full.parent.mkdir(parents=True, exist_ok=True)
    full.write_text(content, encoding="utf-8")


SAMPLE_SVG = (
    '<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 80 80">'
    '<circle cx="40" cy="40" r="30" fill="#2563eb"/></svg>\n'
)


class TestM41TrilingualI18n(unittest.TestCase):
    def test_single_site_with_zh_en_ja_books_and_blogs(self) -> None:
        with tempfile.TemporaryDirectory(prefix="texel-m41-tri-") as td:
            proj = Path(td) / "tri-site"
            write_file(
                proj,
                "texel.config.ts",
                """export default {
  site: { title: 'TriMath' },
  theme: 'folio', // GitHub fixes UI labels to English (ADR 0071).
  i18n: { defaultLocale: 'zh-CN' },
  math: { renderer: 'katex' },
  graph: { enabled: true },
};
""",
            )

            # 1. Three books: zh-CN (inherited), en (override), ja (override)
            book_specs = [
                ("zh-book", None, "中文教材", "基础篇", "极限", "记号附录"),
                ("en-book", "en", "English Textbook", "Foundations", "Limits", "Notation Appendix"),
                ("ja-book", "ja", "日本語教科書", "基礎編", "極限", "記法付録"),
            ]
            for slug, lang, book_title, part_title, ch_title, app_title in book_specs:
                lang_line = f"lang: {lang}\n" if lang else ""
                write_file(
                    proj,
                    f"books/{slug}/index.md",
                    f"---\nid: {slug}\ntitle: {book_title}\n{lang_line}parts:\n  - core\nappendices:\n  - app-notation.md\n---\n\nIntro.\n",
                )
                write_file(
                    proj,
                    f"books/{slug}/core/index.md",
                    f"---\nid: part-core\ntitle: {part_title}\nchapters:\n  - limits.md\n---\n",
                )
                write_file(proj, f"books/{slug}/core/assets/dot.svg", SAMPLE_SVG)
                write_file(
                    proj,
                    f"books/{slug}/core/limits.md",
                    f"""---
id: ch-limits
---

# {ch_title}

## Section One {{#sec-one}}

::: definition {{#def-lim title="Limit"}}
$x \\to 0$.
:::

::: theorem {{#thm-main depends-on="def-lim"}}
See @def-lim, @eq-main, @fig-dot, @tbl-one, @ch-limits, @part-core, @app-notation.

$$
a + b = c
$$ {{#eq-main}}
:::

![Dot](assets/dot.svg){{#fig-dot caption="Unit dot"}}

::: table {{#tbl-one caption="Summary"}}
| A | B |
|---|---|
| 1 | 2 |
:::
""",
                )
                write_file(
                    proj,
                    f"books/{slug}/app-notation.md",
                    f"---\nid: app-notation\n---\n\n# {app_title}\n\nSymbols.\n",
                )

            # 2. Three blogs: inherited zh-CN, en override, ja override
            write_file(
                proj,
                "blogs/post-zh/index.md",
                "---\ntitle: 中文文章\ndate: 2026-05-01\n---\n\n# 中文文章\n\n这是一篇中文博客正文。\n",
            )
            write_file(
                proj,
                "blogs/post-en/index.md",
                "---\ntitle: English Post\nlang: en\ndate: 2026-05-02\n---\n\n# English Post\n\nThis is an English blog article.\n",
            )
            write_file(
                proj,
                "blogs/post-ja/index.md",
                "---\ntitle: 日本語記事\nlang: ja\ndate: 2026-05-03\n---\n\n# 日本語記事\n\nこれは日本語のブログ記事です。\n",
            )

            out_dir = proj / "dist"
            res = run_texel("build", "--project", str(proj), "--output", str(out_dir), "--json")
            self.assertEqual(res.returncode, 0, f"build failed:\n{res.stdout}\n{res.stderr}")

            # Verify zh-book (inherited global zh-CN)
            zh_ch = (out_dir / "books/zh-book/chapters/ch-limits.html").read_text(encoding="utf-8")
            zh_part = (out_dir / "books/zh-book/parts/part-core.html").read_text(encoding="utf-8")
            zh_app = (out_dir / "books/zh-book/chapters/app-notation.html").read_text(encoding="utf-8")
            self.assertIn('<html lang="zh-CN"', zh_ch)
            self.assertIn("第 I 部分 基础篇", zh_ch)
            self.assertIn("第 I 部分 基础篇", zh_part)
            self.assertIn("第 1 章 极限", zh_ch)
            self.assertIn("附录 A 记号附录", zh_ch)
            self.assertIn("附录 A 记号附录", zh_app)
            self.assertIn("定义 1.1.1", zh_ch)
            self.assertIn("定理 1.1.2", zh_ch)
            self.assertIn("公式 (1.1)", zh_ch)
            self.assertIn("图 1.1", zh_ch)
            self.assertIn("表 1.1", zh_ch)
            self.assertIn(">搜索<", zh_ch)

            # Verify en-book (lang: en override)
            en_ch = (out_dir / "books/en-book/chapters/ch-limits.html").read_text(encoding="utf-8")
            en_part = (out_dir / "books/en-book/parts/part-core.html").read_text(encoding="utf-8")
            en_app = (out_dir / "books/en-book/chapters/app-notation.html").read_text(encoding="utf-8")
            self.assertIn('<html lang="en"', en_ch)
            self.assertIn("Part I Foundations", en_ch)
            self.assertIn("Part I Foundations", en_part)
            self.assertIn("Chapter 1 Limits", en_ch)
            self.assertIn("Appendix A Notation Appendix", en_ch)
            self.assertIn("Appendix A Notation Appendix", en_app)
            self.assertIn("Definition 1.1.1", en_ch)
            self.assertIn("Theorem 1.1.2", en_ch)
            self.assertIn("Equation (1.1)", en_ch)
            self.assertIn("Figure 1.1", en_ch)
            self.assertIn("Table 1.1", en_ch)
            self.assertIn(">Search<", en_ch)

            # Verify ja-book (lang: ja override)
            ja_ch = (out_dir / "books/ja-book/chapters/ch-limits.html").read_text(encoding="utf-8")
            ja_part = (out_dir / "books/ja-book/parts/part-core.html").read_text(encoding="utf-8")
            ja_app = (out_dir / "books/ja-book/chapters/app-notation.html").read_text(encoding="utf-8")
            self.assertIn('<html lang="ja"', ja_ch)
            self.assertIn("第 I 部 基礎編", ja_ch)
            self.assertIn("第 I 部 基礎編", ja_part)
            self.assertIn("第 1 章 極限", ja_ch)
            self.assertIn("付録 A 記法付録", ja_ch)
            self.assertIn("付録 A 記法付録", ja_app)
            self.assertIn("定義 1.1.1", ja_ch)
            self.assertIn("定理 1.1.2", ja_ch)
            self.assertIn("式 (1.1)", ja_ch)
            self.assertIn("図 1.1", ja_ch)
            self.assertIn("表 1.1", ja_ch)
            self.assertIn(">検索<", ja_ch)

            # Verify blog posts (global + per-blog override)
            post_zh = (out_dir / "blog/post-zh/index.html").read_text(encoding="utf-8")
            post_en = (out_dir / "blog/post-en/index.html").read_text(encoding="utf-8")
            post_ja = (out_dir / "blog/post-ja/index.html").read_text(encoding="utf-8")
            self.assertIn('<html lang="zh-CN"', post_zh)
            self.assertIn("字 · 约 1 分钟", post_zh)
            self.assertIn('<html lang="en"', post_en)
            self.assertIn("words · 1 min", post_en)
            self.assertIn('<html lang="ja"', post_ja)
            self.assertIn("文字 · 約 1 分", post_ja)

            # Verify global graph page uses site default locale (zh-CN)
            graph_html = (out_dir / "graph.html").read_text(encoding="utf-8")
            self.assertIn('<html lang="zh-CN"', graph_html)
            self.assertIn("局部图", graph_html)
            self.assertIn("全局图", graph_html)
            self.assertIn("适应画布", graph_html)

    def test_global_japanese_locale_renders_japanese_graph_and_home(self) -> None:
        with tempfile.TemporaryDirectory(prefix="texel-m41-ja-global-") as td:
            proj = Path(td) / "ja-site"
            write_file(
                proj,
                "texel.config.ts",
                """export default {
  site: { title: '数学サイト' },
  theme: 'folio', // Exercise localized UI as well as content.
  i18n: { defaultLocale: 'ja' },
  math: { renderer: 'katex' },
  graph: { enabled: true },
};
""",
            )
            write_file(
                proj,
                "books/algebra/index.md",
                "---\ntitle: 線形代数\nchapters:\n  - ch1.md\n---\n",
            )
            write_file(proj, "books/algebra/ch1.md", "# 行列\n\n## 定義\n\n$A x = b$。\n")

            out_dir = proj / "dist"
            res = run_texel("build", "--project", str(proj), "--output", str(out_dir), "--json")
            self.assertEqual(res.returncode, 0, res.stdout + res.stderr)

            home_html = (out_dir / "index.html").read_text(encoding="utf-8")
            graph_html = (out_dir / "graph.html").read_text(encoding="utf-8")
            self.assertIn('<html lang="ja"', home_html)
            self.assertIn("ナレッジグラフ", home_html)
            self.assertIn('<html lang="ja"', graph_html)
            self.assertIn("局所図", graph_html)
            self.assertIn("全体図", graph_html)
            self.assertIn("全体表示", graph_html)

    def test_intra_book_part_or_chapter_lang_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory(prefix="texel-m41-ban-") as td:
            proj = Path(td) / "ban-site"
            write_file(
                proj,
                "texel.config.ts",
                "export default { site: { title: 'Ban Test' }, i18n: { defaultLocale: 'zh-CN' } };\n",
            )
            write_file(
                proj,
                "books/mixed/index.md",
                "---\ntitle: Mixed Book\nlang: zh-CN\nparts:\n  - p1\n---\n",
            )
            write_file(
                proj,
                "books/mixed/p1/index.md",
                "---\ntitle: Part 1\nlang: en\nchapters:\n  - c1.md\n  - c2.md\n---\n",
            )
            write_file(proj, "books/mixed/p1/c1.md", "---\nlang: ja\n---\n\n# Ch 1\n\nBody.\n")
            write_file(proj, "books/mixed/p1/c2.md", "---\nlocale: en\n---\n\n# Ch 2\n\nBody.\n")

            res = run_texel("check", "--project", str(proj), "--json")
            self.assertNotEqual(res.returncode, 0)
            payload = json.loads(res.stdout)
            diags = payload["diagnostics"]
            forbidden = [d for d in diags if d["code"] == "E0002" and d["key"] == "intra_book_lang_forbidden"]
            self.assertEqual(len(forbidden), 3, f"Expected 3 forbidden lang diagnostics, got: {diags}")


if __name__ == "__main__":
    unittest.main()
