# 07 出力・テーマ・完全オフライン描画

既定のレイアウトは GitHub です。複数レイアウトを切り替えたい場合は `texel/theme` の `defineThemeSet({ initial: github, alternatives: [...] })` を使用します。単一レイアウトを指定した場合はそのスタイルのみを出力します。中国語の[実装例](../../../examples/custom-theme/README.md)、[テーマ一覧](../10-theme-reference.md)、[Theme API v2](../../spec/THEME_API_V2.md)も参照してください。

[简体中文](../07-output-themes.md) · [English](../en/07-output-themes.md) · **日本語**

## 出力構成

GitHub レイアウトでは HTTP(S) でサイト内のタブを切り替えると、ヘッダーを残して青い読み込みバーを表示します。ブラウザーの戻る・進む操作にも対応します。タブ切り替えに対応するページでは同一オリジンの HTML を取得するために `connect-src 'self'` を使用します。ローカルファイルや JavaScript 無効時は通常のリンクで移動できます。

```text
dist/
  index.html                         # graph.enabled: true のとき graph.html を生成
  books/index.html  books/<slug>/index.html  books/<slug>/chapters/<ch>.html  books/<slug>/references.html
  blog/index.html  blog/archives/index.html  blog/<slug>/index.html
  tags/index.html  about/index.html
  search-data.js                     # graph.enabled: true のとき graph.json / graph-data.js を生成
  assets/   # テーマ CSS・React アイランド・ローカル数式資産・ハッシュ付きメディア
```

## テーマ・表スタイル・数式（外部 CDN 不要）

- リポジトリのルートで `pnpm playground` を実行し、右上のパレットから [18 種類のテーマ](../../../examples/playground/README.md)を比較できます。`defineThemeSet({ initial: github, alternatives: [...] })` で複数テーマ切り替えを有効にでき、単一指定で固定できます。テーマ、明暗、書体は個別に保存されます。
- 組み込みテーマは `texel.config.ts` に `theme: 'github'` と書くだけで選択できます。明暗配色・コード行番号・表スタイルは各テーマが管理します（例：`github.configure({ colorScheme: 'system', lineNumbers: false })` は Primer 枠線表と `github-light` / `github-dark` を使用、学術テーマは既定で三線表）。サイト共通の閲覧スイッチ（`exampleBook`、`previewSource`、`previewIds`、`showRelations`）は設定のトップレベルに記述します。ナレッジグラフは既定無効で `graph: { enabled: true }` で有効化します。
- 既定の GitHub レイアウトでは、**Books**・**Posts**・**Archives**・**Categories**・**Series**・**Tags**・**About** がデスクトップのプロフィール欄とオフライン検索・絞り込みを共有し、リポジトリ一覧・Commits 風年別タイムライン・ディレクトリ風カテゴリー一覧・順序付きシリーズ一覧・同期絞り込み付きタグカード・`about.md` ドキュメント枠として表示されます。**Graph** ページ（有効時）も Primer 準拠のツールバー・プレビューカード・高コントラストボタンを備えます。記事ページはデスクトップで README 風フレーム＋右側の About パネルおよびスクロール連動の追従目次（狭い画面では本文内のメタ情報と折りたたみ目次を復元）、書籍ページはファイルツリー風サイドバーとパンくずバー、Primer 準拠の本文・学術ブロックを備えます。
math.renderer で KaTeX または MathJax を選びます。ブラウザーはローカルの資産だけで数式を組版します。MathJax は右クリックで Copy to Clipboard → TeX Commands を選択します。KaTeX は選択して Ctrl+C または ⌘C でコピーします。JavaScript 無効時には TeX が表示されます。
- 出力 HTML は厳格な `'self'` CSP、HTML エスケープ、SVG・Notebook HTML サニタイズを備えます。
