import { readFileSync } from 'node:fs';

export default {
  apiVersion: 1,
  id: 'material',
  preset: 'material',
  presetCss: readFileSync(new URL('./theme.css', import.meta.url), 'utf8'),
};
