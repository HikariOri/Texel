import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const base = 'http://127.0.0.1:18765/examples/site/dist/';
test.beforeAll(() => {
  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', 'examples/site']);
});

test('public feeds, reading order and canonical sharing', async ({page,context}) => {
  await context.grantPermissions(['clipboard-read','clipboard-write']);
  const {works,about} = JSON.parse(readFileSync('examples/site/.texel/ir/site-ir.json','utf8'));
  const total = works.flatMap(w=>w.kind === 'blog' ? [w] :
    [...w.chapters,...w.parts.flatMap(p=>p.chapters),...w.appendices])
    .reduce((n,w)=>n+w.word_count,about?.word_count ?? 0);
  await page.goto(base+'index.html');
  await expect(page.locator('.tx-site-total')).toContainText(String(total));
  await page.goto(base+'blog/index.html');
  await expect(page.locator('html')).toHaveAttribute('data-preset','github');
  await expect(page.locator('.tx-reading-side')).toContainText('Blog total');
  for (const [name,tag] of [['rss','item'],['atom','entry']]) {
    const href = await page.locator('.tx-reading-side a',{hasText:name.toUpperCase()}).getAttribute('href');
    const response = await page.request.get(new URL(href,page.url()).href);
    expect(response.ok()).toBeTruthy();
    const titles = await page.evaluate(([source,tag]) => {
      const xml = new DOMParser().parseFromString(source,'application/xml');
      if (xml.querySelector('parsererror')) throw Error('invalid feed');
      return [...xml.getElementsByTagName(tag)].map(e=>e.querySelector('title').textContent);
    },[await response.text(),tag]);
    expect(titles).toEqual(['理解奇异值分解','The Graphics Rendering Pipeline','矩阵的几何意义']);
  }
  await page.setViewportSize({width:375,height:800});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
  await page.goto(base+'blog/geometry/index.html');
  await expect(page.locator('.tx-related a')).toHaveAttribute('href','../svd/index.html');
  await expect(page.locator('.tx-post-neighbors a')).toHaveAttribute('href','../rendering-pipeline/index.html');
  await expect(page.locator('meta[property="og:image"]')).toHaveAttribute('content',/^https:\/\/example.org\/assets\//);
  await page.locator('[data-copy-link]').click();
  await expect.poll(()=>page.evaluate(()=>navigator.clipboard.readText())).toBe('https://example.org/blog/geometry/index.html');
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
});
