import type { Selection } from 'texel/theme';

export interface PaperOptions { measure?: number }
declare const paper: Selection<'studio-paper'> & {
  configure(input: PaperOptions): Selection<'studio-paper'>;
};
export default paper;
