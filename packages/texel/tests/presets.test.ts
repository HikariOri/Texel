import test from 'node:test';
import assert from 'node:assert/strict';
import { ConfigError, extractEngineConfig, validateAndNormalizeConfig } from '../dist/config.js';
import { themePresets } from '../dist/types.js';

test('theme names select only bundled presets and match v1 configuration', () => {
  for (const preset of Object.keys(themePresets)) {
    const named = validateAndNormalizeConfig({theme:preset});
    assert.deepEqual(named,validateAndNormalizeConfig({theme:{preset}}));
    assert.deepEqual(extractEngineConfig(named),extractEngineConfig(validateAndNormalizeConfig({})));
  }
  for (const theme of ['', 'GitHub', 'default', 'constructor', '__proto__', './theme', '@texel/theme-folio', false, [], null]) {
    assert.throws(()=>validateAndNormalizeConfig({theme}),ConfigError);
  }
});

test('GitHub is the default layout and theme options never reach the engine', () => {
  const plain = validateAndNormalizeConfig({});
  assert.equal(plain.theme.preset, 'github');
  assert.equal(plain.theme.switcher, false);
  assert.equal(plain.theme.exampleBook, undefined);
  assert.equal(plain.theme.previewSource,'auto');
  assert.equal(plain.theme.previewIds,false);
  assert.equal(plain.theme.showRelations,false);
  for (const previewSource of ['never','always'] as const) {
    const config=validateAndNormalizeConfig({theme:{previewSource,previewIds:true,showRelations:true}});
    assert.equal(config.theme.previewSource,previewSource);
    assert.equal(config.theme.previewIds,true);
    assert.equal(config.theme.showRelations,true);
    assert.deepEqual(extractEngineConfig(plain),extractEngineConfig(config));
  }
  const examples = validateAndNormalizeConfig({theme: {exampleBook: 'syntax'}});
  assert.equal(examples.theme.exampleBook, 'syntax');
  assert.deepEqual(extractEngineConfig(plain), extractEngineConfig(examples));
  const reader = validateAndNormalizeConfig({ theme: { switcher: true } });
  assert.equal(reader.theme.preset, 'github');
  const fixed = validateAndNormalizeConfig({theme: {preset: 'folio'}});
  assert.equal(fixed.theme.preset, 'folio');
  assert.equal(fixed.theme.switcher, false);
  assert.deepEqual(extractEngineConfig(plain), extractEngineConfig(reader));
  assert.deepEqual(extractEngineConfig(plain), extractEngineConfig(fixed));
  for (const theme of [{preset:'default'}, {preset:'unknown'}, {preset:'__proto__'}, {preset:['github']}, {switcher:'true'},
    {previewSource:'bad'}, {previewIds:1}, {showRelations:'false'},
    {exampleBook:'../syntax'}, {exampleBook:''}, {exampleBook:true}]) {
    assert.throws(() => validateAndNormalizeConfig({theme}), ConfigError);
  }
});
