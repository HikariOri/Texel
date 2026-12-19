# 09 Books, Blogs & Multi-Work Publishing

[简体中文](../09-publication.md) · **English** · [日本語](../ja/09-publication.md)

A single Texel v2 project can combine any number of books, blog posts, and an about page with zero TOML manifests.

## Layout & Authoring Commands

```bash
pnpm create texel my-site
pnpm texel new book analysis --parts
pnpm texel new part analysis/calculus
pnpm texel new chapter analysis/calculus/ch01
pnpm texel new chapter analysis/calculus/lab --notebook
pnpm texel new blog hello-texel
```

- Books live under `books/<slug>/index.md` (`parts: [...]` or `chapters: [...]`, mutually exclusive; optional `appendices: [...]`).
- Blogs live under `blogs/<slug>/index.md` (frontmatter `title` must match `#` H1).
- Cross-work references work via `@ref(<work-id>::<id>)` and automatically populate backlinks, hover previews, and the site-wide Knowledge Graph.

See [examples/README.en.md](../../examples/README.en.md) for all four migrated v2 examples (`minimal-book`, `minimal-blog`, `textbook`, `site`).

## Categories, series and profile

Use one root-to-leaf category path. Numbered articles come first in a series. Pinning changes only the blog feed. Use description as an alias for summary. The toc flag controls the outline. Comments only records a preference and loads no scripts. Keep existing profile links and add social URLs or local QR images. Only provide public information.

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

## Publish feeds and share links

Set `url: 'https://example.org'` and `base: '/notes/'` under `site` in `texel.config.ts` for canonical URLs, Open Graph and link copying. If copying fails, copy the selected URL manually. Set `license: 'CC-BY-4.0'` only if you want that license displayed on all public posts.

Once a public post has a `date`, the blog sidebar links to `/notes/rss.xml` and `/notes/atom.xml`. Undated posts remain readable. The sidebar totals blog words and reading time. Enable `profile.stats` for site totals on the homepage. Article footers show chronological neighbors and recommendations based on shared tags and categories.
