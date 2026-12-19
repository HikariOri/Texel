import { readFileSync } from 'node:fs';

export default {
  apiVersion: 1,
  id: 'claude',
  preset: 'claude',
  presetCss: readFileSync(new URL('./theme.css', import.meta.url), 'utf8'),
};
