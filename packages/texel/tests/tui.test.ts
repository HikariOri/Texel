import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

test('tui rejects pipes without starting a command', () => {
  const result = spawnSync(process.execPath, [fileURLToPath(new URL('../dist/cli.js', import.meta.url)), 'tui', '--locale', 'zh-CN'], { input: '3', encoding: 'utf8' });
  assert.equal(result.status, 2);
  assert.match(result.stderr, /交互式终端/);
  assert.equal(result.stdout, '');
});

import { menuKey, matchRows } from '../dist/tui.js';

test('menu wraps, selects by number and requires confirmation', () => {
  assert.equal(menuKey(0, { name: 'up' }), 9);
  assert.equal(menuKey(9, { name: 'down' }), 0);
  assert.equal(menuKey(0, { name: '3' }), 2);
  assert.equal(menuKey(2, { name: 'return' }), 'select');
  assert.equal(menuKey(0, { name: 'up' }, 12), 11);
  assert.equal(menuKey(2, { name: 'q' }), 'quit');
  assert.equal(menuKey(2, { name: 'c', ctrl: true }), 'interrupt');
});

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { runWizard } from '../dist/wizard.js';
import { buildSite } from '../dist/ssg/build.js';

test('wizard previews, cancels, creates and builds a real project', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-menu-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const output: string[] = [];
  const run = (kind: 'init' | 'book' | 'chapter', ...answers: string[]) =>
    runWizard(kind, root, 'en', async () => answers.shift(), line => output.push(line));
  await run('init', '', 'Notes', '', '');
  assert.deepEqual(fs.readdirSync(root), []);
  assert.ok(output.some(line => line.includes('texel.config.ts')));
  await run('init', '', 'Notes', '', 'y');
  await run('book', 'algebra', 'Algebra', 'y', 'y');
  await run('chapter', 'algebra/part-1', 'groups', 'Groups', 'y', 'y');
  const part = path.join(root, 'books/algebra/part-1');
  assert.match(fs.readFileSync(path.join(part, 'index.md'), 'utf8'), /groups.ipynb/);
  assert.ok(fs.existsSync(path.join(part, 'groups.ipynb')));
  const stages: string[] = [];
  const result = await buildSite(root, { onStage: stage => stages.push(stage) });
  assert.equal(result.ok, true);
  assert.deepEqual(stages, ['compile', 'prepare', 'render', 'publish']);
});

import { inspectProject } from '../dist/overview.js';

test('home refreshes directory counts and offers flat books and parts in order', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-home-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  assert.deepEqual(inspectProject(root), { config: false, books: 0, blogs: 0, partBooks: [], parents: [] });
  const answers = ['demo', '', '', 'y'];
  const project = await runWizard('init', root, 'en', async () => answers.shift(), () => {});
  assert.equal(project, path.join(root, 'demo'));
  answers.push('algebra', '', 'y', 'y');
  await runWizard('book', project!, 'en', async () => answers.shift(), () => {});
  assert.deepEqual(inspectProject(project!), {
    config: true, books: 2, blogs: 1, partBooks: ['algebra'], parents: ['algebra/part-1', 'notes'],
  });
});

test('menu supports Vim keys and new authoring shortcuts', () => {
  assert.equal(menuKey(0, { name: 'k' }), 9);
  assert.equal(menuKey(0, { name: 'j' }), 1);
  assert.equal(menuKey(0, { name: '8' }), 7);
});

test('part and blog wizards update a real project only after confirmation', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-author-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const run = (kind: 'init' | 'part' | 'blog', ...answers: string[]) =>
    runWizard(kind, root, 'zh-CN', async () => answers.shift(), () => {});
  await run('init', '', '', 'y', 'y');
  assert.deepEqual(inspectProject(root).partBooks, ['notes']);
  await run('part', 'notes', 'geometry', '几何', 'n');
  assert.ok(!fs.existsSync(path.join(root, 'books/notes/geometry')));
  await run('part', 'notes', 'geometry', '几何', 'y');
  await run('blog', 'proof', '证明', 'y');
  assert.match(fs.readFileSync(path.join(root, 'books/notes/index.md'), 'utf8'), /geometry/);
  assert.match(fs.readFileSync(path.join(root, 'blogs/proof/index.md'), 'utf8'), /# 证明/);
  assert.equal((await buildSite(root)).ok, true);
});

test('filter preserves command identity for translated and ASCII searches', () => {
  const labels = ['check 检查', 'blog 新建博客'];
  for (const term of ['博客', 'BLOG', '2']) assert.equal(matchRows(labels, term)[0].i, 1);
  assert.deepEqual(matchRows(labels, 'unmatched'), []);
});

import { projectTree } from '../dist/overview.js';
import { filterDiagnostics, stageClock } from '../dist/tui.js';

test('tree honors manifests, omits orphan parts and marks missing leaves', t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-tree-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  function write(file: string, fields = '') {
    const dest = path.join(root, file);
    fs.mkdirSync(path.dirname(dest), { recursive: true });
    fs.writeFileSync(dest, '---\n' + fields + '\n---\n');
  }
  write('books/a/index.md', 'parts: [z, b, missing]\nappendices: [last.md]');
  for (const id of ['b','z','orphan']) write('books/a/' + id + '/index.md', 'chapters: [one.md]');
  write('books/f/index.md', 'chapters:\n  - two.ipynb\n  - one.md\n  - ../bad.md');
  write('books/f/two.ipynb');
  write('blogs/post/index.md');
  assert.deepEqual(inspectProject(root).parents, ['a/z','a/b','f']);
  assert.deepEqual(projectTree(root).map(n => [n.name,n.missing]), [
    ['a',false],['z',false],['one.md',true],['b',false],['one.md',true],
    ['missing',true],['last.md',true],['f',false],['two.ipynb',false],['one.md',true],['post',false],
  ]);
});

test('severity filter and partial stage durations', () => {
  const items = [{severity:'warning' as const}, {severity:'error' as const}];
  assert.deepEqual(filterDiagnostics(items,'error'), [items[1]]);
  assert.deepEqual(filterDiagnostics(items,'warning'), [items[0]]);
  assert.deepEqual(filterDiagnostics([], 'all'), []);
  const clock = stageClock();
  clock.mark('compile', 10);
  clock.mark('prepare', 17);
  assert.deepEqual(clock.finish(30), [['compile',7],['prepare',13]]);
});

test('linked part directories cannot supply chapter targets', t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-linked-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const book = path.join(root, 'books', 'notes');
  const other = path.join(root, 'other');
  fs.mkdirSync(book, { recursive: true });
  fs.mkdirSync(other);
  fs.writeFileSync(path.join(book, 'index.md'), '---\nparts: [link]\n---\n');
  fs.writeFileSync(path.join(other, 'index.md'), '---\nchapters: [secret.md]\n---\n');
  fs.symlinkSync(other, path.join(book, 'link'), process.platform === 'win32' ? 'junction' : 'dir');
  assert.deepEqual(inspectProject(root).parents, []);
  assert.deepEqual(projectTree(root).map(n => [n.name, n.missing]), [['notes', false], ['link', true]]);
});
