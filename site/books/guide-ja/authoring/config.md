---
id: ch-config
---

# 設定、書籍と記事の公開

@ref(guide::ch-config, text="简体中文") · @ref(guide-en::ch-config, text="English") · 日本語

Texel v2 では従来の TOML マニフェストと `\include` を廃止し、単一の TypeScript 設定ファイル（`texel.config.ts`）と標準の Markdown YAML Frontmatter でプロジェクトを構成します。パスはプロジェクトルート内の相対指定のみ許可され、`..` やシンボリックリンクは禁止です（`notebook.python` のみ絶対パス可）。

## 最小の書籍

プロジェクトに次の三つの UTF-8 ファイルを用意し、`pnpm exec texel check`、`pnpm exec texel build` の順に実行します。`dist/books/analysis/chapters/ch-limits.html` で式 (1.1) を確認できます。実例は `examples/minimal-book` を参照してください。

```ts
// texel.config.ts
import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: '数学ノート',
    output: 'dist',
  },
  math: {
    renderer: 'katex',
  },
});
```

```markdown
<!-- books/analysis/index.md -->
---
id: analysis
title: 数学ノート
chapters:
  - limits.md
---
```

```markdown
<!-- books/analysis/limits.md -->
---
id: ch-limits
---

# 極限

## 数列の極限 {#sec-sequence}

$$
\lim_{n\to\infty}\frac{1}{n}=0
$$ {#eq-limit}
```

## ルート設定（`texel.config.ts`）

書籍は `books/<slug>/index.md`、ブログ記事は `blogs/<slug>/index.md` から自動で検出されます。見た目、表スタイル、数式レンダラー、コードハイライト、i18n はすべて `texel.config.ts` で管理します。

| 項目 | 型 | 既定値 | 用途 |
|---|---|---|---|
| `site.title` | 文字列 | 必須 | サイト名 |
| `site.description` | 文字列 | — | サイトの説明 |
| `site.output` | パス | `dist` | 出力先ディレクトリ |
| `site.logo` / `site.banner` | パス | — | サイトロゴとバナー |
| `site.footer` | 文字列 | — | 全ページに表示するフッター文 |
| `site.about` | `{ path, title? }` | — | `about/index.html` として出力する `.md` |
| `site.profile` | オブジェクト | — | 管理者 `name`・`bio`・`avatar`・外部 `links` |
| `site.nav` | 配列 | `[]` | 任意のカスタム上部ナビ項目（`label`, `href`） |
| `i18n.defaultLocale` | 文字列 | `'zh-CN'` | サイト全体の UI ロケール |
| `theme` | 文字列または v2 テーマ | `'github'` | 組み込み ID、`github.configure({ colorScheme, lineNumbers, ... })`、または `defineThemeSet(...)`。表とコードの見た目は各テーマが管理します |
| `previewSource` / `previewIds` / `showRelations` | トップレベル項目 | `'auto'` / `false` / `false` | 相互参照プレビューの出典表示・ID 表示・関連リンク表示 |
| `math.renderer` | 文字列 | `'mathjax'` | `'katex'` または `'mathjax'`（ローカル資産を使用） |
| `math.strict` | 真偽値 | `true` | KaTeX の厳格チェック |
| `math.macros` | Record | `{}` | 英字キーから TeX 定義へのマップ |
| `bibliography.sources` | 文字列配列 | `[]` | `.bib` ファイルのパス |
| `bibliography.style` | 文字列 | `'gb-t-7714-2015-numeric'` | `'apa'`、`'ieee'`、ローカル `.csl` パスも可 |
| `bibliography.scope` | 文字列 | `'book'` | `'book'` または `'chapter'` |
| `graph.enabled` | 真偽値 | `false` | `true` にすると `graph.html`・グラフデータ・ナビ項目を生成 |
| `graph.maxLocalNodes` | 整数 | `300` | 局所グラフの上限ノード数 |

CLI 引数（`--renderer`、`--output`）は実行時に `texel.config.ts` を上書きします。

## 採番

`numbering.part` の既定は `'roman'`（または `'arabic'`）、`numbering.chapter` は `'global'` です。`numbering.counters` でカウンターごとの `scope`（`'book' | 'part' | 'chapter' | 'section'`）、`format`（`{n}` 必須）、`members` を上書きできます：

```ts
numbering: {
  counters: {
    equation: {
      scope: 'section',
      format: '{chapter}.{section}.{n}',
      members: ['equation'],
    },
  },
},
```

| カウンター | 既定の範囲 | 対象 |
|---|---|---|
| `theorem` | `section` | `definition`, `theorem`, `lemma`, `corollary`, `proposition`, `axiom`, `conjecture`, `property`, `identity` |
| `example` | `section` | `example`, `counterexample` |
| `exercise` | `section` | `exercise` |
| `equation` | `chapter` | `equation` |
| `figure` | `chapter` | `figure`, `figure-group` |
| `table` | `chapter` | `table` |
| `algorithm` | `chapter` | `algorithm` |

`$$ {#eq-skip numbered=false}` で閉じると、番号を消費せずにその式だけ番号を省けます。

## 書籍：部（Part）あり／なしの構成

書籍は `books/<slug>/index.md` に配置し、章ごとに 1 ページを生成します。`parts` と `chapters` はどちらか一方のみ宣言できます（排他）：

- **部あり**：書籍の `index.md` に `parts: [part-a/index.md, part-b/index.md]` を書き、各部の `index.md` に `id`、`title`、`chapters: [...]` を記述します。
- **部なし**：書籍の `index.md` に直接 `chapters: [...]` を記述します。
- **付録**：書籍の `index.md` に任意の `appendices: [...]` を指定すると `A`, `B`, ... と採番されます。

各章は単一の `.md` または `.ipynb` ファイル（画像は同階層の `assets/` に配置）とし、`#`（H1）が章タイトル、`##`（H2）が節タイトルになります。章の Frontmatter の `title` は省略可能ですが、書いた場合は `#` と一致させる必要があります（`E0105`）。

## ブログ記事

各ブログ記事は `blogs/<slug>/index.md` に置き、Hexo 風の YAML Frontmatter（`id`、`title`、`date`、`updated`、`authors`、`tags`、`summary`、`cover`）を記述します。`title` は必須で、最初の `#` 見出しと完全一致させる必要があります（`E0105`）。記事は `date` の降順で並びます。

## Notebook 既定値と独自環境

`notebook`（`python`、`kernelName`、`timeoutSec`、`totalTimeoutSec`、`echo`、`output`、`eval`、`warning`、`cache`、`inputs`）と宣言的な `environments` も `texel.config.ts` に記述します：

```ts
environments: {
  technique: {
    title: '手法',
    counter: 'theorem',
    numbered: true,
    attributes: {
      difficulty: { type: 'string', required: false },
    },
  },
},
```

## 選択公開

```sh
pnpm exec texel build --project examples/site
pnpm exec texel build --project examples/site --book algebra
pnpm exec texel build --project examples/site --blog svd
pnpm exec texel build --project examples/site --all-blogs --output dist/selected
```

書籍と記事の作品 ID は重複させません。同一作品内は `@thm-spectral`、別作品は `@ref(algebra::thm-spectral)` で参照します。
