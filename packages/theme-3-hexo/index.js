import { readFileSync } from 'node:fs';

export default {
  apiVersion: 1,
  id: '3-hexo',
  preset: '3-hexo',
  presetCss: readFileSync(new URL('./theme.css', import.meta.url), 'utf8'),
};
