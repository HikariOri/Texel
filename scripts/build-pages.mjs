import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const url = new URL(process.env.TEXEL_PAGES_URL ?? 'http://localhost:4173/');
if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password || url.search || url.hash) {
  throw new Error('Expected a public HTTP(S) Pages base URL without credentials, query or fragment');
}
if (!url.pathname.endsWith('/')) url.pathname += '/';

const output = resolve('target/pages');
for (const [project, subdir] of [['site', ''], ['examples/playground', 'playground/']]) {
  const options = {
    stdio: 'inherit',
    env: {...process.env, TEXEL_PAGES_URL: new URL(subdir, url).href},
  };
  const cli = 'packages/texel/dist/cli.js';
  execFileSync(process.execPath, [cli, 'check', '--project', project], options);
  execFileSync(process.execPath, [cli, 'build', '--project', project, '--output', resolve(output, subdir)], options);
}
writeFileSync(resolve(output, '.nojekyll'), '');
