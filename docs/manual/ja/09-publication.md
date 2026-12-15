# 09 書籍と記事の公開

[简体中文](../09-publication.md) · [English](../en/09-publication.md) · **日本語** · [目次](README.md)

## 公開する形式を選ぶ

書き込み可能なディレクトリで次のコマンドを実行します。最後に `library/dist/html/index.html` が生成されます。

```sh
texel create library --project
texel add book algebra --project library
texel add chapter matrices --book algebra --project library
texel add section spectral --chapter matrices --book algebra --project library
texel add appendix glossary --book algebra --project library
texel add blog svd --project library
texel add blog geometry --project library
texel build --project library
```

独立した作品には次の形式を使います。単独記事は `index.md` から始めます。2 本目の記事を追加するとトップページが一覧になります。記事集では常に一覧が表示されます。

```sh
texel create textbook --book
texel add chapter limits --project textbook
texel add section sequences --chapter limits --project textbook
texel create article --blog --id euler
texel create posts --blog --collection
texel add blog first --project posts
```

### サイトのメタデータ

`examples/site` のファイルを使った設定例です。ルートに次の表を置きます。管理者の情報はトップページに、フッターは全ページに表示されます。書籍ごとに登録を追加し、各書籍の情報は `book.toml` に書きます。

```toml
schema_version = 2
[project]
kind = "project"
title = "Algebra"
language = "en"
[appearance]
logo = "assets/logo.svg"
favicon = "assets/favicon.svg"
banner = "assets/banner.svg"
[profile]
name = "Lin"
bio = "Notes on linear algebra"
avatar = "assets/avatar.svg"
[[profile.links]]
label = "GitHub"
url = "https://github.com/HikariOri/Texel"
[footer]
text = "© 2026 Lin"
[[books]]
id = "algebra"
path = "books/algebra/book.toml"
[blog]
path = "blog/blog.toml"
```

## 書籍の設定項目

v1 の `book.toml` は `schema_version = 1` と空でない `[[parts]]`、`[[parts.chapters]]`、`[[parts.chapters.sections]]` が必須です。書名はプロジェクト名から取ります。v2 は `schema_version = 2` と `[book]` を指定します。空の書籍も公開できます。次のメタデータは v2 用です。

| 項目 | 型 | 既定値 | 用途 |
|---|---|---|---|
| `book.id` | 文字列 | 必須 | 一意の作品 ID |
| `book.title` | 文字列 | 必須 | 空でない書名 |
| `book.subtitle` | 文字列 | — | 副題 |
| `book.authors` | 文字列配列 | `[]` | 著者名の一覧 |
| `book.date` | 文字列 | — | 初版日。引用符で囲んだ YYYY-MM-DD |
| `book.updated` | 文字列 | — | 更新日。同じ書式で初版日以降 |
| `book.description` | 文字列 | — | 紹介文 |
| `book.cover` | パス | — | 表紙 |
| `book.tags` | 文字列配列 | `[]` | 書籍タグ（空文字不可・重複自動除去） |
| `parts` | 表配列 | `[]` | 任意の部を読む順に登録 |
| `chapters` | 表配列 | `[]` | 最上位または各部の章（章単位の `tags` も指定可） |
| `sections` | 表配列 | — | 章を構成する節の一覧 |
| `appendices` | 表配列 | `[]` | 最上位の付録。A、B の順に採番 |

部・章・節・付録は文字列の `id` と `title` が必須です。ID は英小文字で始め、英小文字、数字、下線、ハイフンだけを使います。`auto-` は予約接頭辞です。部には `part-texel-body`、`part-texel-post`、`part-texel-appendices` を使えません。節と付録には `source` で `.md` または `.ipynb` のパスを指定します。同じ原稿を複数箇所に登録できません。旧設定 `book.layout` は削除し、書籍の著者には `authors` を使います。

## 章ごとに 1 ページを作る

最上位に章を並べるか、部を設けるかを選びます。部を使う場合は先に部を作り、`add chapter` に `--part ID` を指定します。各親項目では空でない子の表の一覧と Markdown の `source` の一方を選びます。両方を指定すると E0002 です。次は 2 章からなる部の例です。

