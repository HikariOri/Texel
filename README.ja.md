<p align="center">
  <img src="docs/assets/texel-logo.svg" alt="Texel" height="72">
</p>

<p align="center">
  <b>構造化された数学ノート（Markdown + Jupyter）を、自動採番・相互参照・参考文献・対話的な知識グラフ付きの静的 HTML サイトへコンパイルします。</b>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b>
</p>

---

## 主な特徴

- **純粋な CLI**：`texel create / add / init / check / build / graph / watch / serve / trust`
- **Markdown と `.ipynb`**：CommonMark + GFM に加え、定理・定義・証明など 18 種類の組み込み環境（宣言的にカスタム定義可能）、数式、三線表、図・図グループに対応。
- **自動採番と相互参照**：番号付与、`@thm-xxx` 相互参照、BibTeX / CSL による参考文献はすべてコンパイラが解決し、前方参照やページをまたぐ参照もサポートします。
- **対話的な知識グラフ**：Obsidian 風の力学モデル（force-directed）グラフ。ドラッグ / ズーム / ホバーによる隣接ノード強調 / クリックでプレビュー / ダブルクリックで移動でき、バックリンク・ホバープレビュー・オフライン検索も備えています。
- **ライト / ダークテーマ**：OS 設定に追従しつつ手動切替と永続化が可能。数式・コード・グラフキャンバスも連動して配色が変わります。
- 動的な数式と静的な KaTeX は CDN を使用します。オフラインで数式を読むには、Node.js とロック済みの依存パッケージを用意し、`texel build --renderer mathjax --math-mode static` を実行します。Cytoscape はローカルで動作します。
- **安全性重視**：ソースファイルを変更せず、シンボリックリンクやプロジェクトルート外へのパス参照を拒否。HTML / SVG のサニタイズを行い、Notebook はデフォルトで実行しません（`--execute` には明示的な信頼設定が必要）。

## 書籍と記事の公開

サイト、単独の書籍、ブログを作成できます。作品間の参照は @ref(algebra::thm-spectral) と書きます。収録外の参照先はプレビューのみ表示します。 [公開ガイド](docs/manual/ja/09-publication.md)

```sh
texel create library --project
texel add book algebra --project library
texel add blog svd --project library
texel create textbook --book
texel create posts --blog --collection
texel build --project examples/site
texel build --project examples/site --blog svd
```

## クイックスタート

[インストール手順](docs/manual/ja/01-quickstart.md) · 依存関係をキャッシュした後、リポジトリのルートで `cargo install --path crates/cli --locked --offline` を実行すると CLI だけをインストールできます。

```bash
# ソースからビルド（または Releases から配布アーカイブを取得）
cargo build --release --locked --bin texel

# プロジェクトの作成とビルド
texel init my-notes
texel build --project my-notes          # my-notes/dist/html に出力
texel serve --project my-notes --watch  # ローカルプレビュー

# 完全なサンプル書籍（Markdown、Notebook、階層的な取り込み、図表）をビルド
texel build --project examples/textbook
```

## ドキュメント

| | |
|---|---|
| 🌐 [オンラインドキュメント・ライブデモ](https://hikariori.github.io/Texel/books/guide-ja/index.html) | Texel 自身でコンパイルし GitHub Pages へ自動公開している紹介・利用ガイド・デモ（`site/`） |
| 📖 [ユーザーマニュアル](docs/manual/ja/README.md) | インストール、設定、記法、Notebook、グラフ、CLI リファレンス、診断コード |
| 🧪 [サンプル](examples/README.ja.md) | 最小の書籍とブログ、完全な教科書、複数作品のサイトと再現コマンド |
| 📐 [仕様書](docs/spec) | 言語 / 設定 / IR / グラフ / Notebook / 採番 / 参照 / 拡張 |
| 🏗 [設計ドキュメント](docs/design) | PRD、アーキテクチャ、技術スタック、ロードマップ、テスト |
| 🧾 [ADR](docs/adr) ・ [マイルストーン報告](docs/milestones) | 設計判断と検証記録 |
| 🎨 [ロゴ](docs/assets) | `texel-logo.svg`、`texel-mark.svg` |

## リポジトリ構成

```
crates/        Rust ワークスペース：core · parser · compiler · render-html · cli
workers/python Notebook 実行ワーカー（外部プロセス）
examples/      v2 のサンプル 4 件（一覧は examples/README.ja.md）
site/          オンラインドキュメント＆総合デモ（Texel でビルドし GitHub Pages に公開）
tests/         pytest、Playwright、フィクスチャ
docs/          マニュアル、仕様書、設計書、ADR、マイルストーン報告
scripts/       package.py（配布パッケージ生成）、audit.py（依存監査）
vendor/        パッチ適用済みサードパーティ依存
```

## 開発

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
python -m pytest tests -q          # 事前に cargo build と workers/python/requirements.lock の導入が必要
pnpm install --frozen-lockfile && pnpm test          # オフラインブラウザ検証（Playwright）
python scripts/package.py          # dist/texel-<version>-<target> 配布アーカイブを生成
```

依存関係はロックされており、Cargo はデフォルトでオフライン設定（`.cargo/config.toml`）になっています。初回のみ `cargo fetch --locked --config net.offline=false` を実行してください。コントリビュート前に [AGENTS.md](AGENTS.md) と [テスト規約](docs/design/TESTING.md) をご一読ください。CI 設定は [`.github/workflows`](.github/workflows) にあり、`v*` タグをプッシュすると Windows / Linux / macOS 向けの配布パッケージが自動ビルドされます。

## ライセンス

プロジェクトのコードおよびドキュメントは [MIT ライセンス](LICENSE) で公開されています。サードパーティ依存および vendor 配下のパッケージは各元のライセンスに従います（[依存ライセンス一覧](docs/milestones/m0/LICENSES.md)）。
