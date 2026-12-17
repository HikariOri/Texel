# 09 書籍・ブログ・複数作品の公開

[简体中文](../09-publication.md) · [English](../en/09-publication.md) · **日本語**

単一の Texel v2 プロジェクト内に複数の書籍（`books/<slug>/index.md`）、ブログ記事（`blogs/<slug>/index.md`）、About ページ（`about/index.md`）を自由に混在できます。

```bash
pnpm create texel my-site
pnpm texel new book analysis --parts
pnpm texel new chapter analysis/part-1/ch01
pnpm texel new blog hello-texel
```

作品間は `@{book:<slug>:<id>}`・`@{blog:<slug>:<id>}` または `@ref(<work-id>::<id>)` で相互参照でき、被参照リンク・ホバープレビュー・ナレッジグラフが自動生成されます。サンプルは [examples/README.ja.md](../../examples/README.ja.md) を参照してください。
