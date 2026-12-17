---
id: ch-cli-diagnostics
---

# コマンドと診断コード

@ref(guide::ch-cli-diagnostics, text="简体中文") · @ref(guide-en::ch-cli-diagnostics, text="English") · 日本語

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

## 診断の言語を選ぶ

Texel は `LC_ALL`、`LC_MESSAGES`、`LANG` の順に調べ、最初の空でない値を使います。すべて空の場合、Windows では現在のユーザーの表示言語を使います。中国語（`zh`）と日本語（`ja`）にはそれぞれの訳文を使います。その他の言語、`C`、`POSIX`、判別できない設定では英語を使います。

Bash では `LC_ALL=ja_JP.UTF-8 texel check` で今回だけ診断を日本語で表示できます。PowerShell では新しい端末で `$env:LC_ALL = "ja-JP"` を実行してから `texel check` を実行します。言語を変更したら、実行中の `watch` や `serve` を再起動してください。

診断の言語は `project.language` とは独立しています。スクリプトでは JSON の `code`、`reason`、位置情報を使ってください。`message` と `hint` の文面は言語によって変わります。コマンドのヘルプや外部ライブラリのエラー詳細は英語で表示される場合があります。

## 最初のエラーを読む

`texel check --project examples/textbook --json` で結果を確認します。E は公開を止めるエラー、W は警告です。まず `primary` と `position` を確認し、`related` が示す別の定義や `hint` の提案を参照します。Notebook の場合はセル ID も確認してください。ビルドが失敗しても前回成功した出力は残ります。

## キーの誤記と見出しの不一致を直す

行と列は 1 から始まります。列は Unicode スカラー値で数えます。バイト範囲は 0 から数え、終端の位置を含みません。

- **不明なキー**。`[math]` に `rendrer = "katex"` と書くと、`E0002` と `reason = "unknown_field"` が返ります。キーを `renderer` に直します。すでに同じキーがあれば、値を確認して一つにまとめます。候補が一つに絞れない場合はテーブル名を確認してください。
- **見出しの不一致**。章の見出しが `# 微分` で設定が `title = "極限"` の場合、`E0105` と `reason = "title_mismatch"` が返ります。主位置は Markdown を、`related` と `related_positions` は設定ファイル内のタイトルを示します。見出しレベルと ID を保ったまま、片方のタイトルをもう片方に合わせてください。

編集後に `texel check` を再実行します。Texel は原稿を書き換えません。ほかの診断では `reason` と `related_positions` が省略されることがあります。

## コード一覧

| コード | 確認と対処 |
|---|---|
| `E0001` | 対応機能と組み込みテーマを確認します。 |
| `E0002` | 引数、設定の版、必須項目、相対パス、出力先の重複を確認します。BibTeX、CSL、Notebook の形式も確認します。 |
| `E0003` | 権限、ファイルの有無、UTF-8、リンク、一時出力先、プレビューのポートを確認します。 |
| `E0101` | ブロック、数式、属性、参照式を閉じます。 |
| `E0102` | 重複した属性や参照引数を除きます。 |
| `E0103` | ブロックの内容、属性名、型、必須値を確認します。 |
| `E0104` | 独自ブロックをリストや引用の外に移します。 |
| `E0105` | 見出しと ID を設定に合わせます。v2 は章が H1、節が H2 です。階層を飛ばさないでください。 |
| `E0106` | 読み込みのパス、重複、循環、階層を確認し、128 段を超える入れ子を減らします。 |
| `E0201` | 参照先の存在、作品の指定、グラフの ID を確認します。 |
| `E0202` | 関連位置を見て重複 ID と参照を変更します。 |
| `E0204` | 証明の対象には証明可能な命題を指定します。 |
| `E0205` | 番号だけの参照には採番済みの対象が必要です。代わりに表示文を指定できます。 |
| `E0206` | 小文字の有効な ID を使い、予約接頭辞 auto- を避けます。 |
| `W0203` | ID の接頭辞を対象の種類に合わせます。 |
| `W0601` | 明示した依存関係の循環を確認します。 |
| `E0301` | カウンターの所属、範囲に必要な変数、表示番号の重複を確認します。 |
| `E0401` | 登録した文献に該当するキーがあるか確認します。 |
| `E0402` | ファイルをまたいで重複する文献キーを直します。 |
| `E0501` | Notebook の内容とパスを再確認してから実行を許可します。 |
| `E0502` | Python ワーカー、カーネル、例外、制限時間、プロセス権限を確認します。 |
| `E0505` | 出力を 1 件 32 MiB、Notebook 全体で 128 MiB 以内にします。 |
| `W0501` | raw セルは実行されず、テキストとして表示されます。 |
| `W0502` | 非対応のウィジェットを保存済みの静的出力に置き換えます。 |
| `E0701` | 幅（1～100%）、配置、間隔（0～64px）、領域を確認します。columns と layout は一方だけ指定します。 |
| `E0702` | 画像パス、添付名、拡張子を確認します。動画はパス、MP4 または WebM のヘッダー、ポスター画像を確認します。SVG から禁止された DOCTYPE、ENTITY などを除きます。 |

内蔵 CSL ロケールの読み込みで E0002 が出た場合は、Texel のインストールを確認し、同じ原稿で再実行してください。
