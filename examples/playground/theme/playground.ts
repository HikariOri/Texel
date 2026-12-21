import type { ThemeConfig } from 'texel';

export default {
  preset: 'github',
  switcher: true,
  exampleBook: 'syntax',
  showRelations: true,
  code: { lineNumbers: true },
  categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' },
} satisfies ThemeConfig;
