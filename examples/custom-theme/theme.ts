import { defineTheme, h } from 'texel';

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

export default defineTheme({
  apiVersion: 1,
  id: 'soundings',
  preset: 'folio',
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
  css: `
    .tx-brand-title, .tide-cover h1 { font-family: "Songti SC", SimSun, serif; letter-spacing:.06em }
    [data-edition] { max-width:66rem; margin:auto; padding-inline:5vw; box-sizing:content-box }
    [data-edition] .tx-lead { display:none }
    :root[data-preset] [data-edition] .tx-journal:not(:has(.tx-stories)) {
      max-width:none; width:100%; display:block; margin-top:2rem;
    }
    .tide-cover { display:grid; grid-template-columns:1fr 1.25fr; align-items:center;
      gap:2rem; padding-block:clamp(2rem,6vw,5rem); border-bottom:1px solid var(--tx-accent) }
    .tide-cover svg { width:100%; color:var(--tx-accent) }
    .tide-cover h1 { font-size:clamp(2rem,4.2vw,3.8rem); margin:1.2rem 0 .6rem; line-height:1.3 }
    .tide-cover p { color:var(--tx-muted); margin:0 0 2rem }
    .tide-cover small, [data-log-table] small { font:600 .75rem monospace; letter-spacing:.12em; color:var(--tx-accent) }
    .tide-cover a { display:inline-block; background:var(--tx-accent); color:var(--tx-bg);
      padding:.73rem 1.3rem; border-radius:2px; transition:translate var(--tx-dur-base) var(--tx-ease-out) }
    @media (hover:hover) and (prefers-reduced-motion:no-preference) {
      .tide-cover a:hover { translate:4px 0; text-decoration:none }
    }
    [data-edition] .tx-chapter-link[data-kind] { display:flex; border-top:1px solid var(--tx-border); padding:.85rem 0 }
    .tide-chapter .tx-prose h1 { font-family:"Songti SC",SimSun,serif }
    [data-log-table] { margin:1.5rem 0; font-variant-numeric:tabular-nums }
    [data-log-table] .tx-table-wrap { margin-top:.4rem }
    [data-observation] .tx-callout { border-radius:0; border-inline-start:3px solid var(--tx-accent) }
    @media (max-width:720px) { .tide-cover { grid-template-columns:1fr; gap:1rem } .tide-cover svg { max-height:13rem } }
  `,
});