```toml
[[parts]]
id = "part-basic"
title = "Basics"
source = "basic/index.md"
```

`basic/index.md` の先頭の H1 は省略できます。指定する場合は部のタイトルと一致させます。読み込めるのは Markdown のみです。指示は行頭から書きます。

```markdown
# Basics

\include{limits/index.md}
\include{continuity.md}
```

章ファイルを変えずに TOML で順序を指定するには、先ほどの部を次の表に置き換えます。

```toml
[[parts]]
id = "part-basic"
title = "Basics"
[[parts.chapters]]
id = "ch-limits"
title = "Limits"
source = "basic/limits/index.md"
[[parts.chapters]]
id = "ch-continuity"
title = "Continuity"
source = "basic/continuity.md"
```

`basic/limits/index.md` には次のように書きます。パスは指示のあるファイルが基準です。節は H2 から始め、節からさらに読み込むことはできません。同じ章に H2 と読み込み指示を混在させたり、指示の後に本文を加えたりしないでください。H1 と本文だけの章も作れます。

```markdown
# Limits {#ch-limits}

\include{sequence.md}
\include{function.md}
```

`sequence.md` に `## Sequences {#sec-sequence}`、`function.md` に `## Functions` と書きます。`basic/continuity.md` は `# Continuity {#ch-continuity}` に続けて本文や H2 を置きます。ID を省くと `ch-<部ID>-<順番>`、`sec-<章ID>-<順番>` が 1 から付きます。並べ替えてもリンクを保つには ID を明記します。`[[chapters.sections]]` の場合、章名は設定から取り、各ファイルは H2 一つで始めます。Notebook の節名は設定から取ります。両方にあるタイトルと ID は一致させます。

## ブログの設定項目

`blog.toml` は `schema_version = 2` を使います。記事は日付の新しい順で、同日は登録順、日付なしは最後です。

| 項目 | 型 | 既定値 | 用途 |
|---|---|---|---|
| `blog.title` | 文字列 | 必須 | 記事一覧の見出し |
| `blog.collection` | 真偽値 | `false` | true なら 1 件でも一覧表示 |
| `articles` | 表配列 | `[]` | 以下の項目を記事ごとに指定 |
| `id` | 文字列 | 必須 | 一意の作品 ID |
| `title` | 文字列 | 必須 | 空でない記事名 |
| `source` | パス | 必須 | Markdown または Notebook |
| `date` | 文字列 | — | 引用符付き YYYY-MM-DD |
| `updated` | 文字列 | — | 更新日。同じ書式で `date` 以降 |
| `authors` | 文字列配列 | `[]` | 著者の一覧 |
| `author` | 文字列 | — | authors の末尾に追加 |
| `summary` | 文字列 | — | 要約 |
| `tags` | 文字列配列 | `[]` | タグ一覧 |
| `cover` | パス | — | カバー画像 |

## 選択公開と移行

```sh
texel build --project examples/site
texel build --project examples/site --book algebra
texel build --project examples/site --blog svd
texel build --project examples/site --blog svd --blog geometry
texel build --project examples/site --all-blogs
```

出力先は順に `dist/html`、`dist/books/algebra`、`dist/articles/svd`、最後の二つは `dist/blog` です。`--output dist/selected` で変更できます。書籍と記事の作品 ID は重複させません。作品内では `@thm-spectral`、別の作品には `@ref(algebra::thm-spectral)` と書きます。検査は登録済みの全作品が対象です。公開対象外のページや検索項目は出力されませんが、**プレビューには本文・画像・数式が含まれ得ます**。共有前に出力全体を確認してください。

v1 の書籍はバックアップ後、両方のバージョンを 2 にします。`[project]` に `kind = "book"` を追加し、書籍の設定に ID とタイトルを持つ `[book]` を加えます。部は維持し、節の H1 は H2 に変更します。下位見出しも H6 を超えない範囲で一段下げ、Notebook の重複見出しを除きます。手書きのリンクを `pages/SECTION.html` から `chapters/CHAPTER.html#SECTION` に直します。自動転送はありません。`check` の後に `build` を実行します。
