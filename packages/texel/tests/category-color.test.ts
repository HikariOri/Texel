import assert from 'node:assert/strict';
import test from 'node:test';
import { validateAndNormalizeConfig } from '../dist/config.js';
import github from '../dist/themes/github.js';
import { categoryColor } from '../dist/themes/github/category-color.js';

test('category colors are stable across ordering and normalized names', () => {
  const config = validateAndNormalizeConfig({theme:github.configure({categoryColors:{' Café ': '#123abc'}})});
  const colors = config.theme.github?.categoryColors;
  assert.equal(categoryColor('Cafe\u0301',colors),'#123abc');
  assert.equal(categoryColor('数学',colors),'#0969da');
  assert.equal(categoryColor(undefined,colors),'#8b949e');
  assert.equal(categoryColor(' 数学 '),'#0969da');
  assert.match(categoryColor('constructor'),/^#[0-9a-f]{6}$/);
});

test('category mappings require unambiguous names and six-digit hex colors', () => {
  for (const categoryColors of [null,[],{' ':'#123456'},{a:'red'},{a:'#123456',' a ':'#654321'}]) {
    assert.throws(()=>validateAndNormalizeConfig({theme:github.configure({categoryColors} as never)}),/categoryColors/);
  }
});
