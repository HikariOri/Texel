# 07 出力・テーマ・完全オフライン描画

[简体中文](../07-output-themes.md) · [English](../en/07-output-themes.md) · **日本語**

## 出力構成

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

- 外観設定はすべて `texel.config.ts` の `theme.*` で管理します（ライト/ダーク切替、ゴシック/明朝切替、三線表 `'three-line'` / 格子表 `'normal'` の一括・個別指定、CSS Token 上書き）。
math.renderer で KaTeX または MathJax を選びます。ブラウザーはローカルの資産だけで数式を組版します。MathJax は右クリックで Copy to Clipboard → TeX Commands を選択します。KaTeX は選択して Ctrl+C または ⌘C でコピーします。JavaScript 無効時には TeX が表示されます。
- 出力 HTML は厳格な `'self'` CSP、HTML エスケープ、SVG・Notebook HTML サニタイズを備えます。
