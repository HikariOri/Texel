import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { extractEngineConfig, validateAndNormalizeConfig } from '../dist/config.js';
import { buildSite } from '../dist/ssg/build.js';

// Minimal valid 1x1 transparent PNG
const VALID_PNG = Buffer.from(
  '89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c489' +
    '0000000d49444154789c6360000000020001e221bc330000000049454e44ae426082',
  'hex',
);

// Minimal valid 1-entry ICO container wrapping a 1x1 PNG payload
const VALID_ICO = (() => {
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0); // reserved
  header.writeUInt16LE(1, 2); // type = icon
  header.writeUInt16LE(1, 4); // count = 1
  const entry = Buffer.alloc(16);
  entry[0] = 1; // width
  entry[1] = 1; // height
  entry.writeUInt16LE(1, 4); // color planes
  entry.writeUInt16LE(32, 6); // bpp
  entry.writeUInt32LE(VALID_PNG.length, 8); // size
  entry.writeUInt32LE(22, 12); // offset
  return Buffer.concat([header, entry, VALID_PNG]);
})();

const VALID_SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><defs><linearGradient id="g"><stop offset="0" stop-color="#0969da"/></linearGradient></defs><rect width="16" height="16" fill="url(#g)"/></svg>\n';

test('site.favicon config validation accepts svg/png/ico, rejects unsafe values, and stays out of Rust engine payload', () => {
  for (const valid of ['assets/favicon.svg', 'assets/icons/brand.png', 'favicon.ico', 'assets/ICON.PNG']) {
    const cfg = validateAndNormalizeConfig({ site: { favicon: valid } });
    assert.equal(cfg.site.favicon, valid);
    const enginePayload = JSON.stringify(extractEngineConfig(cfg));
    assert.ok(!enginePayload.includes('favicon'), 'site.favicon must never leak into Rust engine payload');
  }

  for (const invalid of [
    '',
    '   ',
    123,
    null,
    '/assets/favicon.svg',
    '../favicon.ico',
    'assets/../favicon.png',
    'assets/./favicon.svg',
    'assets\\favicon.png',
    'https://example.org/favicon.ico',
    'data:image/png;base64,AAAA',
    'assets/favicon.jpg',
    'assets/favicon.webp',
    'assets/favicon.html',
    'assets/con.ico',
    'aux/favicon.png',
  ]) {
    assert.throws(
      () => validateAndNormalizeConfig({ site: { favicon: invalid as never } }),
      /site\.favicon/,
      `expected rejection for ${String(invalid)}`,
    );
  }
});

