import { h } from 'texel';
import { defineTheme } from 'texel/theme';

// Deterministic contour lines. The illustration needs no external image or runtime.
function horizon() {
  return h('svg', { viewBox:'0 0 540 330', fill:'none', 'aria-hidden':true },
    h('circle', {cx:338, cy:123, r:76, fill:'#ea754a'}),
    h('path', {d:'M0 150 C125 41 224 240 350 137 S489 127 540 122 V330 H0 Z', fill:'var(--tx-bg)'}),
    ...Array.from({length:34}, (_, i) => {
      const y = 150 + i * 4.7;
      const d = `M0 ${y} C125 ${y-109+i*4} 224 ${y+90-i*3} 350 ${y-13} S489 ${y-23+i*2} 540 ${y-28}`;
      return h('path', {key:i, d, stroke:'currentColor', strokeWidth:1.35});
    }),
  );
}

const schema = {
  '~standard': {
    version: 1 as const,
    vendor: 'soundings',
    validate: (value: unknown) => ({ value: value ?? {} }),
  },
};

export default defineTheme({
  apiVersion: 2,
  id: 'soundings',
  displayName: 'Soundings',
  kind: 'layout',
  schema,
  stylesheet: new URL('./theme.css', import.meta.url),
  render: () => ({
    colorScheme: 'light',
    tokens: { accent:'#00695c', bg:'#faf8f1', fg:'#143c39', 'motion-duration':'290ms' },
    darkTokens: { accent:'#76e3c1', bg:'#102623', fg:'#e8f3ed' },
    slots: {
      home: ({site, href, children}) => h('div', {'data-edition':'01'},
        h('header', {className:'tide-cover'},
          h('div', null,
            h('small', null, 'SOUNDINGS　 /　 VOL. 01'),
            h('h1', null, site.subtitle),
            h('p', null, site.description),
            h('a', {'data-first-chapter':'', href:href('books/tides/chapters/ch-shore.html')}, '开始阅读　→')),
          horizon()),
        children),
      chapter: ({children}) => h('div', {className:'tide-chapter'}, children),
    },
    components: {
      callout: ({block, children}) => h('div', {'data-observation':block.callout_kind}, children),
      table: ({children}) => h('div', {'data-log-table':''},
        h('small', null, 'FIELD LOG　 /　 观测记录'), children),
    },
  }),
});
