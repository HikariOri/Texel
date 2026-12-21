import { defineConfig } from 'texel';
import playground from './themes/demo';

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
    footer: '© 2026 Yao J. · Built with Texel',
    profile: {
      name: 'Yao J.',
      location: 'Shenzhen, China',
      bio: 'Game programmer (10+ yrs). Worked on RE Engine & Unreal at Epic Games Japan. Now making UE plugins like KawaiiPhysics, blogging, and speaking at eve年的哈师大',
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
  theme: playground,
  reader: {
    exampleBook: 'syntax',
    showRelations: true,
    code: { lineNumbers: true },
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
