import { readFileSync } from 'node:fs';

export default {
  apiVersion: 1,
  id: 'bloom',
  preset: 'bloom',
  presetCss: readFileSync(new URL('./theme.css', import.meta.url), 'utf8'),
};
