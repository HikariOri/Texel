import { defineConfig } from 'texel';

const pages = process.env.TEXEL_PAGES_URL ? new URL(process.env.TEXEL_PAGES_URL) : undefined;

export default defineConfig({
  site: {
    url: pages?.origin,
    base: pages?.pathname,
    nav: pages ? [
      { label: '首页', href: 'index.html' },
      { label: '书籍', href: 'books/index.html' },
      { label: '标签', href: 'tags/index.html' },
      { label: 'Playground', href: 'playground/index.html' },
    ] : 'auto',
    title: 'Texel',
    subtitle: '把 Markdown 与 Jupyter Notebook 编译成可交叉引用的数学笔记站点',
    output: 'dist',
    logo: 'assets/favicon.svg',
    footer: '© 2026 Texel contributors · MIT License',
  },
  i18n: {
    defaultLocale: 'zh-CN',
  },
  theme: {
    preset: 'github',
    table: { style: 'three-line' },
  },
  math: {
    renderer: 'katex',
    strict: true,
    macros: {
      RR: '\\mathbb{R}',
      NN: '\\mathbb{N}',
      ZZ: '\\mathbb{Z}',
      eps: '\\varepsilon',
    },
  },
  bibliography: {
    sources: ['references.bib'],
  },
  graph: {
    maxLocalNodes: 300,
  },
  environments: {
    technique: {
      numbered: true,
      counter: 'theorem',
      attributes: {
        difficulty: { type: 'string', required: false },
      },
    },
  },
});
