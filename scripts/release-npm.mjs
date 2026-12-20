#!/usr/bin/env node
// Offline by default. Only the tagged release job passes --publish.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const packages = new URL('../packages/', import.meta.url);
const readManifest = dir => JSON.parse(readFileSync(new URL(dir+'/package.json', packages), 'utf8'));
const registry = 'https://registry.npmjs.org/';
const repository = 'HikariOri/Texel';

export function releaseTag(version, tag) {
  assert.equal(tag, 'v'+version, 'The release tag must equal v followed by the workspace version');
  return version.includes('-') ? 'next' : 'latest';
}

export function inventory() {
  const { version, optionalDependencies } = readManifest('texel');
  const dirs = readdirSync(packages).sort();
  const engines = dirs.filter(dir => dir.startsWith('engine-'));
  const themes = dirs.filter(dir => dir.startsWith('theme-'));
  assert.deepEqual(engines.map(dir => '@texel/'+dir), Object.keys(optionalDependencies).sort());
  assert.ok(themes.length, 'No standalone themes found');
  return [...engines, 'texel', 'create-texel', ...themes].map(dir => {
    const pkg = readManifest(dir);
    const name = /^(engine|theme)-/.test(dir) ? '@texel/'+dir : dir;
    assert.equal(pkg.name, name, dir);
    assert.equal(pkg.version, version, 'Version mismatch for '+name);
    assert.equal(pkg.repository.directory, 'packages/'+dir);
    assert.equal(pkg.repository.url.replace(/^git\+/,''), 'https://github.com/'+repository+'.git');
    const filename = name.replace(/^@/,'').replace('/','-')+'-'+version+'.tgz';
    return { name, version, filename, source:pkg };
  });
}

export function verifyPackages(dir, hostTarget) {
  const list = inventory().filter(({name}) => !hostTarget || !name.startsWith('@texel/engine-') ||
    name === '@texel/engine-'+hostTarget);
  if (hostTarget) assert.equal(list[0].name, '@texel/engine-'+hostTarget);
  const expected = list.flatMap(({filename}) => [filename, filename+'.sha256']).sort();
  assert.deepEqual(readdirSync(dir).sort(), expected, 'Missing or unexpected release files');

  return list.map(({ name, version, filename, source }) => {
    const file = path.resolve(dir,filename);
    const bytes = readFileSync(file);
    const hash = createHash('sha256').update(bytes).digest('hex');
    assert.equal(readFileSync(file+'.sha256','utf8').trimEnd(), hash+'  '+filename, 'Invalid checksum for '+name);
    const packed = JSON.parse(execFileSync('tar',['-xOf',file,'package/package.json'],{encoding:'utf8'}));
    assert.equal(packed.name, name, filename);
    assert.equal(packed.version, version, filename);
    assert.deepEqual(packed.repository, source.repository, filename);
    assert.ok(!packed.private && !packed.publishConfig?.registry, 'Unexpected publication settings for '+name);
    if (name === 'texel') {
      const engines = Object.keys(source.optionalDependencies);
      assert.deepEqual(packed.optionalDependencies, Object.fromEntries(engines.map(dep => [dep,version])));
    }
    const integrity = 'sha512-'+createHash('sha512').update(bytes).digest('base64');
    return { name, version, file, integrity };
  });
}

export function needsPublish(pkg, existing) {
  if (existing === null) return true;
  assert.equal(existing.dist?.integrity, pkg.integrity, 'Conflicting npm tarball for '+pkg.name+'@'+pkg.version);
  return false;
}

async function publish(list, tag) {
  const { GITHUB_EVENT_NAME, GITHUB_REPOSITORY, GITHUB_REF, NODE_AUTH_TOKEN } = process.env;
  assert.equal(GITHUB_EVENT_NAME, 'push');
  assert.equal(GITHUB_REPOSITORY, repository);
  assert.equal(GITHUB_REF, 'refs/tags/v'+list[0].version);
  assert.ok(NODE_AUTH_TOKEN, 'Configure NPM_TOKEN before publishing a release');
  // Inspect the entire batch first. A retry may encounter packages from a partial run.
  const pending = [];
  for (const pkg of list) {
    const url = registry+pkg.name.replace('/', '%2f')+'/'+pkg.version;
    const res = await fetch(url, {signal:AbortSignal.timeout(30000)});
    if (res.status !== 404 && !res.ok) throw new Error('npm lookup failed for '+pkg.name+' (HTTP '+res.status+')');
    if (needsPublish(pkg, res.status === 404 ? null : await res.json())) pending.push(pkg);
    else console.log('Already published with matching integrity:',pkg.name);
  }
  for (const {file} of pending) {
    execFileSync('npm', ['publish', file, '--registry', registry, '--access', 'public',
      '--tag', tag, '--provenance', '--ignore-scripts'], {stdio:'inherit'});
  }
}

async function main() {
  const [dir, mode, ...extra] = process.argv.slice(2);
  if (!dir || (mode && mode !== '--publish') || extra.length) {
    throw new Error('Usage: node scripts/release-npm.mjs <artifact-directory> [--publish]');
  }
  const list = verifyPackages(dir);
  const version = list[0].version;
  const ref = process.env.GITHUB_REF ?? '';
  const tag = releaseTag(version, ref.startsWith('refs/tags/') ? ref.slice('refs/tags/'.length) : 'v'+version);
  console.log('Verified', list.length, 'packages for', version, 'with npm tag', tag);
  for (const pkg of list) console.log(pkg.name);
  if (mode === '--publish') await publish(list,tag);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main();
}
