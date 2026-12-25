import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { buildSite } from '../dist/ssg/build.js';

const VALID_PNG = Buffer.from(
  '89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c489' +
    '0000000d49444154789c6360000000020001e221bc330000000049454e44ae426082',
  'hex',
);

const VALID_PNG_2 = Buffer.from(
  '89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c489' +
    '0000000e49444154789c63f8cf0000000301010018dd8db00000000049454e44ae426082',
  'hex',
);

const VALID_SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><circle cx="8" cy="8" r="6" fill="#0969da"/></svg>\n';

const UNUSED_SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" fill="#ff0000"/></svg>\n';

test('compiler prunes unused site/theme/draft assets, omits unused runtime assets, and emits compact graph.json and minified presets/graph-canvas', async (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-prune-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));

  fs.mkdirSync(path.join(root, 'assets'), { recursive: true });
  fs.mkdirSync(path.join(root, 'blogs', 'pub', 'assets'), { recursive: true });
  fs.mkdirSync(path.join(root, 'blogs', 'draft-post', 'assets'), { recursive: true });

  // Used inline figure in public post
  fs.writeFileSync(path.join(root, 'blogs', 'pub', 'assets', 'used.svg'), VALID_SVG, 'utf8');
  // Unreferenced file sitting in blog assets/
  fs.writeFileSync(path.join(root, 'blogs', 'pub', 'assets', 'orphan.svg'), UNUSED_SVG, 'utf8');
  // Image only used in excluded draft post
  fs.writeFileSync(path.join(root, 'blogs', 'draft-post', 'assets', 'secret.png'), VALID_PNG_2);

  // Site branding files: banner & logo are hidden on fixed GitHub theme with posts + github social link
  fs.writeFileSync(path.join(root, 'assets', 'banner.png'), VALID_PNG);
  fs.writeFileSync(path.join(root, 'assets', 'logo.svg'), UNUSED_SVG, 'utf8');
  fs.writeFileSync(path.join(root, 'assets', 'avatar.png'), VALID_PNG_2);
  fs.writeFileSync(path.join(root, 'assets', 'unused-root.png'), VALID_PNG);

  const bannerHash = crypto.createHash('sha256').update(VALID_PNG).digest('hex');
  const logoHash = crypto.createHash('sha256').update(Buffer.from(UNUSED_SVG, 'utf8')).digest('hex');
  const avatarHash = crypto.createHash('sha256').update(VALID_PNG_2).digest('hex');

  fs.writeFileSync(
    path.join(root, 'blogs', 'pub', 'index.md'),
    '---\ntitle: Public Post\ndate: 2026-01-02\n---\n\n# Public Post\n\nPlain text without math.\n\n![Used](assets/used.svg){#fig-used}\n',
    'utf8',
  );
  fs.writeFileSync(
    path.join(root, 'blogs', 'draft-post', 'index.md'),
    '---\ntitle: Draft Post\ndraft: true\n---\n\n# Draft Post\n\n$x^2 + y^2 = z^2$\n\n![Secret](assets/secret.png)\n',
    'utf8',
  );

  // 1. Fixed GitHub theme with posts + GitHub social link, custom favicon, NO math, NO graph
  fs.writeFileSync(
    path.join(root, 'texel.config.ts'),
    `export default ${JSON.stringify({
      site: {
        title: 'Minimal Site',
        logo: 'assets/logo.svg',
        favicon: 'assets/avatar.png',
        banner: 'assets/banner.png',
        profile: {
          name: 'Author',
          avatar: 'assets/avatar.png',
          social: [{ name: 'GitHub', icon: 'github', url: 'https://github.com/example' }],
        },
      },
      theme: 'github',
    })};\n`,
    'utf8',
  );

  const res = await buildSite(root, { jobs: 1 });
  assert.equal(res.ok, true, JSON.stringify(res.diagnostics));

  const distAssets = fs.readdirSync(path.join(root, 'dist', 'assets'));
  // Unused banner, unused logo, default favicon.svg, draft-only math & image, graph assets must ALL be absent
  assert.ok(!distAssets.includes(`${bannerHash}.png`), 'unused site.banner should be pruned on fixed GitHub theme with posts');
  assert.ok(!distAssets.includes(`${logoHash}.svg`), 'unused site.logo should be pruned on fixed GitHub theme with GitHub mark');
  assert.ok(!distAssets.includes('favicon.svg'), 'default favicon.svg should be omitted when site.favicon is configured');
  assert.ok(!distAssets.includes('graph.js') && !distAssets.includes('graph-canvas.js'), 'graph JS should be omitted when graph.enabled is false');
  assert.ok(!fs.existsSync(path.join(root, 'dist', 'assets', 'katex')), 'katex assets should be omitted when no public page has math');
  assert.ok(!fs.existsSync(path.join(root, 'dist', 'assets', 'mathjax')), 'mathjax assets should be omitted when no public page has math');
  // Used avatar/favicon & used.svg MUST remain
  assert.ok(distAssets.includes(`${avatarHash}.png`), 'used avatar/favicon must be kept');
  const svgAssets = distAssets.filter((f) => f.endsWith('.svg'));
  assert.equal(svgAssets.length, 1, `expected only used.svg, got: ${svgAssets.join(', ')}`);

  // presets.css must be minified (no multi-line indented block comments / formatting bloat)
  const presetsCss = fs.readFileSync(path.join(root, 'dist', 'assets', 'presets.css'), 'utf8');
  assert.ok(!presetsCss.includes('/* Shared reader layouts.'), 'non-license CSS comments should be stripped from presets.css');
  assert.ok(presetsCss.includes('[data-preset=github]'), 'active preset rules must remain in presets.css');

  // 2. Enable graph -> graph.json must be compact (no pretty-print indentation) and graph-canvas.js must be minified
  fs.writeFileSync(
    path.join(root, 'texel.config.ts'),
    `export default ${JSON.stringify({
      site: { title: 'Minimal Graph Site' },
      theme: 'github',
      graph: { enabled: true },
    })};\n`,
    'utf8',
  );
  const graphRes = await buildSite(root, { jobs: 1 });
  assert.equal(graphRes.ok, true, JSON.stringify(graphRes.diagnostics));
  const graphJson = fs.readFileSync(path.join(root, 'dist', 'graph.json'), 'utf8');
  assert.ok(!graphJson.includes('\n  "nodes"'), 'graph.json should be compact JSON without pretty indentation');
  const graphCanvasJs = fs.readFileSync(path.join(root, 'dist', 'assets', 'graph-canvas.js'), 'utf8');
  assert.ok(graphCanvasJs.length < 18000, `graph-canvas.js should be minified (got ${graphCanvasJs.length} bytes)`);

  // 3. Custom Theme API v2 with one used asset and one unused asset -> unused asset must be pruned
  fs.mkdirSync(path.join(root, 'my-theme'), { recursive: true });
  fs.writeFileSync(path.join(root, 'my-theme', 'used-bg.png'), VALID_PNG);
  fs.writeFileSync(path.join(root, 'my-theme', 'unused-extra.png'), VALID_PNG_2);
  fs.writeFileSync(
    path.join(root, 'my-theme', 'theme.css'),
    ':root[data-preset="slim"] body { background-image: url("./used-bg.png"); }\n',
    'utf8',
  );
  fs.writeFileSync(
    path.join(root, 'texel.config.ts'),
    `import { defineTheme } from 'texel/theme';
const slim = defineTheme({
  apiVersion: 2,
  kind: 'skin',
  id: 'slim',
  displayName: 'Slim',
  stylesheet: new URL('./my-theme/theme.css', import.meta.url),
  assets: {
    bg: new URL('./my-theme/used-bg.png', import.meta.url),
    unused: new URL('./my-theme/unused-extra.png', import.meta.url),
  },
  schema: { '~standard': { version: 1, vendor: 'test', validate: () => ({ value: {} }) } },
  render: () => ({}),
});
export default { site: { title: 'Slim' }, theme: slim };\n`,
    'utf8',
  );
  const slimRes = await buildSite(root, { jobs: 1 });
  assert.equal(slimRes.ok, true, JSON.stringify(slimRes.diagnostics));
  const slimAssets = fs.readdirSync(path.join(root, 'dist', 'assets'));
  assert.ok(slimAssets.includes(`${bannerHash}.png`), 'CSS-referenced theme asset must be kept');
  assert.ok(!slimAssets.includes(`${avatarHash}.png`), 'unreferenced custom theme asset must be pruned');
});
