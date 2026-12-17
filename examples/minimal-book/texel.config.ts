import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: '数学笔记',
    output: 'dist',
  },
  i18n: {
    defaultLocale: 'zh-CN',
  },
  math: {
    renderer: 'katex',
    mode: 'static',
  },
});
