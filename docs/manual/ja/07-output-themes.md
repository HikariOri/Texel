# 07 出力・テーマ・完全オフライン描画

既定のレイアウトは GitHub です。`theme: { preset: 'github', switcher: true }` で 18 種類のレイアウトを切り替えられます。`switcher` を省略すると指定したレイアウトのみを出力します。中国語の[実装例](../../../examples/custom-theme/README.md)、[テーマ一覧](../10-theme-reference.md)、[API v1](../../spec/THEME_SPEC.md)も参照してください。

[简体中文](../07-output-themes.md) · [English](../en/07-output-themes.md) · **日本語**

## 出力構成

GitHub レイアウトでは HTTP(S) でサイト内のタブを切り替えると、ヘッダーを残して青い読み込みバーを表示します。ブラウザーの戻る・進む操作にも対応します。タブ切り替えに対応するページでは同一オリジンの HTML を取得するために `connect-src 'self'` を使用します。ローカルファイルや JavaScript 無効時は通常のリンクで移動できます。

```text
dist/
  index.html  graph.html
  books/index.html  books/<slug>/index.html  books/<slug>/chapters/<ch>.html  books/<slug>/references.html
  blog/index.html  blog/archives/index.html  blog/<slug>/index.html
  tags/index.html  about/index.html
  graph.json  graph-data.js  search-data.js
  assets/   # テーマ CSS・React アイランド・ローカル数式資産・ハッシュ付きメディア
```

## テーマ・表スタイル・数式（外部 CDN 不要）

- リポジトリのルートで `pnpm playground` を実行し、右上のパレットから [18 種類のテーマ](../../../examples/playground/README.md)を比較できます。`theme: { preset: 'github', switcher: true }` で選択を有効にし、`switcher` を省くと固定できます。テーマ、明暗、書体は個別に保存されます。

- 組み込みテーマは `texel.config.ts` に `theme: 'github'` と書くだけで選択できます。個別の設定は[テーマモジュール](../../../examples/playground/themes/github.config.ts)にまとめ、インポートして `theme` に渡します。共通の閲覧設定は `reader` に記述します。従来のオブジェクト形式も使えます。
- 既定の GitHub レイアウトでは、**Books**・**Posts**・**Archives**・**Categories**・**Series**・**Tags**・**About** がデスクトップのプロフィール欄とオフライン検索・絞り込みを共有し、リポジトリ一覧・Commits 風年別タイムライン・ディレクトリ風カテゴリー一覧・順序付きシリーズ一覧・同期絞り込み付きタグカード・`about.md` ドキュメント枠として表示されます。**Graph** ページも Primer 準拠のツールバー・プレビューカード・高コントラストボタンを備えます。記事ページはデスクトップで README 風フレーム＋右側の About パネルおよびスクロール連動の追従目次（狭い画面では本文内のメタ情報と折りたたみ目次を復元）、書籍ページはファイルツリー風サイドバーとパンくずバー、Primer 準拠の本文・学術ブロックを備えます。
math.renderer で KaTeX または MathJax を選びます。ブラウザーはローカルの資産だけで数式を組版します。MathJax は右クリックで Copy to Clipboard → TeX Commands を選択します。KaTeX は選択して Ctrl+C または ⌘C でコピーします。JavaScript 無効時には TeX が表示されます。
- 出力 HTML は厳格な `'self'` CSP、HTML エスケープ、SVG・Notebook HTML サニタイズを備えます。
