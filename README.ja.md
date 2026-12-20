<p align="center">
  <img src="docs/assets/texel-logo.svg" alt="Texel" height="72">
</p>

<p align="center">
  <b>Markdown + YAML Frontmatter + Jupyter から構造化された数学ノート・書籍・ブログを完全オフライン静的サイトへコンパイル — 純データ Rust エンジン + React 19 SSG。</b>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b>
</p>

---

## アーキテクチャ（Texel v2）

Texel v2 ではコンパイルと描画を明確に分離しています（[ADR 0050](docs/adr/0050-v2-rust-engine-and-node-ssg.md)）：

- **純データ Rust エンジン（`crates/engine` → `texel-engine`）**：`blogs/<slug>/index.md`、`books/<slug>/index.md`（Part あり／なし）、単一ファイル章（`*.md`/`*.ipynb`）、`about/index.md` を検出し、見出し整合性（`E0105`）、自動採番、作品横断参照、CSL 参考文献、Notebook サニタイズ、ナレッジグラフを確定的な JSON IR v3 として出力します。Rust 側に HTML/CSS/JS/UI i18n は一切含みません。
- **Node.js + React 19 SSG（`packages/texel`・`packages/create-texel`）**：`texel.config.ts` を読み込み、Shiki デュアルテーマ・`pnpm` ローカル `katex`/`mathjax`（静的・動的ともに完全オフライン、外部 CDN 不要）で全ページを生成します。スタイル変更時に Rust をスキップする `texel dev` と動画 Range 対応の `texel preview` を備えます。

## クイックスタート

`pnpm texel tui --locale ja` で[端末メニュー](docs/manual/ja/06-cli.md)を開き、書籍の作成からビルド、プレビューまで続けて操作できます。

```bash
pnpm create texel my-notes
cd my-notes
pnpm install
pnpm dev
```

## テーマ

[オンライン Playground](https://hikariori.github.io/Texel/playground/) でテーマを切り替えたり、[構文の例](https://hikariori.github.io/Texel/playground/books/syntax/)を比較したりできます。

`pnpm playground` で 17 種類を比較できます。既定のレイアウトは GitHub です。`theme: { switcher: true }` で切り替えを有効にできます。[テーマ一覧](docs/manual/10-theme-reference.md)・[API v1](docs/spec/THEME_SPEC.md)・[実装とパッケージ](docs/design/THEME_IMPLEMENTATION.md)・[サンプル](examples/custom-theme/README.md)を参照してください。

## ライセンス

ファーストパーティのコードおよびドキュメントは [MIT License](LICENSE) です。
