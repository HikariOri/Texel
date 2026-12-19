# サンプル（Texel v2）

[简体中文](README.md) · [English](README.en.md) · **日本語**

6 つのサンプルはすべて Texel v2 構成（`texel.config.ts` + Markdown/YAML Frontmatter、`texel.toml`・`\include` なし）で作成されており、ローカル KaTeX で動的に数式を表示します。外部メディアはクリック時に接続します。

| サンプル | 内容 |
|---|---|
| [playground](playground/README.md) | 17 種類のレイアウトと構文の比較 |
| [custom-theme](custom-theme/README.md) | テーマ API v1、スロットとブロックの実装例 |
| [`minimal-book`](minimal-book) | 最小のフラット書籍（単一ファイル章） |
| [`minimal-blog`](minimal-blog) | 最小のブログ記事（`blogs/<slug>/index.md`） |
| [`textbook`](textbook) | Part・Notebook・付録・参考文献・図グループを含む教材 |
| [`site`](site) | 書籍・ブログ・About ページを含む個人サイト |

```bash
node packages/texel/dist/cli.js build --project examples/minimal-book
node packages/texel/dist/cli.js build --project examples/minimal-blog
node packages/texel/dist/cli.js build --project examples/site
node packages/texel/dist/cli.js build --project examples/textbook
```
