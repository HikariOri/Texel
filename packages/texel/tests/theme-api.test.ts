import test from 'node:test';
import assert from 'node:assert/strict';
import { ConfigError, extractEngineConfig, h, validateAndNormalizeConfig } from '../dist/index.js';
import { defineTheme } from '../dist/theme-api.js';
import { validatePlan } from '../dist/theme.js';

const passthrough = {
  '~standard': { version: 1 as const, vendor: 'test', validate: (value: unknown) => ({ value: value ?? {} }) },
};

test('v2 defineTheme accepts typed slots, components, colorScheme and code options without leaking into Rust', () => {
  const theme = defineTheme({
    apiVersion: 2,
    id: 'water',
    displayName: 'Water',
    kind: 'layout',
    schema: passthrough,
    stylesheet: new URL('./water.css', import.meta.url),
    render: () => ({
      colorScheme: 'dark',
      code: { theme: { light: 'github-light', dark: 'github-dark' }, lineNumbers: true },
      tokens: { accent: '#005533' },
      darkTokens: { '--tx-accent': '#90efd4' },
      slots: { home: ({ href, site }) => h('a', { href: href('books/index.html') }, site.title) },
      components: {
        callout: ({ block, children }) => h('section', { 'data-kind': block.callout_kind }, children),
        quote: ({ block, renderBlocks }) => h('blockquote', null, renderBlocks(block.body)),
      },
    }),
  });
  const config = validateAndNormalizeConfig({ theme });
  assert.equal(config.theme.preset, 'water');
  assert.equal(config.theme.extensions.length, 1);
  assert.deepEqual(extractEngineConfig(config), extractEngineConfig(validateAndNormalizeConfig({})));
});

test('malformed plans and legacy v1 theme objects fail validation', () => {
  const fail = (field: string): never => { throw new ConfigError({ code: 'E0002', severity: 'error', key: 'invalid_config_value', params: { field }, fallback_message: field }); };
  for (const badPlan of [
    { tokens: { fg: 'black; }' } },
    { darkTokens: { fg: 1 } },
    { tokens: [] },
    { colorScheme: 'auto' },
    { code: { lineNumbers: 'yes' } },
    { code: { theme: { other: 'x' } } },
    { slots: { missing: () => null } },
    { components: { table: false } },
    { components: { unknown: () => null } },
  ]) {
    assert.throws(() => validatePlan(badPlan as never, fail), ConfigError);
  }
  for (const legacy of [
    { apiVersion: 1, id: 'sample', css: '.a{}' },
    { preset: 'github', switcher: true },
    { slots: { home: () => null } },
    { table: { style: 'normal' } },
  ]) {
    assert.throws(() => validateAndNormalizeConfig({ theme: legacy }), ConfigError);
  }
});
