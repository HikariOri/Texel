---
id: ch-config
---

# 設定、書籍と記事の公開

@ref(guide::ch-config, text="简体中文") · @ref(guide-en::ch-config, text="English") · 日本語

## 最小の書籍

空のディレクトリに次の三つのファイルを順に `texel.toml`、`book.toml`、`limits.md` として UTF-8 で保存します。その場所で `texel check`、`texel build` の順に実行し、`dist/html/chapters/ch-limits.html` で式 (1.1) を確認してください。`examples/minimal-book` は同じ構成の中国語の例です。

```toml
# texel.toml
schema_version = 2

[project]
kind = "book"
title = "数学ノート"

[math]
renderer = "katex"
```

```toml
# book.toml
schema_version = 2

[book]
id = "analysis"
title = "数学ノート"

[[chapters]]
id = "ch-limits"
title = "極限"
source = "limits.md"
```

```markdown
# 極限

## 数列の極限 {#sec-sequence}

$$
\lim_{n\to\infty}\frac{1}{n}=0
$$ {#eq-limit}
```

## ルートの設定ファイル

「—」は省略を表します。必須項目は親の表を宣言した場合に必要です。各設定ファイルのバージョンをそろえてください。パスにはスラッシュ区切りの文字列を使い、記載した設定ファイルを基準にします。本文の画像と Markdown の読み込みは原稿が基準です。プロジェクト外の参照、シンボリックリンク、出力先と原稿・設定・`.texel` の重複を避けてください。設定のパスに `.` や `..` は使えません。Python の実行ファイルには絶対パスを指定できます。

| 項目 | 型 | 既定値 | 用途 |
|---|---|---|---|
| `schema_version` | 整数 | 必須 | init は 1、create は 2 |
| `project.title` | 文字列 | 必須 | 空でないタイトル |
| `project.language` | 文字列 | `zh-CN` | 空欄不可。画面は zh 系で中国語、それ以外で英語 |
| `project.output` | パス | `dist/html` | 全体の出力先 |
| `project.kind` | 文字列 | 必須 | v2 専用。book、blog、project から選択 |
| `project.id` | 文字列 | — | v2 のルート ID |
| `project.description` | 文字列 | — | v2 の紹介文 |
| `appearance.favicon` | パス | — | タブのアイコン |
| `appearance.logo` | パス | — | サイトロゴ |
| `appearance.banner` | パス | — | ヘッダー画像 |
| `profile.name` | 文字列 | 必須 | 空でない管理者名 |
| `profile.bio` | 文字列 | — | 自己紹介の平文 |
| `profile.avatar` | パス | — | プロフィール画像 |
| `profile.links` | 表配列 | `[]` | 外部リンクの一覧 |
| `profile.links.label` | 文字列 | 必須 | 空でないリンク名 |
| `profile.links.url` | 文字列 | 必須 | https://、http://、mailto: のいずれか |
| `footer.text` | 文字列 | 必須 | v2 全ページに表示する空でない平文 |
| `about.path` | パス | 必須 | サイトまたはブログの `about/index.html` を生成する `.md` ファイル |
| `about.title` | 文字列 | 言語別既定 | `[about]` の任意のナビ・見出しタイトル |
| `nav` | 表配列 | `[]` | 任意のカスタム上部ナビ項目（`label` とサイト相対パス／`#アンカー`／`https`・`http`・`mailto` の `href`） |
| `books` | 表配列 | `[]` | v2 サイトの書籍登録順 |
| `books.id` | 文字列 | 必須 | book.id と同じ値 |
| `books.path` | パス | 必須 | 書籍の設定ファイル |
| `blog.path` | パス | 必須 | 登録するブログの設定ファイル |

外観・プロフィール・フッターは v2 の任意設定です。`[profile]` を使えるのはサイトとブログだけです。独立した書籍は同じ階層の `book.toml`、独立したブログは既定で `blog.toml` を読みます。サイトでは `[[books]]` で複数の書籍を、`[blog]` で一つのブログを登録できます。`examples/site/texel.toml` が実例です。

## 設定の優先順位

既定値、ルート、作品、CLI の順に上書きします。v2 の書籍は `book.toml` の最上位に `[math]`、`[theme]`、`[table]`、`[bibliography]`、`[numbering]` を置けます。記事は先頭の四つを `[[articles]]` の下で `[articles.math]` や `[articles.table]` のように設定します。上書きは直下の項目単位です。`macros`、`counters` の表や `sources` の配列は全体を置き換えます。未指定のカウンターは組み込み定義で補います。Notebook、グラフ、独自環境の設定はルートに置きます。

