# 02 プロジェクト構成と `texel.config.ts`

[简体中文](../02-project.md) · [English](../en/02-project.md) · **日本語**

Texel v2 では TOML マニフェストや `\include` を廃止し、プロジェクト直下の `texel.config.ts` と Markdown + YAML Frontmatter のディレクトリ規約だけで構成します（詳細は [CONFIG_SPEC](../../spec/CONFIG_SPEC.md)）。

## ディレクトリ規約

- **ブログ**：`blogs/<slug>/index.md` — Frontmatter の `title` と本文唯一の `#` 見出しが一致している必要があります（不一致は `E0105`）。
- **書籍（Part なし）**：`books/<slug>/index.md` に `chapters: [ch01.md, ...]` を列挙します。
- **書籍（Part あり）**：`books/<slug>/index.md` に `parts: [part1, ...]` を列挙し（`chapters` と排他）、各 `books/<slug>/<part>/index.md` に `chapters: [...]` を列挙します。
- **単一ファイル章**：1 章 = 1 ファイル（`*.md` または `*.ipynb`、画像は同階層 `assets/`）。`#` が章見出し、`##` が節見出しです。
- **About ページ**：`about/index.md` または `about.md`。

```ts
import { defineConfig } from 'texel';

export default defineConfig({
  site: { title: '数学ノート', output: 'dist' },
  i18n: { defaultLocale: 'ja' },
  theme: {
    colorScheme: 'system',
    fontFamily: 'sans',
    table: { style: 'three-line' },
    code: { theme: { light: 'github-light', dark: 'github-dark' } },
  },
  math: { renderer: 'mathjax', mode: 'static', macros: { RR: '\\mathbb{R}' } },
  bibliography: { sources: ['references.bib'] },
});
```

`texel dev` 実行中に `theme.*` / `site.*` / `i18n.*` などフロントエンド設定のみを変更した場合は Rust エンジンをスキップして高速再描画されます。
