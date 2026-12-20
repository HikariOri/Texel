import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';

const base = 'http://127.0.0.1:18765/examples/playground/dist/';
const presets = 'folio atlas kami codex bloom frost riso gazette claude next butterfly 3-hexo icarus fluid cactus github source material'.split(' ');
test.beforeAll(() => {
  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', 'examples/playground']);
});

async function choose(page, id) {
  await page.locator('.tx-preset-trigger').click();
  await page.locator('[data-choice="' + id + '"]').click();
  await expect(page.locator('html')).toHaveAttribute('data-preset', id);
}

test('preset picker, responsive layouts and shared page state', async ({page}) => {
  await page.goto(base + 'index.html');
  await expect(page.locator('.tx-preset-trigger')).toBeVisible({timeout:2000});
  await expect(page.locator('[data-choice]')).toHaveCount(18);
  for (const width of [1366, 375]) {
    await page.setViewportSize({width,height:850});
    for (const id of presets) {
      await choose(page,id);
      await expect(page.locator('.tx-stories a').first()).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth),id).toBeLessThanOrEqual(width);
    }
  }
  await page.locator('.tx-theme-toggle').click();
  await page.goto(base+'blog/waves/index.html');
  await expect(page.locator('html')).toHaveAttribute('data-preset','material');
  const mode = await page.locator('html').getAttribute('data-theme');
  await page.locator('.tx-tab-btn').nth(1).click();
  await choose(page,'kami');
  await expect(page.locator('.tx-tab-btn').nth(1)).toHaveAttribute('aria-selected','true');
  await expect(page.locator('html')).toHaveAttribute('data-theme',mode);
  await expect(page.locator('video')).toHaveCount(1);
  await expect(page.locator('.tx-tab-btn').nth(3)).toHaveAttribute('aria-selected','true');
  await choose(page,'3-hexo');
  await page.locator('[data-category="数学"]').click();
  await page.locator('.tx-browser input').fill('参数曲线');
  await expect(page.locator('.tx-results a:visible')).toHaveCount(1);
  await page.locator('.tx-results a:visible').click();
  await expect(page).toHaveURL(/blog\/knots\/index.html/);
  await expect(page.locator('.tx-browser [aria-current]')).toContainText('三叶结');
  await choose(page,'github');
  await page.locator('.tx-figure img').first().click();
  await expect(page.locator('.tx-lightbox-img')).toBeVisible();
  await page.keyboard.press('Escape');
  await page.locator('.tx-preset-trigger').click();
  await page.keyboard.press('Escape');
  await expect(page.locator('.tx-preset-trigger')).toBeFocused();
});

test('real notebook, bibliography, search and graph controls survive switching', async ({page}) => {
  await page.goto(base+'index.html');
  await choose(page,'github');
  await page.locator('.tx-volume [data-kind=notebook]').click();
  await expect(page.locator('.tx-nb-output').first()).toContainText('0.841471');
  await expect(page.locator('.tx-prose .katex').first()).toBeVisible();
  await page.locator('.tx-prose .tx-ref').first().hover();
  await expect(page.locator('.tx-hover-card')).toBeVisible();
  await page.locator('.tx-font-toggle').click();
  await choose(page,'gazette');
  await expect(page.locator('html')).toHaveAttribute('data-font','serif');
  await page.locator('.tx-search-trigger').click();
  await page.locator('.tx-search-input').fill('函数极限');
  await expect(page.locator('.tx-search-results')).toContainText('函数极限');
  await page.keyboard.press('Escape');
  await page.locator('.tx-prose .tx-cite').first().click();
  await expect(page.locator('.tx-bib-entry').first()).toBeVisible();
  await page.locator('.tx-graph-link').click();
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready','true');
  await page.locator('.tx-graph-settings summary').click();
  await page.locator('#tx-graph-distance').press('ArrowRight');
  await page.locator('#tx-graph-mode').selectOption('global');
  const color = await page.evaluate(() => window.texelGraph.snapshot().color);
  await choose(page,'cactus');
  const snapshot = await page.evaluate(() => window.texelGraph.snapshot());
  expect(snapshot.color).not.toEqual(color);
  expect(snapshot.forces.distance).toBe(101);
  await expect(page.locator('#tx-graph-mode')).toHaveValue('global');
  await expect(page.locator('#tx-graph-distance-val')).toHaveText('101');
  await page.locator('#tx-graph-reset').click();
  await expect(page.locator('#tx-graph-distance-val')).toHaveText('100');
  await expect(page.locator('#tx-graph-canvas canvas')).toBeVisible();
});

test('site links and graph nodes point to existing pages and anchors',async ({page}) => {
  await page.goto(base+'graph.html');
  const graph = await page.evaluate(() => window.TEXEL_GRAPH.nodes.map(n => n.href));
  const files = readdirSync('examples/playground/dist',{recursive:true}).filter(f=>f.endsWith('.html'));
  const targets = graph.map(href=>new URL(href,base));
  const ids = new Map();
  for (const file of files) {
    const url = new URL(file.replaceAll('\\','/'),base);
    const html = readFileSync('examples/playground/dist/'+file,'utf8');
    const result = await page.evaluate(source=>{
      const doc = new DOMParser().parseFromString(source,'text/html');
      return {links:Array.from(doc.links,a=>a.getAttribute('href')), ids:Array.from(doc.querySelectorAll('[id]'),el=>el.id)};
    },html);
    ids.set(url.pathname,new Set(result.ids));
    targets.push(...result.links.map(link=>new URL(link,url)));
  }
  const broken = targets.filter(url => url.origin === new URL(base).origin && url.pathname.endsWith('.html')
    && (!ids.has(url.pathname) || (url.hash && !ids.get(url.pathname).has(url.hash.slice(1)))));
  expect(broken.map(url=>url.href)).toEqual([]);
});

