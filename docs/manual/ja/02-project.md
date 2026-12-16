# 02 プロジェクトの設定

[简体中文](../02-project.md) · [English](../en/02-project.md) · **日本語** · [目次](README.md)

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