test('buildSite emits custom .svg, .png, and .ico favicons with content hashes, correct MIME types, and relative paths', async (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-favicon-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));

  fs.mkdirSync(path.join(root, 'assets'), { recursive: true });
  fs.mkdirSync(path.join(root, 'blogs', 'hello'), { recursive: true });
  fs.writeFileSync(
    path.join(root, 'blogs', 'hello', 'index.md'),
    '---\ntitle: Hello\ndate: 2026-01-01\n---\n\n# Hello\n\nBody text.\n',
    'utf8',
  );

  const writeConfig = (favicon?: string) =>
    fs.writeFileSync(
      path.join(root, 'texel.config.ts'),
      'export default ' + JSON.stringify({ site: { title: 'Favicon Site', ...(favicon !== undefined ? { favicon } : {}) } }) + ';\n',
      'utf8',
    );
  const readHtml = (rel: string) => fs.readFileSync(path.join(root, 'dist', rel), 'utf8');

  // 1. Default bundled favicon.svg when site.favicon is omitted
  writeConfig(undefined);
  const defRes = await buildSite(root, { jobs: 1 });
  assert.equal(defRes.ok, true, JSON.stringify(defRes.diagnostics));
  assert.ok(fs.existsSync(path.join(root, 'dist', 'assets', 'favicon.svg')));
  assert.match(readHtml('index.html'), /<link rel="icon" type="image\/svg\+xml" href="assets\/favicon\.svg"\/>/);
  assert.match(readHtml('blog/hello/index.html'), /<link rel="icon" type="image\/svg\+xml" href="\.\.\/\.\.\/assets\/favicon\.svg"\/>/);

  // 2. Custom .svg favicon
  fs.writeFileSync(path.join(root, 'assets', 'mark.svg'), VALID_SVG, 'utf8');
  const svgHash = crypto.createHash('sha256').update(Buffer.from(VALID_SVG, 'utf8')).digest('hex');
  writeConfig('assets/mark.svg');
  const svgRes = await buildSite(root, { jobs: 1 });
  assert.equal(svgRes.ok, true, JSON.stringify(svgRes.diagnostics));
  assert.ok(!fs.existsSync(path.join(root, 'dist', 'assets', 'favicon.svg')), 'bundled favicon.svg should be omitted when custom favicon is configured');
  assert.ok(fs.existsSync(path.join(root, 'dist', 'assets', `${svgHash}.svg`)));
  assert.match(readHtml('index.html'), new RegExp(`<link rel="icon" type="image/svg\\+xml" href="assets/${svgHash}\\.svg"/>`));
  assert.match(readHtml('blog/hello/index.html'), new RegExp(`<link rel="icon" type="image/svg\\+xml" href="\\.\\./\\.\\./assets/${svgHash}\\.svg"/>`));

  // 3. Custom .png favicon
  fs.writeFileSync(path.join(root, 'assets', 'icon.png'), VALID_PNG);
  const pngHash = crypto.createHash('sha256').update(VALID_PNG).digest('hex');
  writeConfig('assets/icon.png');
  const pngRes = await buildSite(root, { jobs: 1 });
  assert.equal(pngRes.ok, true, JSON.stringify(pngRes.diagnostics));
  assert.ok(fs.existsSync(path.join(root, 'dist', 'assets', `${pngHash}.png`)));
  assert.match(readHtml('index.html'), new RegExp(`<link rel="icon" type="image/png" href="assets/${pngHash}\\.png"/>`));
  assert.match(readHtml('blog/hello/index.html'), new RegExp(`<link rel="icon" type="image/png" href="\\.\\./\\.\\./assets/${pngHash}\\.png"/>`));

  // 4. Custom .ico favicon at project root
  fs.writeFileSync(path.join(root, 'favicon.ico'), VALID_ICO);
  const icoHash = crypto.createHash('sha256').update(VALID_ICO).digest('hex');
  writeConfig('favicon.ico');
  const icoRes = await buildSite(root, { jobs: 1 });
  assert.equal(icoRes.ok, true, JSON.stringify(icoRes.diagnostics));
  assert.ok(fs.existsSync(path.join(root, 'dist', 'assets', `${icoHash}.ico`)));
  assert.match(readHtml('index.html'), new RegExp(`<link rel="icon" type="image/x-icon" href="assets/${icoHash}\\.ico"/>`));
  assert.match(readHtml('blog/hello/index.html'), new RegExp(`<link rel="icon" type="image/x-icon" href="\\.\\./\\.\\./assets/${icoHash}\\.ico"/>`));
  const lastGoodIndex = readHtml('index.html');

  // 5. Missing, malformed, symlinked, and unsafe SVG favicons fail cleanly without corrupting previous dist
  writeConfig('assets/missing.png');
  await assert.rejects(buildSite(root, { jobs: 1 }), /favicon/i);
  assert.equal(readHtml('index.html'), lastGoodIndex);

  fs.writeFileSync(path.join(root, 'assets', 'fake.png'), 'not a png', 'utf8');
  writeConfig('assets/fake.png');
  await assert.rejects(buildSite(root, { jobs: 1 }), /favicon/i);
  assert.equal(readHtml('index.html'), lastGoodIndex);

  fs.writeFileSync(path.join(root, 'assets', 'fake.ico'), 'not an ico', 'utf8');
  writeConfig('assets/fake.ico');
  await assert.rejects(buildSite(root, { jobs: 1 }), /favicon/i);
  assert.equal(readHtml('index.html'), lastGoodIndex);

  for (const [name, badSvg] of [
    ['script.svg', '<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>'],
    ['onload.svg', '<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"><rect width="1" height="1"/></svg>'],
    ['doctype.svg', '<!DOCTYPE svg [<!ENTITY x "a">]><svg xmlns="http://www.w3.org/2000/svg"/>'],
    ['ext-href.svg', '<svg xmlns="http://www.w3.org/2000/svg"><use href="https://evil.example/a.svg#x"/></svg>'],
  ]) {
    fs.writeFileSync(path.join(root, 'assets', name), badSvg, 'utf8');
    writeConfig(`assets/${name}`);
    await assert.rejects(buildSite(root, { jobs: 1 }), /favicon/i, `expected rejection for ${name}`);
    assert.equal(readHtml('index.html'), lastGoodIndex);
  }

  if (process.platform !== 'win32') {
    fs.symlinkSync(path.join(root, 'assets', 'icon.png'), path.join(root, 'assets', 'link.png'));
    writeConfig('assets/link.png');
    await assert.rejects(buildSite(root, { jobs: 1 }), /favicon/i);
    assert.equal(readHtml('index.html'), lastGoodIndex);
  }
});
