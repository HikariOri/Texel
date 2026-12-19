import { readFileSync } from 'node:fs';

export default {
  apiVersion: 1,
  id: 'butterfly',
  preset: 'butterfly',
  presetCss: readFileSync(new URL('./theme.css', import.meta.url), 'utf8'),
};
