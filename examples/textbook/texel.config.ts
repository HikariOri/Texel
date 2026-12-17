import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: '数学笔记',
    subtitle: '分析与代数选讲',
    output: 'dist',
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
    macros: {
      RR: '\\mathbb{R}',
      NN: '\\mathbb{N}',
      eps: '\\varepsilon',
    },
  },
  bibliography: {
    sources: ['references.bib'],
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
