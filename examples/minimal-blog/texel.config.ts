import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: '欧拉恒等式',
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
