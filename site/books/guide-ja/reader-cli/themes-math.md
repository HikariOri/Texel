---
id: ch-themes-math
---

# テーマ、出力、オフラインでの数式表示

@ref(guide::ch-themes-math, text="简体中文") · @ref(guide-en::ch-themes-math, text="English") · 日本語

## 公開するファイル

出力ディレクトリ（既定 `dist/`）全体をコピーします。入口は `index.html` で、`books/`、`articles/`、`tags/`、`graph.html`、文献がある場合の `references.html`、Vite でバンドルされた `assets/`（CSS、インタラクティブ島、ローカル KaTeX フォント、安全処理済みメディア）、および `data/` 配下の確定的な JSON（`graph.json`、`search.json`、`ir.json`、`manifest.json`）が生成されます。書籍は `books/<id>/chapters/<章>.html#節` として出力され、すべてのリンクが相対パスのためサブディレクトリでも動作します。

## 既定テーマ、ダークモードと書体切替

標準レイアウトは `theme: 'github'` です。カスタマイズには `texel/themes/github` から `github` を読み込み、別のファイルで `github.configure({ cards: { count: 4 } })` をエクスポートします。共通の閲覧設定は `reader` に記述します。切り替えには `texel/theme` の `defineThemeSet` を使います。独立したテーマの例は `examples/theme-paper` にあります。

公式サイト、新規プロジェクトと Playground の既定レイアウトは GitHub です。ホームにはリポジトリのファイル一覧のように書籍と章が並びます。章の画面では幅を調整できるサイドバーと節の目次を利用できます。テーマの選択は明暗や書体の設定とは別に保存されます。

## コードコピーと Shiki ハイライト

構文ハイライトはビルド時に **Shiki** で実行され（クライアント側のハイライト JS は不要）、ライト／ダーク両テーマ配色は各テーマが管理します（GitHub テーマは `github-light` / `github-dark` を使用し `lineNumbers` スイッチを提供します）。コードブロック右上の「コピー」をクリックするか、フォーカスして Enter を押すと、字下げと改行を保ったままコピーできます。インラインコードと Notebook の生出力にはボタンが付きません。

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
