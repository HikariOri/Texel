import { defineConfig } from 'texel';
import theme from './theme';

export default defineConfig({
  site: {
    title: '潮汐手记',
    subtitle: '沿岸观测笔记',
    description: '记录潮位的起伏，读懂海岸的时间。',
    footer: '潮汐手记　／　独立观测笔记 · 示例数据',
  },
  i18n: { defaultLocale: 'zh-CN' },
  theme,
  math: { renderer: 'katex' },
});
