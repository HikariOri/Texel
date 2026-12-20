import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import test from 'node:test';
import { themePresets } from '../../packages/texel/dist/types.js';

const root = new URL('../../packages/',import.meta.url);
const manifest = dir => JSON.parse(readFileSync(new URL(dir+'/package.json', root),'utf8'));
const version = manifest('texel').version;
const themes = Object.keys(themePresets).sort().map(id=>'theme-'+id);

test('all publishable packages have matching provenance and versions', () => {
  assert.deepEqual(readdirSync(root).filter(dir=>dir.startsWith('theme-')).sort(), themes);
  for (const dir of readdirSync(root).filter(dir=>/^(theme-|engine-|texel$|create-texel$)/.test(dir))) {
    const pkg=manifest(dir);
    assert.equal(pkg.version,version,dir);
    assert.equal(pkg.repository?.directory,'packages/'+dir,dir);
    assert.match(pkg.repository.url,/^(git\+)?https:\/\/github\.com\/HikariOri\/Texel\.git$/);
  }
});

test('release inventory includes every registered theme, after the CLI and engines', async () => {
  const { inventory } = await import('../../scripts/release-npm.mjs');
  const packages = inventory();
  assert.deepEqual(packages.map(pkg=>pkg.name), [
    ...Object.keys(manifest('texel').optionalDependencies).sort(),
    'texel','create-texel',...themes.map(dir=>'@texel/'+dir),
  ]);
  assert.equal(packages.length, 5 + 2 + themes.length); // Platform engines, CLIs, registered themes
});

test('only an exact version tag can publish, and previews stay off latest', async () => {
  const { releaseTag } = await import('../../scripts/release-npm.mjs');
  assert.equal(releaseTag('1.0.0','v1.0.0'),'latest');
  assert.equal(releaseTag('1.0.0-rc.2','v1.0.0-rc.2'),'next');
  for (const tag of ['main','v1.2','v1.0.1','1.0.0','v1.0.0-rc']) {
    assert.throws(()=>releaseTag('1.0.0',tag));
  }
});

test('retry accepts only the same published tarball', async () => {
  const { needsPublish } = await import('../../scripts/release-npm.mjs');
  const pkg={name:'@texel/theme-github',version,integrity:'sha512-abc'};
  assert.equal(needsPublish(pkg,null),true);
  assert.equal(needsPublish(pkg,{dist:{integrity:pkg.integrity}}),false);
  assert.throws(()=>needsPublish(pkg,{dist:{integrity:'sha512-different'}}));
  assert.throws(()=>needsPublish(pkg,{}));
});
