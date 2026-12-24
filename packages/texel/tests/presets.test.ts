import test from 'node:test';
import assert from 'node:assert/strict';
import { ConfigError, extractEngineConfig, validateAndNormalizeConfig } from '../dist/config.js';
import { defineThemeSet } from '../dist/theme-api.js';
import github from '../dist/themes/github.js';
import { themePresets } from '../dist/types.js';

test('theme names select only bundled presets and reject legacy v1 theme objects', () => {
  for (const preset of Object.keys(themePresets)) {
    const named = validateAndNormalizeConfig({theme:preset});
    assert.equal(named.theme.preset, preset);
    assert.equal(named.theme.switcher, false);
    assert.deepEqual(extractEngineConfig(named),extractEngineConfig(validateAndNormalizeConfig({})));
  }
  for (const theme of ['', 'GitHub', 'default', 'constructor', '__proto__', './theme', '@texel/theme-folio', false, [], null,
    {preset:'github'}, {switcher:true}, {fontFamily:'serif'}, {tokens:{accent:'#0969da'}}, {apiVersion:1,id:'legacy'}]) {
    assert.throws(()=>validateAndNormalizeConfig({theme}),ConfigError);
  }
});

test('GitHub is the default layout, top-level reading options and graph.enabled default cleanly', () => {
  const plain = validateAndNormalizeConfig({});
  assert.equal(plain.theme.preset, 'github');
  assert.equal(plain.theme.switcher, false);
  assert.equal(plain.theme.colorScheme, 'system');
  assert.equal(plain.theme.code.lineNumbers, false);
  assert.equal(plain.exampleBook, undefined);
  assert.equal(plain.previewSource,'auto');
  assert.equal(plain.previewIds,false);
  assert.equal(plain.showRelations,false);
  assert.equal(plain.graph.enabled,false);
  assert.equal(plain.graph.maxLocalNodes,300);

  for (const previewSource of ['never','always'] as const) {
    const config=validateAndNormalizeConfig({previewSource,previewIds:true,showRelations:true,graph:{enabled:true}});
    assert.equal(config.previewSource,previewSource);
    assert.equal(config.previewIds,true);
    assert.equal(config.showRelations,true);
    assert.equal(config.graph.enabled,true);
    assert.deepEqual(extractEngineConfig(plain),extractEngineConfig(config));
  }
  const examples = validateAndNormalizeConfig({exampleBook: 'syntax'});
  assert.equal(examples.exampleBook, 'syntax');
  assert.deepEqual(extractEngineConfig(plain), extractEngineConfig(examples));

  const set = validateAndNormalizeConfig({ theme: defineThemeSet({ initial: github, alternatives: ['folio'] }) });
  assert.equal(set.theme.preset, 'github');
  assert.equal(set.theme.switcher, true);
  assert.deepEqual(extractEngineConfig(plain), extractEngineConfig(set));

  const fixed = validateAndNormalizeConfig({theme: 'folio'});
  assert.equal(fixed.theme.preset, 'folio');
  assert.equal(fixed.theme.switcher, false);
  assert.deepEqual(extractEngineConfig(plain), extractEngineConfig(fixed));

  for (const bad of [
    {reader:{}}, {previewSource:'bad'}, {previewIds:1}, {showRelations:'false'},
    {exampleBook:'../syntax'}, {exampleBook:''}, {exampleBook:true},
    {graph:{enabled:'yes'}}, {graph:{unknown:true}},
  ]) {
    assert.throws(() => validateAndNormalizeConfig(bad), ConfigError);
  }
});