test('locale, tables, callouts, embeds and mobile reader', async ({page}) => {
  await page.setViewportSize({width:375,height:810});
  await page.goto(base+'books/notes/chapters/ch-markdown.html');
  await page.locator('.tx-theme-toggle').click();
  await expect(page.locator('table[data-table-style=normal]').first()).toBeVisible();
  await expect(page.locator('table[data-table-style=three-line]').first()).toBeVisible();
  for (const id of presets) {
    await choose(page,id);
    expect(await page.evaluate(() => document.documentElement.scrollWidth),id).toBeLessThanOrEqual(375);
  }
  await page.locator('.tx-sidebar-toggle').click();
  await page.locator('.tx-sidebar-tree .is-active').click();
  await page.goto(base+'blog/difference/index.html');
  await expect(page.locator('html')).toHaveAttribute('lang','en');
  await expect(page.getByRole('button',{name:'Change theme'})).toBeVisible();
  await page.locator('details.tx-callout-success summary').click();
  await expect(page.locator('.tx-callout-success .tx-callout-body')).toBeVisible();
  await page.goto(base+'blog/circle/index.html');
  await expect(page.locator('html')).toHaveAttribute('lang','ja');
  await expect(page.getByRole('button',{name:'テーマを変更'})).toBeVisible();
  await page.goto(base+'blog/rendering-pipeline/index.html');
  await expect(page.locator('[data-frame-src]').first()).toBeVisible();
  await expect(page.locator('iframe')).toHaveCount(0);
  await expect(page.locator('html')).toHaveAttribute('data-preset','material');
});

test('GitHub profile and Source list', async ({page}) => {
  await page.setViewportSize({width:1440,height:900});
  await page.goto(base+'index.html');
  await choose(page,'github');
  const boxes = () => page.locator('.tx-stories article').evaluateAll(nodes =>
    nodes.slice(0,2).map(n => n.getBoundingClientRect().x));
  const [first,second] = await boxes();
  expect(second).toBeGreaterThan(first);
  expect((await page.locator('.tx-author').boundingBox()).x).toBeLessThan(first);
  await choose(page,'source');
  const [a,b] = await boxes();
  expect(a).toBe(b);
});

test('GitHub activity reflects public dates and stays scoped', async ({page}) => {
  await page.goto(base+'index.html');
  await choose(page,'github');
  await expect(page.locator('.tx-gh-days > *')).toHaveCount(365);
  await expect(page.locator('.tx-gh-days a')).toHaveCount(8);
  await expect(page.locator('.tx-gh-quarters text')).toHaveText(['Q1 · 2','Q2 · 2','Q3 · 0','Q4 · 4']);
  await page.locator('.tx-gh-days a[title^="2026-12-18"]').click();
  await expect(page).toHaveURL(/#posts-2026-12-18$/);
  await expect(page.locator('#posts-2026-12-18 a')).toHaveAttribute('href','blog/knots/index.html');
  await choose(page,'source');
  await expect(page.locator('.tx-gh-activity')).toBeHidden();
});

test('GitHub uses English UI without translating author content', async ({page}) => {
  await page.goto(base+'index.html');
  const home = page.locator('[data-nav=home]');
  const author = page.locator('.tx-author h2');
  await expect(home).toHaveText('Overview');
  await expect(page.locator('[data-nav=blog]')).toContainText('Posts');
  await expect(page.locator('.tx-search-trigger')).toHaveAccessibleName('Search');
  await expect(page.locator('.tx-stories h2')).toHaveText('Latest posts');
  await expect(page.locator('.tx-gh-year h2').first()).toContainText('Publishing activity');
  await expect(author).toHaveText('林知');
  await choose(page,'source');
  await expect(home).toHaveText('首页');
  await expect(page.locator('.tx-search-trigger')).toHaveAccessibleName('搜索');
  await expect(page.locator('.tx-stories h2')).toHaveText('最新文章');
  await page.reload();
  await expect(home).toHaveText('首页');
  await choose(page,'github');
  await expect(home).toHaveText('Overview');
  await expect(author).toHaveText('林知');
});

test('graph controls follow preset language without losing filters', async ({page}) => {
  await page.goto(base+'graph.html');
  await expect(page.locator('#tx-graph-status')).toContainText('Showing');
  await page.locator('#tx-graph-kind').selectOption({index:1});
  const kind = await page.locator('#tx-graph-kind').inputValue();
  await choose(page,'source');
  await expect(page.locator('#tx-graph-status')).toContainText('显示');
  await expect(page.locator('#tx-graph-kind')).toHaveValue(kind);
  await choose(page,'github');
  await expect(page.locator('#tx-graph-status')).toContainText('Showing');
});

test('GitHub desktop geometry and navigation match the profile layout', async ({page}) => {
  await page.setViewportSize({width:1440,height:1200});
  await page.goto(base+'index.html');
  await choose(page,'github');
  const box = selector => page.locator(selector).first().boundingBox();
  const avatar = await box('.tx-author > img');
  expect([avatar.x,avatar.y,avatar.width,avatar.height].map(Math.round)).toEqual([112,140,296,296]);
  const card = await box('.tx-stories article');
  expect(Math.round(card.x)).toBe(432);
  expect(Math.round(card.y)).toBe(164);
  expect(Math.round(card.width)).toBe(440);
  await expect(page.locator('.tx-gh-weekdays')).toHaveText('MonWedFri');
  const menu = page.locator('.tx-nav-menu-toggle');
  await menu.click();
  await expect(menu).toHaveAttribute('aria-expanded','true');
  await page.keyboard.press('Escape');
  await expect(menu).toHaveAttribute('aria-expanded','false');
});
