import { readFileSync } from 'node:fs';

const stylesheet = new URL('./theme.css', import.meta.url);
const binding = Symbol.for('texel.theme.v2');

export default Object.freeze({
  id: 'butterfly',
  stylesheet,
  css: readFileSync(stylesheet, 'utf8'),
  [binding]: Object.freeze({ definition: 'preset', input: Object.freeze({}) }),
});