| 項目 | 型 | 既定値 | 用途 |
|---|---|---|---|
| `math.renderer` | 文字列 | `mathjax` | mathjax または katex |
| `math.mode` | 文字列 | `dynamic` | CDN を使う動的表示、または Node.js で組版する static |
| `math.font` | 文字列 | `tex` | MathJax の既定値は v1 が tex、v2 が newcm |
| `math.strict` | 真偽値 | `true` | KaTeX の厳格な検査 |
| `math.macros` | 表 | `{}` | キーは英字、値は TeX 文字列 |
| `theme.name` | 文字列 | `default` | `default`（単一の組み込みテーマ。明暗・書体切替に対応） |
| `table.style` | 文字列 | `three-line` | `three-line`（既定の三線表）または `normal`（枠線とヘッダー背景付きの通常表）。個別の表は `::: table {style="..."}` で上書き可能 |
| `bibliography.sources` | 文字列配列 | `[]` | .bib ファイルのパス |
| `bibliography.style` | 文字列 | `gb-t-7714-2015-numeric` | apa、ieee、単独で使えるローカル .csl も可 |
| `bibliography.scope` | 文字列 | `book` | 書籍全体は book、章単位は chapter |
| `graph.max_local_nodes` | 整数 | `300` | 局所グラフの上限。正の整数 |

## 採番

`numbering.part` は文字列で、既定は `roman`、ほかに `arabic` が使えます。`numbering.chapter` は `global` のみです。`[numbering.counters.名前]` はカウンター全体を置き換えます。文字列 `scope` と `format`、空でない文字列配列 `members` が必須です。重複登録はできません。すべての形式で `{n}` が必要です。`book` はこれだけでよく、`part` は `{part}`、`chapter` は `{chapter}`、`section` は `{chapter}` と `{section}` の両方も必要です。重複や不足は E0301 になります。

| カウンター | 範囲 | 対象 |
|---|---|---|
| theorem | section | definition, theorem, lemma, corollary, proposition, axiom, conjecture, property, identity |
| example | section | example, counterexample |
| exercise | section | exercise |
| equation | chapter | equation |
| figure | chapter | figure, figure-group |
| table | chapter | table |
| algorithm | chapter | algorithm |

### 節ごとに振り直す

章単位の既定形式は `{chapter}.{n}` です。次の例では節単位の既定形式を使います。ソースツリーの `tests/m13/fixtures/equations/texel.toml` にどちらか一方の設定を加え、`texel build --project tests/m13/fixtures/equations` を実行します。

```toml
[numbering.counters.equation]
scope = "section"
format = "{chapter}.{section}.{n}"
members = ["equation"]
```

### 独自の書式

```toml
[numbering.counters.equation]
scope = "chapter"
format = "E{chapter}-{n}"
members = ["equation"]
```

第 1 章の最後の式は既定の 1.3 から 1.2.1 または E1-3 に変わります。`@eq-last` のリンク先は同じです。`$$ {#eq-skip numbered=false}` で閉じると、番号を消費せずその式だけ番号を省けます。括弧は自動で付きます。`aligned` 内の行別採番、開始番号や手動タグの指定には対応していません。記事は単純な連番、付録は A.1、B.1 などの形式です。

## Notebook の既定値

| 項目 | 型 | 既定値 | 用途 |
|---|---|---|---|
| `notebook.python` | 文字列 | `python` | Python のコマンドまたはパス |
| `notebook.kernel_name` | 文字列 | `python3` | 登録済みのカーネル名。英数字、点、ハイフン、下線 |
| `notebook.timeout_sec` | 整数 | `120` | セル単位の制限秒数。正の整数 |
| `notebook.total_timeout_sec` | 整数 | `600` | 全体の制限秒数。正の整数 |
| `notebook.echo` | 真偽値 | `true` | コードを表示 |
| `notebook.output` | 真偽値 | `true` | 出力を表示 |
| `notebook.eval` | 真偽値 | `true` | 実行を許可したときにセルを実行 |
| `notebook.warning` | 真偽値 | `true` | 警告を表示 |
| `notebook.cache` | 真偽値 | `true` | 成功時の出力を再利用 |
| `notebook.inputs` | 文字列配列 | `[]` | キャッシュ判定に含めるルート相対のデータパス |

## 独自の環境

```toml
[math.macros]
RR = "\\mathbb{R}"

[environments.technique]
title = "Method"
counter = "theorem"

[environments.technique.attributes.difficulty]
type = "string"
required = false
```

名前は小文字の英字で始め、英小文字、数字、ハイフンを使います。属性には下線も使えます。予約名と重複しないようにします。`title` は必須の空でない文字列です。`style` は同じ命名規則の文字列で、省略時は環境名になります。任意の `counter` には既存のカウンター名を指定します。`numbered` は真偽値で、カウンターの直接指定またはメンバー登録があれば既定で有効になります。採番にはどちらかの指定が必要です。`attributes` は既定で空の表です。各属性の `type` には `string`、`int`、`bool` のいずれかを文字列で指定します。真偽値 `required` の既定値は false です。

書籍とブログの設定項目は、マニュアルでは公開の章に、オンラインガイドではこの後の節に掲載しています。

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
