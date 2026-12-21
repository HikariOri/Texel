import { defineConfig } from 'texel';

const pages = process.env.TEXEL_PAGES_URL ? new URL(process.env.TEXEL_PAGES_URL) : undefined;

export default defineConfig({
  site: {
    title: 'Texel',
    subtitle: 'Texel 排版实验室',
    description: '对照 Markdown 源码与排版效果，切换主题阅读数学、代码与图形学札记。',
    logo: 'assets/logo.svg',
    banner: 'assets/banner.svg',
    url: pages?.origin ?? 'https://example.org',
    base: pages?.pathname,
    license: 'CC-BY-4.0',
    footer: '© 2026 林知 · 用 Texel 编写',
    profile: {
      name: '林知',
      location: '上海',
      bio: '用代码画出数学，写下图形背后的原理。',
      avatar: 'assets/profile.jpg',
      stats: true,
      social: [
        { name: 'GitHub', icon: 'github', url: 'https://github.com/HikariOri/Texel' },
        { name: '邮箱', icon: 'mail', url: 'mailto:notes@example.org' },
        { name: '项目二维码', icon: 'qrcode', qrcode: 'assets/project.png' },
      ],
    },
    output: 'dist',
  },
  i18n: {
    defaultLocale: 'zh-CN',
    locales: { 'zh-CN': { env: { technique: '技巧' } } },
  },
  theme: {
    preset: 'github',
    categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' },
    switcher: true,
    exampleBook: 'syntax',
    previewSource: 'auto',
    previewIds: false,
    showRelations: true,
    code: { lineNumbers: true },
    table: { style: 'three-line' },
  },
  math: {
    renderer: 'katex',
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
