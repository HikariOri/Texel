import test from 'node:test';
import assert from 'node:assert/strict';
import { ConfigError, extractEngineConfig, validateAndNormalizeConfig } from '../dist/config.js';

test('presets are opt-in and never sent to the engine', () => {
  const plain = validateAndNormalizeConfig({});
  assert.equal(plain.theme.preset, undefined);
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
  assert.equal(reader.theme.preset, 'folio');
  const fixed = validateAndNormalizeConfig({theme: {preset: 'github'}});
  assert.equal(fixed.theme.preset, 'github');
  assert.equal(fixed.theme.switcher, false);
  assert.deepEqual(extractEngineConfig(plain), extractEngineConfig(reader));
  assert.deepEqual(extractEngineConfig(plain), extractEngineConfig(fixed));
  for (const theme of [{preset:'unknown'}, {preset:'__proto__'}, {preset:['github']}, {switcher:'true'},
    {previewSource:'bad'}, {previewIds:1}, {showRelations:'false'},
    {exampleBook:'../syntax'}, {exampleBook:''}, {exampleBook:true}]) {
    assert.throws(() => validateAndNormalizeConfig({theme}), ConfigError);
  }
});
