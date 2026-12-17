---
id: ch-quickstart
---

# インストールと最初のビルド

@ref(guide::ch-quickstart, text="简体中文") · @ref(guide-en::ch-quickstart, text="English") · 日本語

## インストール

Texel v2 は npm で配布されます（Node.js 22+ と pnpm 10+ が必要です）。各プラットフォーム向けの Rust コンパイルエンジン（`texel-engine`）は `optionalDependencies` を通じて自動で導入されます：

```sh
# 新しい Texel v2 プロジェクトを作成
pnpm create texel my-notes

# または既存のプロジェクトへ追加
pnpm add -D texel
```

ソースからビルドする場合は、`rust-toolchain.toml` 指定の Rust と Node.js 22+ / pnpm 10+ を用意します：

```sh
cargo build --release --locked -p texel-engine
pnpm install --frozen-lockfile
pnpm build
```

- Markdown のコンパイル、KaTeX / MathJax 4 による数式の事前組版、Shiki コードハイライト、Notebook の保存済み出力の読み込みは `pnpm install` のみで完結し、閲覧時の CDN は不要です。
- Notebook の実行（`--execute`）には、別途 Python、`workers/python/requirements.lock` の依存パッケージと Jupyter カーネルが必要です。信頼できる `workers/python` ディレクトリを `TEXEL_WORKER_DIR` に指定し、コードを確認・許可したうえで実行してください。

Texel は Python 依存パッケージを自動でインストールしません。

## 最初の章を公開する

```sh
pnpm create texel calculus
cd calculus
pnpm install
pnpm exec texel new book analysis --title "微積分"
pnpm exec texel new chapter limits --book analysis --title "極限"
pnpm exec texel check
pnpm exec texel build
pnpm exec texel dev
```

`books/analysis/limits.md` の `# 極限` の下に本文と `##` の節を書きます。`dist/index.html` または `texel dev` が表示するローカル URL を開きます。保存すると自動で再ビルドされ、Ctrl+C で停止します。

## リポジトリのサンプルを試す

```sh
pnpm exec texel build --project examples/minimal-book
pnpm exec texel build --project examples/textbook
pnpm exec texel build --project site
```

コマンドはリポジトリのルートから実行します。生成物は `<project>/dist/`（例：`examples/textbook/dist/index.html`）へ出力され、数式やコードのアセットはすべてローカルに同梱されます。

## 静的ホスティング

公式サイトは `pnpm exec texel build --project site` でビルドし、`site/dist/` 全体を公開します。リンクとアセットはすべて相対パスのため、GitHub Pages などのサブディレクトリでも動作します。`examples/textbook` を変更した場合は、コミット前に `python scripts/sync_site_demo.py --check` を実行してください。
