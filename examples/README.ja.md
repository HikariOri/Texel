# サンプル集

[简体中文](README.md) · [English](README.en.md) · **日本語**

リポジトリまたは配布物のルートから、PATH に登録した `texel` を実行します。`cargo build --bin texel` の後は `target/debug/texel` でも実行できます。四つとも v2 の設定と中国語の原稿を使います。各プロジェクトの `dist/html/index.html` を開いてください。動的な数式と静的 KaTeX は CDN を使います。数式をオフラインで読むには Node.js と固定バージョンの依存パッケージを用意し、静的 MathJax を使います。[マニュアル](../docs/manual/ja/README.md)も参照してください。

## `minimal-book`

[三つのファイル](minimal-book)から始めます。必要なのは CLI だけです。`dist/html/chapters/ch-limits.html` で式 (1.1) を確認します。

```sh
texel check --project examples/minimal-book
texel build --project examples/minimal-book
```

## `minimal-blog`

CLI だけで[単独の記事](minimal-blog)を公開できます。トップページに本文が直接表示されます。

```sh
texel check --project examples/minimal-blog
texel build --project examples/minimal-blog
```

## `textbook`

[全 3 部の教材](textbook/book.toml)は保存済みの出力でビルドできます。静的組版には Node.js と数式パッケージが必要です。**任意の trust と execute コマンドは Notebook を確認してから実行してください。** 実行には Python、ワーカーの依存パッケージ、Jupyter カーネルが必要です。プレビューの終了は Ctrl+C です。

```sh
texel check --project examples/textbook
texel build --project examples/textbook
texel build --project examples/textbook --renderer mathjax --output dist/mathjax
texel build --project examples/textbook --theme newsprint --output dist/newsprint
texel build --project examples/textbook --renderer mathjax --math-mode static --output dist/static
texel watch --project examples/textbook --once
texel graph --project examples/textbook --focus thm-ftc --depth 2
texel graph --project examples/textbook --backlinks def-limit --json
texel trust analysis/ftc.ipynb --project examples/textbook  # コードを確認してから許可してください
texel build --project examples/textbook --execute
```

```sh
texel serve --project examples/textbook --watch
```

| 機能 | ファイル |
|---|---|
| 1 ファイルの章と H2 の節 | [極限](textbook/analysis/limits.md) |
| 分割した節、数式、表 | [微分](textbook/analysis/derivative.md)、[積の微分](textbook/analysis/product-rule.md) |
| 保存済み出力とコードの非表示 | [Notebook](textbook/analysis/ftc.ipynb) |
| 階層ごとの読み込み | [部](textbook/algebra/index.md)、[章](textbook/algebra/linear/index.md) |
| 18 の環境、関係、マクロ、独自属性 | [設定](textbook/texel.toml)、[群](textbook/algebra/groups.md) |
| SVG と図群 | [行列](textbook/algebra/linear/matrices.md) |
| 文献、記法、付録 | [BibTeX](textbook/references.bib)、[Markdown](textbook/showcase/markdown.md)、[記号](textbook/appendices/notation.md) |

教材の原稿を変更したら、ソースのルートで `python scripts/sync_site_demo.py` を実行し、公式サイトのコピーを更新します。テストでは自動終了するコマンドを一時コピーで検証し、サイトの原稿の一致も確認します。

## `site`

CLI だけで[個人サイト](site/texel.toml)を作成します。プロフィール、外部リンク、フッター、[画像](site/assets)を確認してください。[書籍の発行日と著者](site/books/algebra/book.toml)、[記事のタグと要約](site/blog/blog.toml)を見比べます。[スペクトル定理](site/books/algebra/chapters/spectral.md)と [SVD 記事](site/blog/svd/index.md)は作品間で参照します。`svd` のみ公開しても対象外の参照先のプレビューは残ります。`dist/books/algebra`、`dist/articles/svd`、`dist/blog` を確認します。

```sh
texel check --project examples/site
texel build --project examples/site
texel build --project examples/site --book algebra
texel build --project examples/site --blog svd
texel build --project examples/site --all-blogs
texel watch --project examples/site --blog svd --once
```
