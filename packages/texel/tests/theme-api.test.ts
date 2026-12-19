import test from 'node:test';
import assert from 'node:assert/strict';
import { ConfigError, defineTheme, extractEngineConfig, h, validateAndNormalizeConfig } from '../dist/index.js';
import type { ThemeConfig } from '../dist/index.js';

test('v1 accepts typed slots and narrows components without leaking into the engine', () => {
  const theme = defineTheme({
    apiVersion: 1, id: 'water', css: '.water { color: var(--tx-accent) }',
    tokens: {accent:'#005533'}, darkTokens: {'--tx-accent':'#90efd4'},
    slots: { home: ({href, site}) => h('a', {href:href('books/index.html')}, site.title) },
    components: {
      callout: ({block,children}) => h('section', {'data-kind':block.callout_kind}, children),
      quote: ({block,renderBlocks}) => h('blockquote', null, renderBlocks(block.body)),
    },
  });
  const config = validateAndNormalizeConfig({theme});
  assert.equal(config.theme.slots?.home, theme.slots?.home);
  assert.equal(config.theme.components?.callout, theme.components?.callout);
  assert.deepEqual(extractEngineConfig(config), extractEngineConfig(validateAndNormalizeConfig({})));
});

test('malformed theme definitions fail at config time', () => {
  for (const partial of [
    {apiVersion:2}, {id:'../theme'}, {id:''}, {css:2}, {css:'@import "style.css"'},
    {presetCss:'body{}'}, {css:'body{background:url(https://example.org)}'},
    {tokens:{fg:'black; }'}}, {darkTokens:{fg:1}}, {tokens:[]},
    {slots:{missing:()=>null}}, {components:{table:false}}, {components:{unknown:()=>null}},
  ]) {
    const theme = {apiVersion:1, id:'sample', ...partial} as ThemeConfig;
    assert.throws(() => validateAndNormalizeConfig({theme}), ConfigError);
  }
  assert.throws(() => validateAndNormalizeConfig({theme:{slots:{home:()=>null}}}), ConfigError);
});
