import { defineThemeSet } from 'texel/theme';
import github from './github.config';

export default defineThemeSet({
  initial: github,
  alternatives: [
    'folio', 'atlas', 'kami', 'codex', 'bloom', 'frost', 'riso', 'gazette', 'claude',
    'source', 'next', 'butterfly', '3-hexo', 'icarus', 'fluid', 'cactus', 'material',
  ],
});
