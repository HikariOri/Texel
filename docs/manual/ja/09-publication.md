# 09 書籍・ブログ・複数作品の公開

[简体中文](../09-publication.md) · [English](../en/09-publication.md) · **日本語**

単一の Texel v2 プロジェクト内に複数の書籍（`books/<slug>/index.md`）、ブログ記事（`blogs/<slug>/index.md`）、About ページ（`about/index.md`）を自由に混在できます。

```bash
pnpm create texel my-site
pnpm texel new book analysis --parts
pnpm texel new chapter analysis/part-1/ch01
pnpm texel new blog hello-texel
```

作品間は `@ref(<work-id>::<id>)` で相互参照でき、被参照リンク・ホバープレビュー・ナレッジグラフが自動生成されます。サンプルは [examples/README.ja.md](../../examples/README.ja.md) を参照してください。

## カテゴリー、シリーズとプロフィール

カテゴリーは親から子への単一のパスです。シリーズは番号順で、未指定の記事は後に並びます。固定表示はブログ一覧のみです。description は summary の別名です。toc は目次の表示を制御し、comments は設定のみを保存します。既存の links に加え、公開用の URL またはローカルの QR 画像を指定できます。

~~~markdown
---
title: Rotation
date: 2026-04-10
categories: [Math, Geometry]
tags: [Matrices]
series: Linear Algebra
seriesOrder: 1
description: Rotating a unit vector
cover: assets/orbit.svg
pinned: true
toc: false
comments: false
---
# Rotation
~~~

~~~ts
export default {
  site: {
    url: 'https://example.org',
    description: 'Notes on geometry',
    profile: {
      name: 'Lin',
      location: 'Shanghai',
      avatar: 'assets/avatar.svg',
      avatarShape: 'rounded',
      stats: true,
      social: [
        { name: 'Email', icon: 'mail', url: 'mailto:lin@example.org' },
        { name: 'QR', icon: 'qrcode', qrcode: 'assets/project.png' },
      ],
    },
  },
};
~~~
