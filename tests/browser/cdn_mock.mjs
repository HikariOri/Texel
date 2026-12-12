import { createRequire } from 'node:module';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const NODE_MODULES = path.join(ROOT, 'node_modules');

const mathRequire = createRequire(createRequire(import.meta.url).resolve('mathjax'));
const CDN_PREFIXES = [
  ['https://cdn.jsdelivr.net/npm/@mathjax/mathjax-newcm-font@4.1.3/',
    path.dirname(mathRequire.resolve('@mathjax/mathjax-newcm-font/svg.js'))],
  ['https://cdn.jsdelivr.net/npm/katex@0.19.1/', path.join(NODE_MODULES, 'katex')],
  ['https://cdn.jsdelivr.net/npm/mathjax@4.1.3/', path.join(NODE_MODULES, 'mathjax')],
  [
    'https://cdn.jsdelivr.net/npm/@mathjax/mathjax-tex-font@4.1.3/',
    path.join(NODE_MODULES, '@mathjax', 'mathjax-tex-font'),
  ],
];

const MIME = {
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.ttf': 'font/ttf',
  '.svg': 'image/svg+xml',
};

/**
 * Intercepts all network requests on `page`:
 * - allows `127.0.0.1` loopback normally,
 * - fulfills ONLY the exact pinned jsDelivr KaTeX/MathJax URLs from local `node_modules/`
 *   so CI stays fast and deterministic without live internet access,
 * - aborts and records every other external URL in `external`.
 */
export async function installMathCdnRoute(page, external) {
  const cdnRequests = [];
  await page.route('**/*', async route => {
    const url = route.request().url();
    if (new URL(url).hostname === '127.0.0.1') {
      return route.continue();
    }
    for (const [prefix, baseDir] of CDN_PREFIXES) {
      if (url.startsWith(prefix)) {
        cdnRequests.push(url);
        const rel = decodeURIComponent(url.slice(prefix.length).split('?')[0]);
        const full = path.resolve(baseDir, rel);
        const relCheck = path.relative(baseDir, full);
        if (relCheck.startsWith('..') || path.isAbsolute(relCheck)) {
          external.push(url);
          return route.abort();
        }
        try {
          const body = await fs.readFile(full);
          return route.fulfill({
            status: 200,
            headers: {
              'Content-Type': MIME[path.extname(full)] || 'application/octet-stream',
              'Access-Control-Allow-Origin': '*',
            },
            body,
          });
        } catch {
          return route.fulfill({ status: 404, body: 'not found' });
        }
      }
    }
    external.push(url);
    return route.abort();
  });
  return cdnRequests;
}
