import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: '数学札记',
    description: '从线性代数到实时渲染的图解笔记。',
    url: 'https://example.org',
    license: 'CC-BY-4.0',
    subtitle: '线性代数读书笔记与短文',
    output: 'dist',
    logo: 'assets/logo.svg',
    banner: 'assets/banner.svg',
    footer: '© 2026 林知 · 本站内容采用 CC BY 4.0 许可',
    profile: {
      name: '林知',
      bio: '整理线性代数读书笔记，偶尔写短文。',
      avatar: 'assets/avatar.svg',
      location: '上海 · 中国',
      avatarShape: 'rounded',
      stats: true,
      social: [
        { name: 'GitHub', icon: 'github', url: 'https://github.com/HikariOri/Texel' },
        { name: '邮箱', icon: 'mail', url: 'mailto:notes@example.org' },
        { name: '项目二维码', icon: 'qrcode', qrcode: 'assets/project.png' },
      ],
    },
  },
  i18n: {
    defaultLocale: 'zh-CN',
  },
  theme: 'github',
  math: {
    renderer: 'mathjax',
  },
  graph: {
    enabled: true,
  },
});
