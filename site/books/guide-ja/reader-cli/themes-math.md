---
id: ch-themes-math
---

# テーマ、出力、オフラインでの数式表示

@ref(guide::ch-themes-math, text="简体中文") · @ref(guide-en::ch-themes-math, text="English") · 日本語

## 公開するファイル

出力ディレクトリ全体をコピーします。入口は `index.html` です。`graph.html`、文献がある場合の `references.html`、`assets/`、`graph.json`、`search.json`、`symbols.json`、`resolved.json`、`ir.json`、`manifest.json` などが生成されます。v1 の部と章には目次があり、本文は `pages/` に節単位で入ります。v2 の書籍は `chapters/ID.html#SECTION`、複数作品のサイトは `books/` と `articles/` を使います。サブディレクトリで公開するときは相対リンクを使います。

## 既定テーマ、ダークモードと書体切替

Texel の組み込みテーマは `default` の 1 種類です（`theme.name` または `--theme` で指定）。スタイルとインタラクションは `web/`（Vite + React + Tailwind）で構築され、Rust CLI バイナリに静的埋め込みされます。ライトモードは純白（`#ffffff`）と亜鉛ニュートラル＋ブルーアクセント（`#2563eb`）、ダークモードは深いニュートラルダーク（`#0c0c0e`）を採用しています。全ページで共通の `76rem` ミニマル・トップバー、永続グローバルナビ、上部読書プログレスバー、モバイル用 1 行トップバー＋引き出しメニューを備えます。ホーム・書籍一覧・記事一覧・記事本文・アーカイブ・タグ・プロフィールはすべて統一された `45rem` の 1 カラム構成（記事は折りたたみ式インライン目次付き）とし、書籍本文のみ開閉・幅調整可能な章ツリーサイドバーと広幅画面用「このページの目次」を備えます。明暗（`texel-theme`）と書体（`texel-font`）は切り替え可能で、コード・表・コールアウト・グラフ・数式も配色に合わせて変わります。

## コードをコピーする

コードブロック右上の「コピー」をクリックするか、ボタンにフォーカスして Enter を押すと、字下げと改行を保ったままコピーできます。「コピー済み」または「コピー失敗」が一時的に表示されます。ブラウザーが書き込みを拒否した場合は、コードを選択して手動でコピーしてください。インラインコードと Notebook の出力にはボタンが付きません。

## 数式の組版とネットワーク

| エンジン | 方式 | ビルド | 閲覧 |
|---|---|---|---|
| mathjax | dynamic | Node.js 不要 | CDN からエンジン、フォント、メニューを取得 |
| katex | dynamic | Node.js 不要 | CDN からエンジン、CSS、フォント、copy-tex を取得 |
| mathjax | static | Node.js と依存パッケージ | インライン SVG。数式用の CDN やスクリプトは不要 |
| katex | static | Node.js と依存パッケージ | HTML と MathML を生成。CSS、フォント、copy-tex は CDN を利用 |

オフラインで数式を読む場合は静的 MathJax を選びます。配布物には `workers/math/render_math.mjs` が含まれます。Node.js と固定バージョンの依存パッケージは別途用意します。展開した配布物またはソースのルートで `pnpm install --frozen-lockfile --ignore-scripts` を実行できます。別の実行ファイルから使う場合は `TEXEL_MATH_WORKER` でスクリプトを指定します。事前組版時に依存関係が足りなければビルドは失敗します。数式のキャッシュは `.texel/cache/math/` にあります。

```sh
texel build --project examples/textbook --renderer mathjax --math-mode static
```

`examples/textbook/dist/html/index.html` を開きます。既定は動的組版です。オンラインの数式リソースはバージョンを固定した jsDelivr から取得します。グラフと検索データはローカルです。CSP でスクリプトや取得元を制限し、本文の生 HTML をエスケープします。SVG と Notebook の HTML には安全処理を行います。Notebook は現在のユーザー権限でファイルやネットワークにアクセスできるため、実行前にコードを確認してください。
