import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: 'Texel',
    subtitle: '把 Markdown 与 Jupyter Notebook 编译成可交叉引用的数学笔记站点',
    output: 'dist',
    logo: 'assets/logo.svg',
    footer: '© 2026 Texel contributors · MIT License',
  },
  i18n: {
    defaultLocale: 'zh-CN',
  },
  theme: {
    table: { style: 'three-line' },
  },
  math: {
    renderer: 'katex',
    mode: 'static',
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
