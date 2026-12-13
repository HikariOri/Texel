# 06 コマンドリファレンス

[简体中文](../06-cli.md) · [English](../en/06-cli.md) · **日本語** · [目次](README.md)

## 一連の操作

`texel --version`、`texel --help`、`texel help コマンド名` が使えます。各コマンドのヘルプは `-h` または `--help` です。角括弧は省略可能な引数、縦線は選択肢を示します。終了コード 0 は成功、通常 1 は文書または実行時のエラー、2 は引数や設定のエラーです。対応するコマンドで `--json` を付けると機械処理用の結果を取得できます。

```sh
texel create library --project
cd library
texel add book algebra
texel add chapter matrices --book algebra
texel add section spectral --book algebra --chapter matrices
texel add blog svd
texel check
texel build --book algebra
texel watch --blog svd --once
```

`library` の中に `dist/books/algebra/chapters/matrices.html` と `dist/articles/svd/index.html` ができます。以降の例は親ディレクトリで実行します。

### create

```text
texel create <PATH> (--project | --book | --blog) [--collection]
    [--id ID] [--title TITLE] [--language LANG] [--dry-run]
```

v2 の形式を一つ選びます。`--project` はサイト作成用です。`--collection` は `--blog` の場合のみ使えます。既定タイトルはディレクトリ名、ID はその小文字表記または `notes`、言語は `zh-CN` です。create と add は `--dry-run` で書き込み前に変更点を表示します。

```sh
texel create posts --blog --collection --dry-run
```

### add

```text
texel add <KIND> <ID> [--project PATH] [--title TITLE] [--book ID]
    [--part ID] [--chapter ID] [--notebook] [--dry-run]
```

作品の追加は `book` または `blog` です。`part`、`chapter`、`section`、`appendix` では複数作品のサイトだけ `--book` を指定します。`--part` は章専用で、部があるときは必須です。`--chapter` は節専用で必須です。記事、節、付録には `--notebook` が使えます。既定のタイトルは ID です。Markdown の読み込み一覧は直接編集します。create と init 以外では `--project` でルートを指定し、既定は現在のディレクトリです。

```sh
texel add appendix glossary --project library --book algebra --dry-run
```

### format

```text
texel format <FILE> [--project PATH] [--check | --write]
```

`texel format notes.md` は整形した全文を標準出力に表示し、元のファイルを保持します。プロジェクト内の `.md` を一つ、区切りに `/` を使った相対パスで指定します。中国語の文章で漢字と英数字の間、一部の単位や行内要素の前後に空白を補います。見出し、引用ブロック、コードや数式の中身、リンクは保持します。固有名詞を確認してから `--write` で書き戻してください。入力ファイル自身に出力をリダイレクトしないでください。

`--check` は変更不要なら 0、変更が必要な場合や構文エラーなら 1 を返します。`--write` と併用できません。パスや入出力のエラーは 2 です。ルートに `texel.toml` があればカスタム環境を読み込みます。Notebook は対象外です。参照の確認には別途 `texel check` を使います。

### init

```text
texel init [PATH] [--json]
```

`texel init my-notes` は新規または空のディレクトリに二つの設定ファイルと `notes/intro.md` を作成します。パスを省略すると現在のディレクトリを使います。形式は v1 です。

### check / build

```text
texel check [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--renderer ENGINE] [--math-mode MODE] [--theme NAME] [--execute] [--no-cache] [--json]
texel build [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--renderer ENGINE] [--math-mode MODE] [--theme NAME] [--execute] [--no-cache] [--json]
```

check は公開や数式の静的組版を行わずに検査します。build は成功時に出力先を更新します。v2 の check、build、watch、serve では書籍 1 冊、重複しない記事を複数指定、全記事のいずれかを選べます。指定しなければ全体が対象です。`--output` でプロジェクト相対の出力先を変更できます。登録された全作品の参照を検査します。

エンジンは `mathjax` または `katex`、方式は `dynamic` または `static` です。テーマ名は出力の章を参照してください。選択した作品の許可済み Notebook を実行する `--execute` は check と build 専用です。`--no-cache` は増分ビルドと実行結果のキャッシュを使わずに処理します。

```sh
texel check --project library --json
texel build --project library --blog svd --output dist/selected
```

### graph

```text
texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N]
    [--kind KIND] [--relation REL] [--include-contains] [--backlinks ID] [--json]
```

既定は全体図です。`--focus` で局所図を取得します。既定の深さは 2 です。上限は正の整数、絞り込みは繰り返しまたはコンマ区切りで指定します。包含関係は明示して追加します。`--backlinks` は独立して被参照リンクを照会します。サイト全体では作品 ID を付けます。

```sh
texel graph --project my-notes --focus thm-sample --depth 2 --json
texel graph --project my-notes --backlinks thm-sample
```

### watch

```text
texel watch [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--debounce-ms MS] [--renderer ENGINE] [--math-mode MODE] [--theme NAME]
    [--no-cache] [--once] [--max-cycles N] [--json]
```

`texel watch --project my-notes --once` は 1 回ビルドして終了し、回数指定より優先されます。上限は初回を含む正の整数です。変更をまとめる待ち時間は既定で 300 ミリ秒です。JSON は 1 行に 1 件出力されます。watch と serve は Notebook を実行しません。

### serve

```text
texel serve [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--host HOST] [--port PORT] [--watch] [--renderer ENGINE] [--math-mode MODE]
    [--theme NAME] [--json]
```

`texel serve --project my-notes --port 0 --watch` はビルド後にアドレスを表示し、変更時に再ビルドします。既定は `127.0.0.1:8765` です。`127.0.0.1`、`localhost`、`::1` のみ指定できます。ポートは 0～65535 で、0 は自動選択です。Ctrl+C で停止します。

### trust

```text
texel trust <NOTEBOOK_REL_PATH> [--project PATH] [--json]
```

内容を確認してから `texel trust analysis/ftc.ipynb --project examples/textbook` を実行すると、セルを実行せずに許可を記録します。パスはプロジェクトルートからの相対指定です。

### 環境変数

| 変数 | 用途 |
|---|---|
| `TEXEL_WORKER_DIR` | `texel_worker/` を含むディレクトリ |
| `TEXEL_MATH_WORKER` | 静的組版スクリプト。通常は `workers/math/render_math.mjs` |
| `TEXEL_NODE_BIN` | Node.js の実行ファイル。既定は `node` |
