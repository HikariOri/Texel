# 01 クイックスタート

[简体中文](../01-quickstart.md) · [English](../en/01-quickstart.md) · **日本語**

## プロジェクト作成

```bash
pnpm create texel my-notes
cd my-notes
pnpm install
pnpm dev
```

生成される Texel v2 構成（`texel.toml` なし）：

```text
my-notes/
  package.json
  texel.config.ts
  books/notes/
    index.md
    ch01-intro.md
  blogs/hello-texel/
    index.md
  about/index.md
```

## 執筆・ビルド・プレビュー

```bash
pnpm texel new book analysis --parts
pnpm texel new chapter analysis/part-1/ch01-limits
pnpm texel new blog hello-math

pnpm check
pnpm build
pnpm preview
```

数式（`katex` / `mathjax` ブラウザーで動的に描画）と Shiki コードハイライトはすべてローカル `pnpm` 依存から完全オフラインで描画されます。
