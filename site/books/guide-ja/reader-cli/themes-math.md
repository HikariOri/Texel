---
id: ch-themes-math
---

# テーマ、出力、オフラインでの数式表示

@ref(guide::ch-themes-math, text="简体中文") · @ref(guide-en::ch-themes-math, text="English") · 日本語

## 公開するファイル

出力ディレクトリ（既定 `dist/`）全体をコピーします。入口は `index.html` で、`books/`、`articles/`、`tags/`、`graph.html`、文献がある場合の `references.html`、Vite でバンドルされた `assets/`（CSS、インタラクティブ島、ローカル KaTeX フォント、安全処理済みメディア）、および `data/` 配下の確定的な JSON（`graph.json`、`search.json`、`ir.json`、`manifest.json`）が生成されます。書籍は `books/<id>/chapters/<章>.html#節` として出力され、すべてのリンクが相対パスのためサブディレクトリでも動作します。

## 既定テーマ、ダークモードと書体切替

`theme: { preset: 'github', switcher: true }` で 17 種類のレイアウトを比較できます。固定する場合は `switcher` を省略します。`examples/custom-theme` では `defineTheme`、明暗別の変数、ページのスロットと React ブロックの使い方を確認できます。API v1 の仕様は `docs/spec/THEME_SPEC.md` にあります。

Texel v2 は React 19 SSG と Tailwind CSS 4 で構築された統一の組み込みテーマ `default` を提供します。ライトモードは純白（`#ffffff`）と亜鉛ニュートラル＋ブルーアクセント（`#2563eb`）、ダークモードは深いニュートラルダーク（`#0c0c0e`）を採用しています。全ページで共通の `76rem` ミニマル・トップバー、永続グローバルナビ、上部読書プログレスバー、モバイル用 1 行トップバー＋引き出しメニューを備えます。ホーム・書籍一覧・記事一覧・記事本文・アーカイブ・タグ・プロフィールはすべて統一された `45rem` の 1 カラム構成（記事は折りたたみ式インライン目次付き）とし、書籍本文のみ開閉・幅調整可能な章ツリーサイドバーと広幅画面用「このページの目次」を備えます。明暗（`texel-theme`）と書体（`texel-font`）は切り替え可能です。

## コードコピーと Shiki ハイライト

構文ハイライトはビルド時に **Shiki** で実行され（クライアント側のハイライト JS は不要）、`texel.config.ts` の `theme.code` でライト／ダーク両テーマを設定できます。コードブロック右上の「コピー」をクリックするか、フォーカスして Enter を押すと、字下げと改行を保ったままコピーできます。インラインコードと Notebook の生出力にはボタンが付きません。

## ビルド時の数式事前組版（既定で完全オフライン）

`katex` と `mathjax`（MathJax 4）はいずれも pnpm 経由で同梱され、ビルド時に Node.js SSG 層が直接組版します。**閲覧時に CDN へ接続する必要はありません**：

| エンジン | 出力形式 | 閲覧時のネットワーク |
|---|---|---|
| `katex`（既定） | 静的 HTML + MathML（ローカル同梱の CSS・フォント・`copy-tex` 付き） | 不要（完全オフライン） |
| `mathjax` | MathJax 4 による静的インライン `<svg>` | 不要（完全オフライン） |

```sh
# 既定の静的 KaTeX でビルド
pnpm exec texel build --project examples/textbook

# 静的 MathJax 4 のインライン SVG に切り替え
pnpm exec texel build --project examples/textbook --renderer mathjax
```

`examples/textbook/dist/index.html` を開きます。数式・グラフ・検索データはすべてローカルに配置され、厳格な CSP を出力します。本文では許可された書式タグ以外の HTML がエスケープされ、SVG と Notebook HTML は Rust エンジンで安全処理されます。`--execute` で Notebook を実行する際は、現在のユーザー権限で動作するため事前にコードを確認してください。
