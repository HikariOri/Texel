import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: '数学札记',
    subtitle: '线性代数读书笔记与短文',
    output: 'dist',
    logo: 'assets/logo.svg',
    banner: 'assets/banner.svg',
    footer: '© 2026 林知 · 本站内容采用 CC BY 4.0 许可',
    profile: {
      name: '林知',
      bio: '整理线性代数读书笔记，偶尔写短文。',
      avatar: 'assets/avatar.svg',
      links: [
        { label: 'GitHub', url: 'https://github.com/HikariOri/Texel' },
        { label: '邮箱', url: 'mailto:notes@example.org' },
      ],
    },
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
  },
});
