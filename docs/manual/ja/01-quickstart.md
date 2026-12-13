# 01 インストールと最初のビルド

[简体中文](../01-quickstart.md) · [English](../en/01-quickstart.md) · **日本語** · [目次](README.md)

## インストール

お使いの環境に合うリリースを展開し、`bin` を `PATH` に追加します。`workers/` は `bin/` と同じ階層に置きます。配布物には四つのサンプルと `docs/manual/` のマニュアルが入っています。保存済みの出力を読むだけなら Python は不要です。数式を静的に組版するには Node.js と数式パッケージが必要です。

ソースからビルドする場合は `rust-toolchain.toml` 指定の Rust を使います。最初のコマンドはネットワークを利用します。依存関係をキャッシュ済みなら省略できます。実行ファイルは `target/release/` に、任意の配布用アーカイブは `dist/` に生成されます。

```sh
cargo fetch --locked --config net.offline=false
cargo build --release --locked --offline --bin texel
python scripts/package.py
```

## 最初の章を公開する

```sh
texel create calculus --book
texel add chapter limits --project calculus
texel add section sequences --chapter limits --project calculus
texel check --project calculus
texel build --project calculus
texel serve --project calculus --watch
```

`calculus/chapters/sequences.md` の H2 の下に本文を書きます。見出しは `book.toml` の節名と一致させます。`calculus/dist/html/index.html` または表示されたプレビュー URL を開きます。保存すると再ビルドされます。終了は Ctrl+C です。サーバーを使わず変更を監視するには `texel watch --project calculus` を実行します。

## 教材と v1 プロジェクトを試す

```sh
texel build --project examples/textbook
texel init my-notes
texel check --project my-notes
texel build --project my-notes
```

サンプルのコマンドはリポジトリまたは配布物のルートで実行します。`init` は新規または空のディレクトリに v1 の `texel.toml`、`book.toml`、`notes/intro.md` を作ります。`my-notes/dist/html/index.html` から閲覧できます。v2 のサイトやブログには `create` を使います。通常のビルドはダウンロードを行いません。動的な数式は閲覧時に CDN を利用します。

## 静的ホスティング

公式サイトは `texel build --project site` でビルドします。アセットを含む `site/dist/html/` 全体を公開してください。相対リンクはサブディレクトリでも使えます。`.github/workflows/pages.yml` はチェックとビルドの後に Pages 用の成果物をアップロードします。サンプルや翻訳を変更した場合は、公開前に `python scripts/sync_site_demo.py --check` と `python scripts/sync_site_guides.py --check` を実行します。
