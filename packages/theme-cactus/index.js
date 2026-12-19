import { readFileSync } from 'node:fs';

export default {
  apiVersion: 1,
  id: 'cactus',
  preset: 'cactus',
  presetCss: readFileSync(new URL('./theme.css', import.meta.url), 'utf8'),
};
