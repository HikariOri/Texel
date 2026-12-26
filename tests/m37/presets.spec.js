import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';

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

test('GitHub tabs retain the header, URL history and nested links', async ({page}) => {
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('response', response => { if (!response.ok()) errors.push(response.url()); });
  await page.goto(base+'index.html');
  await expect(page).toHaveTitle('HikariOri (Yao J.)');
  const header = await page.locator('.tx-topbar').elementHandle();
  const tab = id => page.locator('[data-nav=' + id + ']');
  const tabBoxes = () => page.evaluate(() =>
    [...document.querySelectorAll('.tx-topbar .tx-nav-links a[data-nav]')].map(a => {
      const r = a.getBoundingClientRect();
      return [a.dataset.nav, Math.round(r.x), Math.round(r.width)];
    }),
  );
  const initialTabs = await tabBoxes();
  await tab('books').click();
  await expect(page).toHaveURL(base + 'books/index.html');
  await expect(page).toHaveTitle('Your Books');
  await expect(tab('books')).toHaveAttribute('aria-current','page');
  expect(await tabBoxes()).toEqual(initialTabs);
  expect(await header.evaluate(el => el.isConnected)).toBe(true);
  await tab('archives').click();
  await expect(page).toHaveURL(base + 'blog/archives/index.html');
  await expect(page).toHaveTitle('Your Archives');
  expect(await page.locator('.tx-graph-link').evaluate(el=>el.href)).toBe(base+'graph.html');
  expect(await page.locator('.tx-brand').evaluate(el=>el.href)).toBe(base+'index.html');
  await expect(page.locator('link[rel=canonical]')).toHaveAttribute('href',/blog\/archives\//);
  await page.goBack();
  await expect(page).toHaveTitle('Your Books');
  await expect(tab('books')).toHaveAttribute('aria-current','page');
  await page.goForward();
  await expect(page).toHaveTitle('Your Archives');
  await expect(tab('archives')).toHaveAttribute('aria-current','page');
  await tab('syntax').click();
  await expect(page).toHaveTitle('Syntax · HikariOri');
  const input = page.locator('.tx-catalog input');
  await input.fill('no-such-example-123');
  await expect(page.locator('.tx-catalog [role=status]')).toBeVisible();
  await page.setViewportSize({width:375,height:810});
  for (const id of ['categories','series','tags','about']) {
    await tab(id).click();
    await expect(page).toHaveTitle(({categories:'Your Categories',series:'Your Series',tags:'Your Tags',about:'About · HikariOri'})[id]);
    await expect(tab(id)).toHaveAttribute('aria-current','page');
    await expect(tab(id)).toBeInViewport({ratio:.99});
  }
  await tab('home').click();
  await expect(page).toHaveTitle('HikariOri (Yao J.)');
  await expect(page.locator('.tx-journal')).toBeVisible();
  expect(await header.evaluate(el=>el.isConnected)).toBe(true);
  await page.locator('.tx-author [data-qr]').first().click();
  await expect(page.locator('.tx-author dialog[open]')).toBeVisible();
  await page.keyboard.press('Escape');
  await page.locator('.tx-search-trigger').click();
  await expect(page.locator('.tx-search-input')).toBeVisible();
  await page.keyboard.press('Escape');
  expect(errors).toEqual([]);
  await choose(page,'folio');
  await expect(page).toHaveTitle('Texel');
  await expect(tab('blog')).not.toContainText('Posts');
});

test('GitHub browser titles track works and theme changes without changing sharing metadata', async ({page})=>{
  await page.goto(base+'blog/index.html');
  await expect(page).toHaveTitle('Your Posts');
  await expect(page.locator('.tx-reading-side')).toBeHidden();
  await choose(page,'source');
  await expect(page).toHaveTitle('文章 · Texel');
  await expect(page.locator('.tx-reading-side')).toBeVisible();
  await page.goto(base+'blog/knots/index.html');
  const title = '用一条参数曲线画出三叶结';
  await expect(page).toHaveTitle(title+' · Texel');
  await choose(page,'github');
  await expect(page).toHaveTitle('HikariOri/knots: '+title);
  await expect(page.locator('meta[property="og:title"]')).toHaveAttribute('content',title);
  await expect(page.locator('link[rel=icon]')).toHaveAttribute('href',/assets\/favicon\.svg$/);
  await page.goto(base+'books/algebra/index.html');
  await expect(page).toHaveTitle('HikariOri/algebra: 线性代数');
  await page.goto(base+'books/algebra/chapters/ch-ch-matrices.html');
  await expect(page).toHaveTitle('矩阵 · HikariOri/algebra');
  await choose(page,'source');
  await expect(page).toHaveTitle('矩阵 · 线性代数');
});

test('GitHub tab loading, superseded clicks and static fallback', async ({page}) => {
  await page.emulateMedia({reducedMotion:'reduce'});
  await page.goto(base+'index.html');
  let release;
  const gate = new Promise(resolve => { release = resolve; });
  await page.route('**/books/index.html', async route => {
    if (route.request().isNavigationRequest()) return route.continue();
    await gate;
    await route.continue();
  });
  await page.locator('[data-nav=books]').click();
  await expect(page.locator('.tx-tab-progress')).toBeVisible();
  await expect(page.locator('.tx-tab-progress')).toHaveCSS('height','3px');
  await expect(page.locator('.tx-nav-links')).toHaveAttribute('aria-busy','true');
  await page.locator('[data-nav=blog]').click();
  await expect(page.locator('.tx-feed-item').first()).toBeVisible();
  release();
  await expect(page.locator('.tx-tab-progress')).toHaveCount(0);
  await expect(page).toHaveURL(base+'blog/index.html');
  await expect(page.locator('.tx-nav-links')).not.toHaveAttribute('aria-busy','true');
  await page.route('**/tags/index.html', route=>route.request().isNavigationRequest() ? route.continue() : route.abort());
  await page.locator('[data-nav=tags]').click();
  await expect(page).toHaveURL(base+'tags/index.html');
  await expect(page.locator('[data-nav=tags]')).toHaveAttribute('aria-current','page');
});

test('static tab destinations work without JavaScript and outside GitHub', async ({browser,page}) => {
  const plain = await browser.newPage({javaScriptEnabled:false});
  try {
    await plain.goto(base+'index.html');
    await expect(plain).toHaveTitle('HikariOri (Yao J.)');
    await expect(plain.locator('.tx-gh-facts time')).toHaveText('Asia/Shanghai');
    await plain.locator('[data-nav=books]').click();
    await expect(plain).toHaveURL(base+'books/index.html');
    await expect(plain).toHaveTitle('Your Books');
    await expect(plain.locator('.tx-work-list .tx-work-item').first()).toBeVisible();
  } finally {
    await plain.close();
  }
  const policy = page.locator('meta[http-equiv="Content-Security-Policy"]');
  await page.goto(base+'index.html');
  await expect(policy).toHaveAttribute('content', /connect-src 'self'/);
  await choose(page,'folio');
  const next = page.waitForRequest(r => r.isNavigationRequest() && r.url() === base+'books/index.html');
  await page.locator('[data-nav=books]').click();
  await next;
  await expect(page.locator('html')).toHaveAttribute('data-preset','folio');
  await page.goto(base+'blog/circle/index.html');
  await expect(policy).toHaveAttribute('content', /connect-src 'none'/);
});

test('GitHub cards show consistent category colors and preserve other layouts', async ({page}) => {
  await page.goto(base+'index.html');
  const cards = page.locator('.tx-stories article');
  const categories = cards.locator('.tx-gh-category');
  await expect(categories).toHaveText(['数学','图形学','图形学','数学','图形学','数学']);
  for (const i of [0,3,5]) await expect(categories.nth(i).locator('i')).toHaveCSS('background-color','rgb(49, 120, 198)');
  for (const i of [1,2,4]) await expect(categories.nth(i).locator('i')).toHaveCSS('background-color','rgb(243, 75, 125)');
  await expect(cards.first().locator('time svg')).toBeVisible();
  await expect(cards.first().locator('small em')).toContainText('min');
  await choose(page,'atlas');
  await expect(categories.first()).toBeHidden();
  await expect(cards.first().locator('small > span').first()).toBeVisible();
  await choose(page,'folio');
  await expect(categories.first()).toBeHidden();
  await expect(page.locator('.tx-fl-home [data-tx-part="card"]').first()).toBeVisible();
});

test('GitHub header control sizes and avatar ring', async ({page}) => {
  await page.goto(base + 'index.html');
  await choose(page,'github');
  for (const width of [1440, 768, 375]) {
    await page.setViewportSize({width,height:850});
    for (const name of ['nav-menu-toggle','search-trigger','graph-link','theme-toggle','preset-trigger','gh-avatar']) {
      const control = page.locator('.tx-topbar .tx-' + name);
      await expect(control).toBeVisible();
      const box = await control.boundingBox();
      expect(box.height, name).toBe(32);
      if (width <= 768 || !['search-trigger','preset-trigger'].includes(name)) {
        expect(box.width, name).toBe(32);
      }
    }
    const avatar = page.locator('.tx-gh-avatar');
    await expect(avatar).toHaveCSS('border-top-width','0px');
    await expect(avatar).toHaveCSS('box-shadow',/0px 0px 0px 1px/);
    const command = page.locator('.tx-topbar .tx-gh-command');
    if (width === 1440) {
      await expect(command).toBeVisible();
      const search = page.locator('.tx-topbar .tx-search-trigger');
      const searchBox = await search.boundingBox();
      const cmdBox = await command.boundingBox();
      expect([searchBox.width,searchBox.height]).toEqual([222,32]);
      expect([cmdBox.width,cmdBox.height]).toEqual([24,24]);
      expect(Math.round(searchBox.x + searchBox.width - cmdBox.x - cmdBox.width)).toBe(4);
      expect(Math.round(cmdBox.y - searchBox.y)).toBe(4);
      await expect(search).toHaveCSS('transition-property','none');
      await expect(command).toHaveCSS('transition-property','none');
      await expect(command).toHaveCSS('border-radius','4px');
      await search.hover({position:{x:40,y:16}});
      await expect(search).toHaveCSS('background-color','rgba(0, 0, 0, 0)');
      await command.hover();
      await expect(command).not.toHaveCSS('background-color','rgba(0, 0, 0, 0)');
      await expect(command.locator('.tx-gh-command-tip')).toHaveCSS('opacity','1');
      await page.mouse.move(0,0);
      await expect(command.locator('.tx-gh-command-tip')).toBeHidden();
    } else {
      await expect(command).toBeHidden();
    }
  }
});

test('preset picker, responsive layouts and shared page state', async ({page}) => {
  await page.goto(base + 'index.html');
  await expect(page.locator('.tx-preset-trigger')).toBeVisible({timeout:2000});
  await expect(page.locator('[data-choice]')).toHaveCount(18);
  for (const width of [1366, 375]) {
    await page.setViewportSize({width,height:850});
    for (const id of presets) {
      await choose(page,id);
      await expect(page.locator(id === 'folio' ? '.tx-fl-home a' : '.tx-stories a').first()).toBeVisible();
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
  await page.locator('[data-nav=books]').click();
  await page.locator('.tx-work-item a[href="notes/index.html"]').click();
  await page.locator('.tx-sidebar-tree a[href$="integral.html"]').click();
  await expect(page.locator('.tx-nb-output').first()).toContainText('0.841471');
  await expect(page.locator('.tx-prose .katex').first()).toBeVisible();
  await page.locator('.tx-prose .tx-ref').first().hover();
  await expect(page.locator('.tx-hover-card')).toBeVisible();
  await expect(page.locator('.tx-font-toggle')).toBeHidden();
  await choose(page,'gazette');
  await page.locator('.tx-font-toggle').click();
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
  await expect(page.locator('table.tx-table').first()).toBeVisible();
  await expect(page.locator('table[data-table-style]')).toHaveCount(0);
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

test('GitHub profile scrolls both navigation rows together with the content', async ({page})=>{
  for (const width of [2560,375]) {
    await page.setViewportSize({width,height:width===2560 ? 1270 : 720});
    await page.goto(base+'index.html');
    await page.waitForSelector('body[data-math-ready]');
    await page.evaluate(()=>document.fonts.ready);
    const positions = () => page.evaluate(()=>['.tx-topbar','.tx-nav-links','.tx-author','.tx-stories']
      .map(selector=>document.querySelector(selector).getBoundingClientRect().top));
    const initial = await positions();
    await page.mouse.move(width/2,300);
    await page.mouse.wheel(0,180);
    await expect.poll(()=>page.evaluate(()=>scrollY)).toBeGreaterThan(100);
    const offset = await page.evaluate(()=>scrollY);
    expect(await positions()).toEqual(initial.map(y=>y-offset));
    await expect(page.locator('.tx-topbar')).not.toBeInViewport();
    await page.evaluate(()=>scrollTo({top:0,behavior:'instant'}));
    expect(await positions()).toEqual(initial);
  }
  await choose(page,'source');
  await expect(page.locator('.tx-topbar')).toHaveCSS('position','sticky');
});

test('GitHub profile and Source list', async ({page}) => {
  await page.setViewportSize({width:1440,height:900});
  await page.goto(base+'index.html');
  await choose(page,'github');
  const boxes = () => page.locator('.tx-stories article').evaluateAll(nodes =>
    nodes.slice(0,2).map(n => n.getBoundingClientRect().x));
  await expect(page.locator('.tx-shelf')).toBeHidden();
  const [first,second] = await boxes();
  expect(second).toBeGreaterThan(first);
  expect((await page.locator('.tx-author').boundingBox()).x).toBeLessThan(first);
  await choose(page,'source');
  await expect(page.locator('.tx-shelf')).toBeVisible();
  const [a,b] = await boxes();
  expect(a).toBe(b);
});

test.describe('GitHub contributions',()=>{
// Keep the rolling calendar stable as the real clock advances.
test.beforeEach(async ({page}) => {
  await page.clock.setFixedTime(new Date('2026-12-21T12:00:00Z'));
});

test('GitHub calendar distinguishes selection from keyboard focus', async ({page}) => {
  for (const [colorScheme,blue] of [['dark','rgb(31, 111, 235)'],['light','rgb(9, 105, 218)']]) {
    await page.emulateMedia({colorScheme});
    await page.goto(base+'index.html');
    const day = page.locator('[data-date="2026-12-18"]');
    const empty = page.locator('[data-date="2026-12-17"]');
    await day.click();
    await page.mouse.move(1,1);
    await expect(day).toHaveCSS('outline-style','none');
    await expect(day).toHaveCSS('opacity','1');
    await expect(empty).toHaveCSS('opacity','0.5');
    await expect(page.locator('.tx-gh-key i').first()).toHaveCSS('opacity','1');
    await day.click();
    await expect(day).toHaveAttribute('aria-pressed','false');
    await expect(empty).toHaveCSS('opacity','1');
    await expect(page.locator('.tx-gh-month')).toHaveText('December 2026');
    await page.keyboard.press('ArrowUp');
    await expect(empty).toHaveCSS('outline','2px solid '+blue);
    await expect(empty).toHaveCSS('outline-offset','-1px');
    await expect(empty).toHaveCSS('box-shadow','none');
    await page.keyboard.press('Enter');
    await expect(empty).toHaveCSS('opacity','1');
    await expect(day).toHaveCSS('opacity','0.5');
    await page.getByRole('button',{name:'Clear filter'}).click();
    await expect(day).toHaveCSS('opacity','1');
    await expect(page.locator('.tx-gh-days [aria-pressed=true]')).toHaveCount(0);
  }
});

test('GitHub shows older months below a selected day and resets on a second click', async ({page}) => {
  await page.goto(base+'index.html');
  const panel = page.locator('.tx-gh-year:visible');
  const headings = panel.locator('.tx-gh-month');
  const more = panel.getByRole('button',{name:'Show more activity'});
  const may = panel.locator('[data-date="2026-05-04"]');
  await may.click();
  await expect(headings).toHaveText(['May 4, 2026']);
  await expect(more).toBeVisible();
  await more.click();
  await expect(headings).toHaveText(['May 4, 2026','April 2026']);
  await expect(panel.locator('time')).toHaveText(['May 4','Apr 10']);
  await expect(may).toHaveAttribute('aria-pressed','true');
  await more.click();
  await expect(headings).toHaveText(['May 4, 2026','April 2026','March 2026']);
  await more.click();
  await expect(headings.last()).toHaveText('February 2026');
  await expect(more).toBeHidden();
  await may.click();
  await expect(headings).toHaveText(['December 2026']);
  await expect(more).toBeVisible();
  await expect(panel.locator('[aria-pressed=true]')).toHaveCount(0);
  await expect(panel.locator('.tx-gh-clear')).toBeHidden();
});

test('GitHub keeps the same date under the pointer for a second click near the page bottom', async ({page}) => {
  for (const [width,date] of [[1440,'2026-12-12'],[375,'2026-12-17']]) {
    await page.setViewportSize({width,height:960});
    await page.goto(base+'index.html');
    await page.waitForSelector('body[data-math-ready]');
    const cell = page.locator('[data-date="'+date+'"]');
    await cell.evaluate(el=>el.scrollIntoView({inline:'center',behavior:'instant'}));
    await page.evaluate(()=>window.scrollTo({top:document.documentElement.scrollHeight,behavior:'instant'}));
    const {x,y,width:w,height:h} = await cell.boundingBox();
    const click = ()=>page.mouse.click(x+w/2,y+h/2);
    await click();
    await expect(cell).toHaveAttribute('aria-pressed','true');
    expect((await cell.boundingBox()).y).toBeCloseTo(y,0);
    await click();
    await expect(cell).toHaveAttribute('aria-pressed','false');
    await expect(page.locator('.tx-gh-month')).toHaveText('December 2026');
    await expect(page.locator('.tx-gh-clear')).toBeHidden();
    await expect(page.locator('.tx-gh-days button').first()).toHaveCSS('opacity','1');
  }
});

test('GitHub collapse keeps the summary still and pulls later content up at the page bottom', async ({page}) => {
  for (const width of [1440,375]) {
    await page.setViewportSize({width,height:860});
    await page.goto(base+'index.html');
    await page.waitForSelector('body[data-math-ready]');
    await page.evaluate(()=>window.scrollTo({top:document.documentElement.scrollHeight,behavior:'instant'}));
    const first = page.locator('.tx-gh-event summary').first();
    const next = page.locator('.tx-gh-event summary').nth(1);
    const top = async el=>(await el.boundingBox()).y;
    const before = await top(first);
    const below = await top(next);
    await first.locator('.octicon-fold').click();
    await expect(first.locator('.octicon-unfold')).toBeVisible();
    expect(await top(first)).toBeCloseTo(before,0);
    expect(await top(next)).toBeLessThan(below);
    await first.press('Enter');
    expect(await top(next)).toBeCloseTo(below,0);
    await first.press('Enter');
    expect(await top(first)).toBeCloseTo(before,0);
    expect(await top(next)).toBeLessThan(below);
  }
});

test('GitHub activity reflects public dates and stays scoped', async ({page}) => {
  await page.setViewportSize({width:1440,height:900});
  await page.goto(base+'index.html');
  await choose(page,'github');
  await expect(page.locator('.tx-gh-days > *')).toHaveCount(366);
  await expect(page.locator('.tx-gh-days > *').first()).toHaveAttribute('data-date','2025-12-21');
  await expect(page.locator('.tx-gh-days > *').last()).toHaveAttribute('data-date','2026-12-21');
  await expect(page.locator('.tx-gh-key [popover]')).toContainText('2025-12-21 to 2026-12-21');
  const chart = await page.locator('.tx-gh-chart').boundingBox();
  const grid = await page.locator('.tx-gh-days').boundingBox();
  const last = await page.locator('.tx-gh-days button').last().boundingBox();
  expect([grid.width,grid.height,last.x-grid.x,last.y-grid.y]).toEqual([686,88,676,13]);
  expect(Math.round(chart.x+chart.width-last.x-last.width)).toBe(15);
  const labels = await page.locator('.tx-gh-months span').evaluateAll(nodes=>nodes.map(n=>n.getBoundingClientRect().x));
  expect(labels.map(x=>x-grid.x)).toEqual([0,26,78,130,195,247,312,364,416,481,533,585,650]);
  await expect(page.locator('.tx-gh-months span')).toHaveText('Dec Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(' '));
  await expect(page.locator('.tx-gh-days [data-level]')).toHaveCount(10);
  await expect(page.locator('.tx-gh-activity input[type=radio]')).toHaveCount(1);
  const day = page.locator('.tx-gh-days button[data-date="2026-12-18"]');
  await day.evaluate(el=>el.scrollIntoView({block:'center'}));
  const y = await page.evaluate(()=>scrollY);
  await day.click();
  await expect(page).toHaveURL(base+'index.html');
  await expect(page.locator('.tx-gh-entry a')).toHaveAttribute('href','blog/knots/index.html');
  expect(await page.evaluate(()=>scrollY)).toBe(y);
  await expect(page.locator('.tx-jump-highlight')).toHaveCount(0);
  await choose(page,'source');
  await expect(page.locator('.tx-gh-activity')).toBeHidden();
});

test('activity rows, links and credit follow the profile layout', async ({page})=>{
  await page.setViewportSize({width:1440,height:900});
  await page.goto(base+'index.html');
  const panel = page.locator('.tx-gh-year:visible');
  const events = panel.locator('.tx-gh-event');
  await expect(events.first().locator('.tx-gh-marker .octicon-repo-push')).toBeVisible();
  await expect(events.locator('.tx-gh-marker .octicon-pencil')).toHaveCount(2);
  const first = events.first();
  const box = selector=>first.locator(selector).first().boundingBox();
  const summary = await box('summary');
  const row = await box('.tx-gh-entry');
  expect([row.y-summary.y,row.height]).toEqual([29,30]);
  expect(Math.round((await box('a')).x-row.x)).toBe(24);
  expect(Math.abs((await box('.tx-gh-topic')).x-row.x-511)).toBeLessThanOrEqual(2);
  const date = await box('time');
  expect(date.x+date.width).toBeCloseTo(row.x+row.width,1);
  expect((await first.boundingBox()).height).toBe(186);
  const more = panel.locator('.tx-gh-more');
  await expect(more).toHaveCSS('transition-duration','0.08s, 0.08s, 0.08s, 0.08s');
  const moreRestBorder = await more.evaluate(el=>getComputedStyle(el).borderColor);
  const moreRestColor = await more.evaluate(el=>getComputedStyle(el).color);
  await more.hover();
  await expect(more).toHaveCSS('transition-duration','0.1s');
  await expect(more).toHaveCSS('border-color',moreRestBorder);
  await expect(more).toHaveCSS('color',moreRestColor);
  await expect(more).toHaveCSS('text-decoration-line','none');
  const topics = page.locator('.tx-topics');
  const button = await more.boundingBox();
  const last = await events.last().boundingBox();
  expect(button.y-last.y-last.height).toBe(24);
  expect((await topics.boundingBox()).y-button.y-button.height).toBe(24);
  await expect(topics.locator('a').first()).toHaveCSS('font-size','12px');
  await expect(topics).toHaveCSS('line-height','18px');
  await expect(page.locator('.tx-footer')).toHaveText('© 2026 Yao J. · Built with Texel');
  await expect(page.locator('.tx-footer')).toHaveCSS('font-size','12px');
  await more.click();
  const decemberEnd = await events.last().boundingBox();
  const november = await panel.locator('[data-month="2026-11"] .tx-gh-month > span').boundingBox();
  expect(november.y-decemberEnd.y-decemberEnd.height).toBe(28);
  await page.setViewportSize({width:320,height:740});
  await expect(first.locator('.tx-gh-topic').first()).toBeHidden();
  await expect(first.locator('time').first()).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  await choose(page,'source');
  await expect(topics).not.toHaveCSS('font-size','12px');
});

test('GitHub monthly activity groups creations and updates for both posts and books', async ({page}) => {
  await page.goto(base+'index.html');
  const activity = page.locator('.tx-gh-year:visible');
  const december = activity.locator('[data-month="2026-12"]');
  await expect(december.locator('h3')).toHaveText('December 2026');
  await expect(december.locator('summary')).toHaveText(['Created 4 posts','Updated 1 post','Updated 1 book']);
  await expect(december.locator('time')).toHaveText(['Dec 18','Dec 16','Dec 14','Dec 12','Dec 15','Dec 12']);
  await expect(december.getByRole('link',{name:'线性代数'})).toHaveAttribute('href','books/algebra/index.html');
  const more = activity.getByRole('button',{name:'Show more activity'});
  await expect(activity.locator('h3')).toHaveText(['December 2026']);
  await more.click();
  await expect(activity.locator('h3')).toHaveText(['December 2026','November 2026']);
  await expect(activity.getByText('Yao J. had no activity during this period.')).toBeVisible();
  await more.click();
  await more.click();
  const september = activity.locator('[data-month="2026-09"]');
  await expect(september.locator('summary')).toHaveText('Created 1 book');
  await expect(september.locator('time')).toHaveAttribute('datetime','2026-09-01');
  await expect(activity.locator('.tx-gh-days [data-date="2026-12-12"]')).toHaveAttribute('data-count','2');
  await expect(activity.locator('.tx-gh-days [data-date="2026-12-15"]')).toHaveAttribute('data-count','1');
  await expect(activity.locator('.tx-gh-days [data-date="2026-09-01"]')).toHaveAttribute('data-count','1');
  const created = december.locator('details').first();
  await created.locator('summary').press('Enter');
  await expect(created.locator('a').first()).toBeHidden();
  await december.locator('summary').last().click();
  await activity.locator('.tx-gh-days [data-date="2026-12-12"]').click();
  await expect(activity.locator('summary')).toHaveText(['Created 1 post','Updated 1 book']);
  await expect(december.locator('time[datetime="2026-12-12"]:visible')).toHaveCount(2);
  await expect(activity.locator('h3')).toHaveText(['December 12, 2026']);
  await expect(more).toBeVisible();
  await page.keyboard.press('ArrowDown');
  await expect(activity.locator('[data-date="2026-12-13"]')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(activity.locator('h3')).toHaveText(['December 13, 2026']);
  await expect(activity.locator('summary')).toHaveCount(0);
  await expect(activity.getByText('Yao J. had no activity during this period.')).toBeVisible();
  await more.click();
  await expect(activity.locator('h3')).toHaveText(['December 13, 2026','November 2026']);
  await activity.getByRole('button',{name:'Clear filter'}).click();
  await expect(december.locator('summary')).toHaveText(['Created 4 posts','Updated 1 post','Updated 1 book']);
  await page.setViewportSize({width:320,height:740});
  await expect(december.locator('summary').last()).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
});

test('GitHub counts dated public works once per day, including updates without a creation date', async ({page}) => {
  await page.clock.setFixedTime(new Date('2026-04-05T12:00:00Z'));
  mkdirSync('target/m37',{recursive:true});
  const project = mkdtempSync('target/m37/works-');
  writeFileSync(project+'/texel.config.ts', "export default {theme:'github',includeDrafts:true};");
  for (const [slug,dates] of [
    ['first','date: 2025-03-01\nupdated: 2025-03-01'],
    ['second','updated: 2026-04-02'],
    ['third','updated: 2026-04-05'],
    ['draft','draft: true\ndate: 2027-04-06\nupdated: 2027-04-07'],
  ]) {
    const dir = project+'/books/'+slug;
    mkdirSync(dir,{recursive:true});
    writeFileSync(dir+'/index.md',`---\ntitle: ${slug}\n${dates}\nchapters: [intro.md]\n---\n`);
    writeFileSync(dir+'/intro.md','# Intro\n\nText.\n');
  }
  execFileSync(process.execPath,['packages/texel/dist/cli.js','build','--project',project]);
  await page.goto('http://127.0.0.1:18765/'+project.replaceAll('\\','/')+'/dist/index.html');
  const selected = page.locator('.tx-gh-year:visible');
  await expect(page.locator('.tx-gh-activity label')).toHaveText(['2026','2025']);
  await expect(page.locator('.tx-gh-activity > label:has(:checked)')).toHaveCSS('font-weight','400');
  await expect(selected.locator('summary')).toHaveText(['Updated 2 books']);
  await expect(selected.locator('.tx-gh-entry a')).toHaveText(['third','second']);
  await expect(selected.locator('.tx-gh-days [data-level]')).toHaveCount(2);
  await page.getByRole('radio',{name:'2025'}).check();
  await expect(selected.locator('h3')).toHaveText(['December 2025']);
  const more = selected.getByRole('button',{name:'Show more activity'});
  for(let i=0;i<9;i++) await more.click();
  await expect(more).toBeHidden();
  await expect(selected.locator('summary')).toHaveText(['Created 1 book']);
  await expect(selected.locator('.tx-gh-days [data-level]')).toHaveAttribute('data-count','1');
  await expect(selected.locator('h2').first()).toHaveText('1 contribution in 2025');
});

test('GitHub heatmap tooltips show exact daily counts without clipping', async ({page}) => {
  await page.emulateMedia({colorScheme:'dark'});
  await page.setViewportSize({width:1440,height:900});
  await page.goto(base+'index.html');
  const tip = page.locator('.tx-gh-day-tooltip');
  const day = date => page.locator('.tx-gh-days [data-date="'+date+'"]');
  await day('2026-07-15').hover();
  await expect(tip).toHaveText('No contributions on July 15th.');
  await expect(tip).toHaveCSS('background-color','rgb(61, 68, 77)');
  await expect(tip).toHaveCSS('font-size','12px');
  await expect(tip).toHaveCSS('border-radius','6px');
  await expect(tip).toBeInViewport({ratio:1});
  const cell = await day('2026-07-15').boundingBox();
  const box = await tip.boundingBox();
  expect(Math.abs(box.x+box.width/2-cell.x-cell.width/2)).toBeLessThan(1);
  expect(Math.round(cell.y-box.y-box.height)).toBe(4);
  for (const [date,ordinal] of [['01','1st'],['02','2nd'],['03','3rd'],['11','11th'],['12','12th'],['13','13th'],['21','21st']]) {
    await day('2026-07-'+date).hover();
    await expect(tip).toHaveText('No contributions on July '+ordinal+'.');
  }
  await page.mouse.move(1,1);
  await expect(tip).toBeHidden();
  await day('2026-12-18').focus();
  await expect(tip).toHaveText('1 contribution on December 18th.');
  await page.keyboard.press('Escape');
  await expect(tip).toBeHidden();
  await page.setViewportSize({width:320,height:740});
  for (const date of ['2025-12-21','2026-12-21']) {
    await day(date).hover();
    await expect(tip).toBeInViewport({ratio:1});
    await expect(day(date)).not.toHaveAttribute('title');
  }
  await day('2026-12-18').click();
  await expect(page).toHaveURL(base+'index.html');
  await expect(day('2026-12-18')).toHaveAttribute('aria-pressed','true');
  await expect(tip).toBeHidden();
});

test('GitHub uses English UI without translating author content', async ({page}) => {
  await page.goto(base+'index.html');
  const home = page.locator('[data-nav=home]');
  const author = page.locator('.tx-author h2');
  await expect(home).toHaveText('Overview');
  await expect(page.locator('[data-nav=blog]')).toContainText('Posts');
  await expect(page.locator('.tx-search-trigger')).toHaveAccessibleName('Search');
  await expect(page.locator('.tx-stories h2')).toHaveText('Latest posts');
  await expect(page.locator('.tx-gh-year h2').first()).toHaveText('11 contributions in the last year');
  await expect(author).toHaveText('Yao J.');
  await choose(page,'source');
  await expect(home).toHaveText('首页');
  await expect(page.locator('.tx-search-trigger')).toHaveAccessibleName('搜索');
  await expect(page.locator('.tx-stories h2')).toHaveText('最新文章');
  await page.reload();
  await expect(home).toHaveText('首页');
  await choose(page,'github');
  await expect(home).toHaveText('Overview');
  await expect(author).toHaveText('Yao J.');
});

test('clicking the highlighted year switches the rolling calendar to a calendar year', async ({page}) => {
  await page.goto(base+'index.html');
  const panel = page.locator('.tx-gh-year:visible');
  const heading = panel.locator('h2').first();
  const year = page.getByRole('radio',{name:'2026'});
  await expect(year).toBeChecked();
  await expect(heading).toHaveText('11 contributions in the last year');
  await panel.locator('[data-date="2026-12-18"]').click();
  await year.click();
  await expect(heading).toHaveText('11 contributions in 2026');
  await expect(panel.locator('[data-range]')).toHaveText('2026-01-01 to 2026-12-31');
  await expect(panel.locator('.tx-gh-days button')).toHaveCount(365);
  await expect(panel.locator('[aria-pressed=true]')).toHaveCount(0);
  await expect(panel.locator('.tx-gh-days button[tabindex="0"]')).toHaveAttribute('data-date','2026-12-31');
  await panel.locator('[data-date="2026-12-31"]').press('ArrowUp');
  await expect(panel.locator('[data-date="2026-12-30"]')).toBeFocused();
  await page.reload();
  await expect(heading).toHaveText('11 contributions in the last year');
});

test('GitHub calendar leads directly to publishing activity on desktop and mobile', async ({page}) => {
  await page.goto(base+'index.html');
  await expect(page.locator('.tx-gh-summary, .tx-gh-quarters, [id^=activity-settings-]')).toHaveCount(0);
  await expect(page.getByRole('button',{name:'Activity settings'})).toHaveCount(0);
  const timeline = page.locator('.tx-gh-timeline-header h2');
  await expect(timeline).toHaveText('Contribution activity');
  for (const width of [1440, 375, 320]) {
    await page.setViewportSize({width,height:900});
    await page.getByRole('button',{name:'Learn how we count contributions'}).click();
    await expect(page.getByText(/Only public posts and books/)).toBeInViewport({ratio:1});
    await page.keyboard.press('Escape');
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    const chart = await page.locator('.tx-gh-chart').boundingBox();
    expect(Math.round(chart.height)).toBe(width===320 ? 179 : 161);
    const rows = await page.locator('.tx-gh-weekdays span').evaluateAll(labels => {
      const top = document.querySelector('.tx-gh-days').getBoundingClientRect().top;
      return labels.map(label=>label.getBoundingClientRect().top-top);
    });
    expect(rows).toEqual([8,34,60]);
    expect(Math.round((await timeline.boundingBox()).y-chart.y-chart.height)).toBe(24);
    const top = (await timeline.boundingBox()).y;
    expect((await page.locator('.tx-gh-month > span').first().boundingBox()).y-top).toBe(44);
    expect((await page.locator('.tx-gh-event summary').first().boundingBox()).y-top).toBe(91);
  }
});

test('GitHub activity keeps overlapping dates distinct and includes leap day', async ({page}) => {
  await page.clock.setFixedTime(new Date('2025-01-01T12:00:00Z'));
  mkdirSync('target/m37',{recursive:true});
  const project = mkdtempSync('target/m37/activity-');
  writeFileSync(project+'/texel.config.ts', "export default {site:{title:'Archive'},theme:'github'};");
  for (const [i,date] of ['2025-01-01',...Array(5).fill('2024-02-29'),'2024-01-01'].entries()) {
    const dir = project+'/blogs/post-'+i;
    mkdirSync(dir,{recursive:true});
    writeFileSync(dir+'/index.md',`---\ntitle: Post ${i}\ndate: ${date}\n---\n\n# Post ${i}\n`);
  }
  execFileSync(process.execPath,['packages/texel/dist/cli.js','build','--project',project]);
  await page.goto('http://127.0.0.1:18765/'+project.replaceAll('\\','/')+'/dist/index.html');
  const selected = page.locator('.tx-gh-year:visible');
  await expect(selected.locator('h2').first()).toHaveText('7 contributions in the last year');
  await selected.getByRole('button',{name:'Show more activity'}).click();
  await expect(selected.locator('h3')).toHaveText(['January 2025','December 2024']);
  await expect(selected.getByText('Archive had no activity during this period.')).toBeVisible();
  await selected.locator('.tx-gh-days [data-level="4"]').click();
  await expect(selected.locator('.tx-gh-entry a')).toHaveCount(5);
  await page.mouse.move(1,1);
  await selected.locator('.tx-gh-days [data-level="4"]').hover();
  await expect(page.locator('.tx-gh-day-tooltip')).toHaveText('5 contributions on February 29th.');
  await page.getByRole('radio',{name:'2024'}).check();
  await expect(page.locator('.tx-gh-day-tooltip')).toBeHidden();
  await expect(selected.locator('h2').first()).toHaveText('6 contributions in 2024');
  await expect(selected.locator('.tx-gh-days > *')).toHaveCount(366);
  await selected.locator('.tx-gh-days [data-level="4"]').click();
  await expect(selected.locator('h3')).toHaveText(['February 29, 2024']);
  await expect(selected.locator('summary')).toHaveText(['Created 5 posts']);
  await page.getByRole('radio',{name:'2024'}).click();
  await expect(selected.locator('h3')).toHaveText(['December 2024']);
  await page.getByRole('radio',{name:'2025'}).check();
  await expect(selected.locator('h2').first()).toHaveText('1 contribution in 2025');
  await expect(selected.locator('h3')).toHaveText(['January 2025']);
});

test('new year without a post keeps both the rolling week and last year accessible',async ({page})=>{
  await page.clock.setFixedTime(new Date('2027-01-02T23:59:00Z'));
  await page.goto(base+'index.html');
  const panel = page.locator('.tx-gh-year:visible');
  await expect(page.getByRole('radio',{name:'2027'})).toBeChecked();
  await expect(panel.locator('.tx-gh-days button')).toHaveCount(371);
  await expect(panel.locator('.tx-gh-days button').last()).toHaveAttribute('data-date','2027-01-02');
  await expect(panel.locator('.tx-gh-month')).toHaveText('January 2027');
  await panel.getByText('Learn how we count contributions').click();
  await expect(panel.locator('[popover]')).toBeVisible();
  await page.keyboard.press('Escape');
  await panel.locator('[data-date="2026-12-18"]').click();
  await expect(panel.locator('.tx-gh-entry a')).toHaveCount(1);
  await page.getByRole('radio',{name:'2026'}).check();
  await expect(panel.locator('h2').first()).toHaveText('11 contributions in 2026');
  await expect(panel.locator('.tx-gh-days button')).toHaveCount(365);
  await expect(panel.locator('.tx-gh-month')).toHaveText('December 2026');
  await page.getByRole('radio',{name:'2027'}).click();
  await expect(panel.locator('h2').first()).toHaveText('0 contributions in 2027');
  await expect(panel.locator('.tx-gh-days [data-level]')).toHaveCount(0);
});

test('current month and count stop at today even with later public dates',async ({page})=>{
  await page.clock.setFixedTime(new Date('2026-12-13T00:01:00Z'));
  await page.goto(base+'index.html');
  await expect(page.locator('.tx-gh-days button')).toHaveCount(365);
  await expect(page.locator('.tx-gh-days button').last()).toHaveAttribute('data-date','2026-12-13');
  await expect(page.locator('.tx-gh-year h2').first()).toHaveText('7 contributions in the last year');
  await expect(page.locator('.tx-gh-entry time')).toHaveText(['Dec 12','Dec 12']);
});

test('static year archive is usable without JavaScript',async ({browser})=>{
  const page = await browser.newPage({javaScriptEnabled:false});
  try {
    await page.goto(base+'index.html');
    await expect(page.locator('.tx-gh-days button')).toHaveCount(365);
    await expect(page.locator('.tx-gh-entry')).toHaveCount(11);
    await expect(page.locator('.tx-gh-year h2').first()).toHaveText('11 contributions in 2026');
  } finally { await page.close(); }
});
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
  const octocat = await box('.tx-gh-mark svg');
  const brand = await box('.tx-brand-title');
  expect([octocat.y,octocat.height]).toEqual([16,32]);
  expect([brand.y,brand.height]).toEqual([20,24]);
  await expect(page.locator('.tx-brand-title')).toHaveCSS('line-height','24px');
  await expect(page.locator('.tx-gh-year h2').first()).toHaveCSS('display','block');
  await expect(page.locator('.tx-gh-calendar').first()).toHaveCSS('transform','none');
  await expect(page.locator('.tx-gh-weekdays')).toHaveText('MonWedFri');
  const menu = page.locator('.tx-nav-menu-toggle');
  await menu.click();
  await expect(menu).toHaveAttribute('aria-expanded','true');
  await page.keyboard.press('Escape');
  await expect(menu).toHaveAttribute('aria-expanded','false');
});

test('GitHub uses Primer typography and Octicons only while active', async ({page}) => {
  await page.goto(base+'blog/knots/index.html');
  await choose(page,'github');
  const icon = page.locator('[data-nav=home] .octicon');
  await expect(icon).toBeVisible();
  const prose = page.locator('main .tx-prose').first();
  await expect(prose).toHaveCSS('font-size','16px');
  await expect(prose).toHaveCSS('line-height','24px');
  await choose(page,'source');
  await expect(icon).toBeHidden();
});

test('GitHub uses Primer fonts without overwriting the saved reader font', async ({page}) => {
  await page.goto(base+'books/syntax/chapters/ch-code.html');
  const toggle = page.locator('.tx-font-toggle');
  const prose = page.locator('main .tx-prose').first();
  await choose(page,'source');
  await toggle.click();
  await expect(page.locator('html')).toHaveAttribute('data-font','serif');
  const serif = await prose.evaluate(el=>getComputedStyle(el).fontFamily);
  await choose(page,'github');
  await page.reload();
  await expect(toggle).toBeHidden();
  for (const selector of ['body','.tx-brand-title','main .tx-prose','main h1','.tx-theme-toggle']) {
    await expect(page.locator(selector).first()).toHaveCSS('font-family',/^"Mona Sans VF",/);
  }
  await expect(page.locator('main pre code').first()).toHaveCSS('font-family',/^ui-monospace, SFMono-Regular,/);
  await choose(page,'source');
  await expect(toggle).toBeVisible();
  await expect(prose).toHaveCSS('font-family',serif);
  await expect(page.locator('html')).toHaveAttribute('data-font','serif');
});

test('GitHub selects the Simplified Chinese fallback only for matching pages', async ({page}) => {
  await page.goto(base+'index.html');
  const title = page.locator('.tx-stories h3 span').first();
  await expect(page.locator('html')).toHaveAttribute('lang','zh-CN');
  await expect(title).toHaveCSS('font-family',/"Noto Sans SC", sans-serif/);
  await expect(title).toHaveCSS('font-weight','500');
  await expect(title).toHaveCSS('font-size','14px');
  await expect(title).toHaveCSS('line-height','21px');
  await choose(page,'source');
  await expect(title).not.toHaveCSS('font-family',/^"Mona Sans VF",/);
  await choose(page,'github');
  await page.goto(base+'blog/circle/index.html');
  await expect(page.locator('html')).toHaveAttribute('lang','ja');
  await expect(page.locator('main .tx-prose').first()).not.toHaveCSS('font-family',/Noto Sans SC/);
});

test('GitHub status expands from its left edge on hover and focus',async ({page})=>{
  await page.setViewportSize({width:1440,height:900});
  await page.emulateMedia({colorScheme:'dark'});
  await page.goto(base+'index.html');
  const badge = page.locator('.tx-gh-status');
  const message = badge.locator('.tx-gh-status-text');
  const icon = badge.locator('.tx-gh-status-icon');
  await expect(icon).toHaveText('🏠');
  await expect(icon).toHaveCSS('font-size','15px');
  await expect(icon).toHaveCSS('line-height','20px');
  await expect(message).toBeHidden();
  const before = await badge.boundingBox();
  expect([before.width,before.height]).toEqual([38,38]);
  const iconBefore = await icon.boundingBox();
  const restingShadow = await badge.evaluate(el=>getComputedStyle(el).boxShadow);
  await badge.evaluate(el=>el.addEventListener('transitionrun', event=>{
    if (event.propertyName!=='width') return;
    const expand = el.getAnimations().find(a=>a.transitionProperty==='width');
    expand.pause();
    expand.currentTime = 80;
  },{once:true}));
  await badge.hover();
  await expect.poll(()=>badge.evaluate(el=>el.getAnimations().some(a=>a.playState==='paused'))).toBe(true);
  const during = await badge.boundingBox();
  expect(during.width).toBeGreaterThan(before.width);
  expect(during.height).toBe(before.height);
  const hoverShadow = await badge.evaluate(el=>getComputedStyle(el).boxShadow);
  expect(hoverShadow).not.toBe('none');
  expect(hoverShadow).not.toBe(restingShadow);
  expect(await icon.boundingBox()).toEqual(iconBefore);
  await expect(message).toHaveCSS('text-overflow','ellipsis');
  expect(await message.evaluate(el=>el.scrollWidth>el.clientWidth)).toBe(true);
  await badge.evaluate(el=>el.getAnimations().forEach(a=>a.finish()));
  expect((await badge.boundingBox()).width).toBeGreaterThan(during.width);
  await expect(message).toHaveText('Working from home');
  await expect(message).toBeVisible();
  await expect(badge).toHaveCSS('border-color','rgb(158, 106, 3)');
  expect((await badge.boundingBox()).x).toBe(before.x);
  await page.mouse.move(0,0);
  expect(await badge.boundingBox()).toEqual(before);
  await expect(badge).toHaveCSS('box-shadow',restingShadow);
  await expect(message).toBeHidden();
  await page.emulateMedia({reducedMotion:'reduce'});
  await page.keyboard.press('Tab');
  await badge.focus();
  await expect(message).toBeVisible();
  await expect(badge).toHaveCSS('box-shadow',hoverShadow);
  expect(await badge.evaluate(el=>el.getAnimations({subtree:true}).length)).toBe(0);
  await page.setViewportSize({width:375,height:800});
  await expect(badge).toBeHidden();
});

test('GitHub profile shows configured accounts and a live clock in the author time zone', async ({page})=>{
  await page.clock.install({time:new Date('2026-12-21T15:15:00Z')});
  await page.goto(base+'index.html');
  const profile = page.locator('.tx-author');
  await expect(profile.locator('h2')).toHaveText('Yao J.');
  await expect(profile.locator('.tx-gh-account')).toHaveText('HikariOri');
  await expect(page.locator('.tx-brand-title')).toHaveText('HikariOri');
  await expect(profile.locator('.tx-gh-follow')).toHaveCount(0);
  const stats = profile.locator('.tx-stats');
  await expect(stats).toBeVisible();
  await expect(stats).toHaveCSS('display','block');
  await expect(stats).toHaveCSS('font-size','14px');
  await expect(stats).toHaveCSS('line-height','21px');
  await expect(stats.locator('> svg.octicon-graph')).toHaveCSS('vertical-align','text-bottom');
  await expect(stats.locator('a')).toHaveCount(4);
  await expect(stats.locator('a').first()).toHaveCSS('font-size','14px');
  const firstStat = await stats.locator('b').first().boundingBox();
  const secondStat = await stats.locator('b').nth(1).boundingBox();
  expect(firstStat.y).toBe(secondStat.y);
  const facts = profile.locator('.tx-gh-facts');
  const social = profile.locator('.tx-social');
  await expect(social).toHaveCSS('flex-direction','column');
  await expect(social.locator('> a').first()).toHaveCSS('border-top-width','0px');
  await expect(social.locator('> a').first().locator('svg.octicon-mark-github')).toBeVisible();
  await expect(social.locator('> a').nth(1).locator('svg.octicon-mail')).toBeVisible();
  await expect(social.locator('> a').first().locator('svg:not(.octicon)')).toBeHidden();
  const siteTotal = profile.locator('.tx-site-total');
  await expect(siteTotal).toBeVisible();
  await expect(siteTotal.locator('.tx-gh-links')).toHaveText('Site total');
  await expect(siteTotal.locator('.tx-gh-total-item')).toHaveCount(2);
  await expect(siteTotal.locator('.tx-gh-total-item').first()).toHaveText(/\d{1,3}(,\d{3})+ words/);
  await expect(siteTotal.locator('.tx-gh-total-item').first().locator('svg.octicon-typography')).toBeVisible();
  await expect(siteTotal.locator('.tx-gh-total-item').last()).toHaveText(/\d+ min/);
  await expect(siteTotal.locator('.tx-gh-total-item').last().locator('svg.octicon-clock')).toBeVisible();
  expect((await siteTotal.boundingBox()).y).toBeGreaterThan((await social.boundingBox()).y);
  await expect(facts).toContainText('Shenzhen, China');
  await expect(facts.locator('time')).toHaveText('23:15 (UTC +08:00)');
  await page.clock.fastForward(60000);
  await expect(facts.locator('time')).toHaveText('23:16 (UTC +08:00)');
  await expect(facts.locator('a')).toHaveText(['https://hikariori.github.io/','@lemon20772','yaojie963']);
  await expect(facts.locator('a').nth(1)).toHaveAttribute('href','https://x.com/lemon20772');
  await expect(facts.locator('a').last()).toHaveAttribute('href','https://www.instagram.com/yaojie963/');
  const instagram = facts.locator('li').last().locator('svg');
  const iconBox = await instagram.boundingBox();
  expect([iconBox.width,iconBox.height]).toEqual([16,16]);
  expect((await facts.locator('a').last().boundingBox()).x-iconBox.x-iconBox.width).toBe(8);
  // The camera body and lens center are solid, with a cutout ring and flash.
  expect(await instagram.locator('path').evaluate(path=>
    [[3,8],[8,8],[4.5,8],[12.67,3.33]].map(([x,y])=>path.isPointInFill(new DOMPoint(x,y)))
  )).toEqual([true,true,false,false]);
  await expect(facts.locator('li')).toHaveCount(5);
  expect((await facts.boundingBox()).height).toBe(141);
  await page.setViewportSize({width:320,height:850});
  await expect(facts).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  await choose(page,'source');
  await expect(facts).toBeHidden();
  await expect(page.locator('.tx-brand-title')).toHaveText('Texel');
  await expect(profile.locator('.tx-stats')).toBeVisible();
  await expect(profile.locator('.tx-location')).toHaveText('Shenzhen, China');
});

test('GitHub keeps the bio separate from the muted account line', async ({page}) => {
  await page.goto(base+'index.html');
  const author = page.locator('.tx-author');
  const bio = author.getByText(/^Game programmer/);
  const account = author.getByText('HikariOri',{exact:true});
  for (const [width,colorScheme] of [[1440,'dark'],[375,'light']]) {
    await page.setViewportSize({width,height:900});
    await page.emulateMedia({colorScheme});
    await expect(bio).toHaveCSS('font-size','16px');
    await expect(bio).toHaveCSS('font-weight','400');
    await expect(bio).toHaveCSS('line-height','24px');
    await expect(bio).toHaveCSS('color',colorScheme==='dark' ? 'rgb(240, 246, 252)' : 'rgb(31, 35, 40)');
    await expect(bio).toHaveCSS('margin-bottom','16px');
    await expect(account).toHaveCSS('font-size','20px');
    await expect(account).toHaveCSS('font-weight','300');
    const box = await bio.boundingBox();
    const name = await account.boundingBox();
    expect(box.width).toBe((await author.boundingBox()).width);
    expect(box.y-name.y-name.height).toBeGreaterThanOrEqual(16);
  }
  await choose(page,'source');
  await expect(account).toBeHidden();
  await expect(bio).toBeVisible();
});

test('GitHub profile follows the captured breakpoints and type scale', async ({page}) => {
  await page.goto(base+'index.html');
  await choose(page,'github');
  const rect = async selector => {
    const {x,y,width,height} = await page.locator(selector).first().boundingBox();
    return [x,y,width,height].map(Math.round);
  };
  for (const [width,avatar,x,w] of [
    [1440,296,432,440], [1024,296,352,312], [1012,296,352,306],
    [1011,256,296,338], [820,256,296,242], [768,256,296,216],
    [767,123,16,735], [375,57,16,343],
  ]) {
    await page.setViewportSize({width,height:1100});
    const mobile = width < 768;
    expect(await rect('[data-nav=home]')).toMatchObject([16,60,expect.any(Number),32]);
    expect((await rect('.tx-author > img')).slice(2)).toEqual([avatar,avatar]);
    const card = await rect('.tx-stories article');
    expect([card[0],card[2]],String(width)).toEqual([x,w]);
    if (!mobile) expect(card[1]).toBe(164);
    const badge = await rect('.tx-gh-badge');
    expect(Math.abs(card[0]+w-badge[0]-badge[2]-25)).toBeLessThanOrEqual(1);
    await expect(page.locator('.tx-gh-days button').first()).toHaveCSS('width','10px');
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
  await expect(page.locator('.tx-author h2')).toHaveCSS('letter-spacing','normal');
  await expect(page.locator('.tx-author > a:not(.tx-gh-status)').first()).toHaveCSS('font-weight','500');
  await expect(page.locator('.tx-gh-badge').first()).toHaveCSS('font-weight','500');
  await expect(page.locator('[data-nav=home]')).toHaveCSS('border-radius','6px');
  await page.locator('.tx-nav-menu-toggle').click();
  const drawer = page.locator('.tx-gh-drawer');
  await expect(drawer).toBeVisible();
  await expect(page.locator('html')).toHaveCSS('overflow-y','hidden');
  await expect(drawer).toHaveCSS('border-radius','0px 12px 12px 0px');
  await expect(drawer.locator('a[data-drawer-path="about/index.html"]')).toBeInViewport();
  await expect(drawer.locator('.tx-gh-drawer-works li:visible')).toHaveCount(5);
  const more = drawer.locator('.tx-gh-drawer-more');
  await expect(more).toHaveText('Show more');
  await more.click();
  await expect(drawer.locator('.tx-gh-drawer-works li:visible')).toHaveCount(10);
  await expect(more).toHaveText('Show even more');
  await more.click();
  await expect(more).toBeHidden();
  await expect(page.locator('.tx-topbar .tx-nav-links')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(drawer).toBeHidden();
  await expect(page.locator('[data-nav=home]')).toBeVisible();
  await page.setViewportSize({width:1440,height:900});
  await page.locator('.tx-nav-menu-toggle').click();
  await expect(drawer).toBeVisible();
  await expect.poll(async ()=>Math.round((await drawer.boundingBox()).x)).toBe(0);
  const drawerBox = await drawer.boundingBox();
  expect([Math.round(drawerBox.width),Math.round(drawerBox.height)]).toEqual([320,900]);
  await drawer.locator('.tx-gh-drawer-search').click();
  await expect(more).toBeHidden();
  const filter = drawer.locator('.tx-gh-drawer-filter');
  await expect(filter).toBeVisible();
  await filter.fill('algebra');
  await expect(drawer.locator('.tx-gh-drawer-works li:visible')).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(drawer).toBeHidden();
  await choose(page,'source');
  await expect(drawer).toBeHidden();
  await expect(page.locator('[data-nav=home]')).toBeVisible();
});

test('GitHub keeps mobile controls and the current tab in reach', async ({page}) => {
  await page.setViewportSize({width:375,height:810});
  await page.goto(base+'index.html');
  const picker = page.locator('.tx-preset-trigger');
  await expect(picker.locator('.octicon').first()).toBeInViewport({ratio:1});
  await page.locator('.tx-author [data-qr]').first().click();
  await expect(page.locator('.tx-author dialog[open] img')).toBeInViewport({ratio:1});
  await page.keyboard.press('Escape');
  await expect(page.locator('.tx-author dialog[open]')).toHaveCount(0);
  await page.goto(base+'about/index.html');
  const current = page.locator('[data-nav=about][aria-current=page]');
  await expect(current).toBeInViewport({ratio:0.99});
  await page.setViewportSize({width:1440,height:810});
  await expect(current).toBeInViewport({ratio:0.99});
  await page.setViewportSize({width:320,height:810});
  await expect(current).toBeInViewport({ratio:0.99});
});

test('GitHub shows a title hint only over the post title or on keyboard focus', async ({page}) => {
  await page.emulateMedia({colorScheme:'dark'});
  await page.goto(base+'index.html');
  const card = page.locator('.tx-stories article').first();
  const title = card.locator('h3 > span').first();
  const hint = () => title.evaluate(el=>getComputedStyle(el,'::before').content);
  await card.hover({position:{x:8,y:8}});
  await expect(card.locator('a')).toHaveCSS('cursor','default');
  await expect(title).toHaveCSS('text-decoration-line','none');
  await title.hover();
  await expect(title).toHaveCSS('cursor','pointer');
  await expect(title).toHaveCSS('text-decoration-line','underline');
  await expect(title).toHaveCSS('text-decoration-color','rgb(68, 147, 248)');
  expect(await hint()).toContain(await title.innerText());
  expect(await title.evaluate(el=>getComputedStyle(el,'::before').backgroundColor)).toBe('rgb(61, 68, 77)');
  for (const selector of ['.tx-gh-badge','.tx-gh-category','time','em']) {
    await card.locator(selector).hover();
    await expect(card.locator(selector)).toHaveCSS('cursor','default');
    await expect(title).toHaveCSS('text-decoration-line','none');
    expect(await hint()).toBe('none');
  }
  await page.locator('.tx-stories header a').focus();
  await page.keyboard.press('Tab');
  await expect(card.locator('a')).toBeFocused();
  expect(await hint()).toContain(await title.innerText());
  await choose(page,'source');
  await title.hover();
  expect(await hint()).toBe('none');
});

test('GitHub hides the reading progress bar while scrolling', async ({page}) => {
  await page.goto(base+'index.html');
  await page.evaluate(()=>window.scrollTo(0,600));
  await expect(page.locator('.tx-back-to-top')).toBeVisible();
  const progress = page.locator('.tx-reading-progress');
  await expect(progress).toBeHidden();
  await choose(page,'source');
  // Reaching the non-sticky GitHub picker can return the document to the top.
  await page.evaluate(()=>window.scrollTo({top:600,behavior:'instant'}));
  await expect(progress).toBeVisible();
  await choose(page,'github');
  await expect(progress).toBeHidden();
});

test('GitHub colors take precedence over the shared reader palette', async ({page}) => {
  await page.emulateMedia({colorScheme:'dark'});
  await page.goto(base+'index.html');
  const overview = page.locator('[data-nav=home]');
  await expect(overview).toHaveCSS('color','rgb(240, 246, 252)');
  expect(await overview.evaluate(el=>getComputedStyle(el,'::after').backgroundColor)).toBe('rgb(247, 129, 102)');
  expect(await overview.evaluate(el=>getComputedStyle(el,'::after').borderRadius)).toBe('0px');
  await expect(page.locator('.tx-stories h3').first()).toHaveCSS('color','rgb(68, 147, 248)');
  await page.locator('.tx-theme-toggle').click();
  await expect(overview).toHaveCSS('color','rgb(31, 35, 40)');
  await expect(page.locator('.tx-stories h3').first()).toHaveCSS('color','rgb(9, 105, 218)');
});

test('GitHub Books and Posts pages match repository list layout with live filtering and sorting', async ({page}) => {
  await page.setViewportSize({width:1440,height:960});
  await page.emulateMedia({colorScheme:'dark'});
  await page.goto(base+'blog/index.html');
  await expect(page.locator('.tx-gh-profile-aside')).toBeVisible();
  const profileBox = await page.locator('.tx-gh-profile-aside').boundingBox();
  const listBox = await page.locator('.tx-gh-works-col').boundingBox();
  expect(Math.round(profileBox.width)).toBe(296);
  expect(Math.round(listBox.x - profileBox.x - profileBox.width)).toBe(24);
  await expect(page.locator('main.tx-home')).toHaveCSS('border-top-width','0px');
  await expect(page.locator('.tx-gh-works-col h1')).toBeHidden();
  await expect(page.locator('.tx-gh-list-toolbar')).toBeVisible();
  const initialCount = await page.locator('.tx-feed-item:visible').count();
  expect(initialCount).toBe(8);
  await expect(page.locator('.tx-feed-item .tx-gh-badge').first()).toHaveText('Post');
  await expect(page.locator('.tx-feed-item .tx-gh-category').first()).toBeVisible();
  await expect(page.locator('.tx-feed-item .tx-gh-topics a').first()).toBeVisible();
  // Filter by category and keyword, then clear
  await page.locator('.tx-gh-select-menu[data-gh-filter="category"] > summary').click();
  await page.locator('.tx-gh-select-menu[data-gh-filter="category"] .tx-gh-select-item[data-gh-option="图形学"]').click();
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(3);
  await expect(page.locator('.tx-gh-list-status')).toBeVisible();
  await page.locator('.tx-gh-list-search').fill('正弦波');
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(1);
  await expect(page.locator('.tx-feed-item:visible h2')).toHaveText('看见正弦波的相位');
  await page.locator('.tx-gh-list-search').fill('no-such-post-xyz');
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(0);
  await expect(page.locator('.tx-gh-list-empty')).toBeVisible();
  await page.locator('.tx-gh-list-clear').click();
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(initialCount);
  await expect(page.locator('.tx-gh-list-status')).toBeHidden();
  // Sort by name
  await page.locator('.tx-gh-select-menu[data-gh-sort] > summary').click();
  await page.locator('.tx-gh-select-menu[data-gh-sort] .tx-gh-select-item[data-gh-option="name"]').click();
  const firstByName = await page.locator('.tx-feed-item:visible h2').first().innerText();
  await page.locator('.tx-gh-select-menu[data-gh-sort] > summary').click();
  await page.locator('.tx-gh-select-menu[data-gh-sort] .tx-gh-select-item[data-gh-option="default"]').click();
  await expect(page.locator('.tx-feed-item:visible h2').first()).toHaveText('用一条参数曲线画出三叶结');
  expect(firstByName).not.toBe('用一条参数曲线画出三叶结');

  // Switch via GitHub tab navigation to Books and verify repository-style book rows + filter
  await page.locator('[data-nav=books]').click();
  await expect(page).toHaveURL(base+'books/index.html');
  await expect(page.locator('.tx-gh-profile-aside')).toBeVisible();
  await expect(page.locator('.tx-gh-works-col h1')).toBeHidden();
  await expect(page.locator('.tx-gh-list-toolbar')).toBeVisible();
  await expect(page.locator('.tx-work-item:visible')).toHaveCount(3);
  await expect(page.locator('.tx-work-item .tx-gh-badge').first()).toBeVisible();
  await page.locator('.tx-gh-list-search').fill('线性代数');
  await expect(page.locator('.tx-work-item:visible')).toHaveCount(2);
  await page.locator('.tx-gh-list-clear').click();
  await expect(page.locator('.tx-work-item:visible')).toHaveCount(3);

  // Mobile hides repeated profile aside and avoids horizontal overflow
  await page.setViewportSize({width:375,height:810});
  await expect(page.locator('.tx-gh-profile-aside')).toBeHidden();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);

  // Switching to Source hides GitHub list chrome and restores Source layout
  await choose(page,'source');
  await expect(page.locator('.tx-gh-list-toolbar')).toBeHidden();
  await expect(page.locator('.tx-gh-profile-aside')).toBeHidden();
  await expect(page.locator('main h1').first()).toBeVisible();
});

test('GitHub Post and Book reading pages use Primer document chrome, About panel and file-tree styles', async ({page}) => {
  await page.setViewportSize({width:1440,height:960});
  await page.emulateMedia({colorScheme:'dark'});
  // 1. Blog Post reading view
  await page.goto(base+'blog/knots/index.html');
  await expect(page.locator('.tx-gh-doc-header')).toBeVisible();
  await expect(page.locator('.tx-gh-doc-header')).toContainText('HikariOri');
  await expect(page.locator('.tx-gh-doc-header')).toContainText('knots');
  await expect(page.locator('.tx-gh-box-head')).toBeVisible();
  await expect(page.locator('.tx-gh-doc-aside')).toBeVisible();
  const asideBox = await page.locator('.tx-gh-doc-aside').boundingBox();
  const cardBox = await page.locator('.tx-post-card').boundingBox();
  expect(Math.round(asideBox.width)).toBe(296);
  expect(asideBox.x).toBeGreaterThan(cardBox.x + cardBox.width);
  await expect(page.locator('.tx-gh-doc-aside')).toContainText('About');
  await expect(page.locator('.tx-gh-doc-aside .tx-gh-category')).toContainText('数学');
  // 2. Book home & chapter reading views
  await page.goto(base+'books/notes/index.html');
  await expect(page.locator('.tx-gh-doc-header')).toBeVisible();
  await expect(page.locator('.tx-gh-doc-header')).toContainText('notes');
  await expect(page.locator('.tx-book-sidebar .tx-sidebar-title .octicon-repo')).toBeVisible();
  await expect(page.locator('.tx-contents .octicon').first()).toBeVisible();
  await page.goto(base+'books/notes/chapters/ch-markdown.html');
  await expect(page.locator('.tx-gh-doc-header')).toBeVisible();
  await expect(page.locator('.tx-gh-box-head')).toBeVisible();
  // Primer section heading & code block rules apply inside book chapter sections
  const sectionH2 = page.locator('.tx-prose > section > h2').first();
  await expect(sectionH2).toHaveCSS('border-bottom-width','1px');
  await expect(sectionH2).toHaveCSS('font-size','24px');
  // Traffic-light dots on code bars are hidden in GitHub preset
  const codeBarDot = await page.locator('.tx-code-bar').first().evaluate(el => getComputedStyle(el,'::before').display);
  expect(codeBarDot).toBe('none');
  // GitHub theme renders ALL tables with Primer borders and zebra striping (no per-table style overrides)
  const ghTableBorder = await page.locator('table.tx-table td').first().evaluate(el => getComputedStyle(el).borderTopWidth);
  expect(ghTableBorder).toBe('1px');
  const ghTableLeft = await page.locator('table.tx-table td').first().evaluate(el => getComputedStyle(el).borderLeftWidth);
  expect(ghTableLeft).toBe('1px');
  const ghZebraBg = await page.locator('table.tx-table tbody tr').nth(1).evaluate(el => getComputedStyle(el).backgroundColor);
  expect(ghZebraBg).not.toBe('rgba(0, 0, 0, 0)');
  await expect(page.locator('.tx-prose .tx-table-caption').first()).toHaveCSS('text-align','center');
  // Narrow viewport keeps reading pages free of horizontal overflow
  await page.setViewportSize({width:375,height:810});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
  await page.goto(base+'blog/knots/index.html');
  await expect(page.locator('.tx-gh-doc-aside')).toBeHidden();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
  // Switching to Source hides GitHub reading chrome
  await page.setViewportSize({width:1440,height:960});
  await choose(page,'source');
  await expect(page.locator('.tx-gh-doc-header')).toBeHidden();
  await expect(page.locator('.tx-gh-doc-aside')).toBeHidden();
  await expect(page.locator('.tx-gh-box-head')).toBeHidden();
});

test('GitHub reading views deduplicate desktop post chrome, pin post outline with scrollspy, and align book blocks', async ({page}) => {
  await page.setViewportSize({width:1440,height:960});
  await page.emulateMedia({colorScheme:'dark'});

  // 1. Desktop blog post deduplicates header metadata and slots the single TOC into sticky right rail
  await page.goto(base+'blog/knots/index.html');
  await expect(page.locator('.tx-post-header .tx-post-info')).toBeHidden();
  await expect(page.locator('.tx-post-header .tx-meta-line')).toBeHidden();
  await expect(page.locator('.tx-post-header .tx-tag-list')).toBeHidden();
  await expect(page.locator('.tx-post-card .tx-article-toc')).toHaveCount(0);
  const postOutline = page.locator('.tx-gh-aside-outline .tx-article-toc');
  await expect(postOutline).toBeVisible();
  await expect(page.locator('.tx-gh-aside-outline')).toHaveCSS('position','sticky');
  const outlineLinks = postOutline.locator('a');
  await expect(outlineLinks.first()).toHaveClass(/is-active/);
  // Scrolling to last section updates active outline link via scrollspy
  const lastHref = await outlineLinks.last().getAttribute('href');
  await page.locator(lastHref).scrollIntoViewIfNeeded();
  await page.evaluate(id => {
    const el = document.getElementById(id.slice(1));
    if (el) window.scrollTo(0, el.getBoundingClientRect().top + window.scrollY - 110);
  }, lastHref);
  await expect(outlineLinks.last()).toHaveClass(/is-active/);

  // Post with toc: false does not render right-rail outline
  await page.goto(base+'blog/geometry/index.html');
  await expect(page.locator('.tx-gh-aside-outline')).toHaveCount(0);

  // Mobile (< 1012px) restores inline post metadata and TOC inside the card when right rail is hidden
  await page.setViewportSize({width:375,height:810});
  await page.goto(base+'blog/knots/index.html');
  await expect(page.locator('.tx-gh-doc-aside')).toBeHidden();
  await expect(page.locator('.tx-post-header .tx-meta-line')).toBeVisible();
  await expect(page.locator('.tx-post-card .tx-article-toc')).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);

  // 2. Book views: consistent main width, chapter tags without list indent, single-border notebook output, Primer inline code everywhere
  await page.setViewportSize({width:1440,height:960});
  await page.goto(base+'books/notes/index.html');
  const homeMainBox = await page.locator('main.tx-book-main').boundingBox();
  expect(homeMainBox.width).toBeGreaterThanOrEqual(850);

  await page.goto(base+'books/notes/references.html');
  const refsMainBox = await page.locator('main.tx-book-main').boundingBox();
  expect(refsMainBox.width).toBeGreaterThanOrEqual(850);
  await expect(page.locator('.tx-prose > h1 + .tx-bibliography')).toHaveCSS('border-top-width','0px');

  await page.goto(base+'books/notes/chapters/ch-limits.html');
  await expect(page.locator('.tx-prose > ul.tx-tag-list')).toHaveCSS('padding-left','0px');
  // Primer semantic border colors on math environments (definition -> Primer dark accent #4493f8)
  await expect(page.locator('.tx-env[data-env="definition"]').first()).toHaveCSS('border-left-color','rgb(68, 147, 248)');

  await page.goto(base+'books/notes/chapters/ch-ch-integral.html');
  await expect(page.locator('.tx-nb-output pre').first()).toHaveCSS('border-top-width','0px');
  await expect(page.locator('.tx-nb-output pre').first()).toHaveCSS('background-color','rgba(0, 0, 0, 0)');

  await page.goto(base+'books/notes/chapters/ch-markdown.html');
  // Inline code inside tables and footnotes gets Primer pill styling
  await expect(page.locator('.tx-prose table code').first()).toHaveCSS('border-radius','6px');
  await expect(page.locator('.tx-footnotes code').first()).toHaveCSS('border-radius','6px');

  // Switching to Source restores inline post metadata and returns TOC inside .tx-post-card
  await page.goto(base+'blog/knots/index.html');
  await choose(page,'source');
  await expect(page.locator('.tx-post-header .tx-meta-line')).toBeVisible();
  await expect(page.locator('.tx-post-card .tx-article-toc')).toBeVisible();
  await expect(page.locator('.tx-gh-aside-outline')).toBeHidden();
});

test('GitHub Archives, Categories and Series views use two-column profile layout, Primer lists and live filtering', async ({page}) => {
  await page.setViewportSize({width:1440,height:900});
  await page.emulateMedia({colorScheme:'dark'});

  // 1. Archives: two-column profile layout + Commits-style year timeline + live filtering
  await page.goto(base+'blog/archives/index.html');
  await expect(page.locator('.tx-topbar')).toHaveCSS('position','relative');
  await expect(page.locator('.tx-gh-profile-aside')).toBeVisible();
  const archProfile = await page.locator('.tx-gh-profile-aside').boundingBox();
  const archCol = await page.locator('.tx-gh-works-col').boundingBox();
  expect(archProfile.x + archProfile.width).toBeLessThan(archCol.x);
  await expect(page.locator('.tx-gh-works-col > h1')).toBeHidden();
  await expect(page.locator('.tx-gh-list-toolbar')).toBeVisible();
  await expect(page.locator('.tx-archive-group .octicon-git-commit').first()).toBeVisible();
  await expect(page.locator('.tx-archive-list > li')).toHaveCount(8);
  // Filter by category and keyword
  await page.locator('.tx-gh-select-menu[data-gh-filter="category"] > summary').click();
  await page.locator('.tx-gh-select-menu[data-gh-filter="category"] .tx-gh-select-item[data-gh-option="图形学"]').click();
  await expect(page.locator('.tx-archive-list > li:visible')).toHaveCount(3);
  await page.locator('.tx-gh-list-search').fill('no-such-archive-xyz');
  await expect(page.locator('.tx-archive-group:visible')).toHaveCount(0);
  await expect(page.locator('.tx-gh-list-empty')).toBeVisible();
  await page.locator('.tx-gh-list-clear').click();
  await expect(page.locator('.tx-archive-list > li:visible')).toHaveCount(8);

  // 2. Categories index & detail: directory browser + subcategories + breadcrumb header
  await page.goto(base+'categories/index.html');
  await expect(page.locator('.tx-topbar')).toHaveCSS('position','relative');
  await expect(page.locator('.tx-gh-profile-aside')).toBeVisible();
  await expect(page.locator('.tx-gh-works-col > h1')).toBeHidden();
  await expect(page.locator('.tx-gh-box .tx-gh-box-head')).toBeVisible();
  await expect(page.locator('.tx-directory .octicon-file-directory').first()).toBeVisible();
  await expect(page.locator('.tx-directory .tx-gh-dir-preview').first()).toBeVisible();
  await page.locator('.tx-gh-list-search').fill('渲染管线');
  await expect(page.locator('.tx-directory > li:visible')).toHaveCount(1);
  await page.locator('.tx-gh-list-clear').click();
  await page.locator('.tx-directory a').filter({hasText:'数学'}).first().click();
  await expect(page.locator('.tx-gh-doc-header')).toBeVisible();
  await expect(page.locator('.tx-gh-profile-aside')).toBeVisible();
  await expect(page.locator('.tx-gh-works-col > h1.tx-gh-detail-title')).toBeVisible();
  await expect(page.locator('.tx-gh-subgroups a').first()).toBeVisible();
  await expect(page.locator('.tx-directory > li')).toHaveCount(5);

  // 3. Series index & detail: lists/milestones cards + ordered step badges
  await page.goto(base+'series/index.html');
  await expect(page.locator('.tx-topbar')).toHaveCSS('position','relative');
  await expect(page.locator('.tx-gh-profile-aside')).toBeVisible();
  await expect(page.locator('.tx-gh-works-col > h1')).toBeHidden();
  await expect(page.locator('.tx-directory .octicon-stack').first()).toBeVisible();
  await expect(page.locator('.tx-directory .tx-gh-series-preview').first()).toBeVisible();
  await page.locator('.tx-gh-list-search').fill('曲线');
  await expect(page.locator('.tx-directory > li:visible')).toHaveCount(1);
  await page.locator('.tx-directory > li:visible a').first().click();
  await expect(page.locator('.tx-gh-doc-header')).toBeVisible();
  await expect(page.locator('.tx-gh-works-col > h1.tx-gh-detail-title')).toBeVisible();
  await expect(page.locator('.tx-directory .tx-gh-step').first()).toHaveText('01');
  await expect(page.locator('.tx-directory a')).toHaveCount(2);

  // 4. Mobile zero overflow & Source theme isolation
  await page.setViewportSize({width:375,height:810});
  for (const route of ['blog/archives/index.html','categories/index.html','series/index.html']) {
    await page.goto(base+route);
    await expect(page.locator('.tx-gh-profile-aside')).toBeHidden();
    expect(await page.evaluate(()=>document.documentElement.scrollWidth), route).toBeLessThanOrEqual(375);
  }
  await page.setViewportSize({width:1440,height:900});
  await page.goto(base+'blog/archives/index.html');
  await choose(page,'source');
  await expect(page.locator('.tx-gh-profile-aside')).toBeHidden();
  await expect(page.locator('.tx-gh-list-toolbar')).toBeHidden();
});

test('github tags, about, and graph views use Primer layouts, filtering, and card parity', async ({page}) => {
  await page.setViewportSize({width:1440,height:900});
  await page.goto(base+'tags/index.html');
  await choose(page,'github');
  await page.evaluate(()=>{document.documentElement.dataset.theme='dark'});

  // 1. Tags: profile rail + scrolling topbar + synced cloud/section filter + Primer tag cards
  await expect(page.locator('.tx-gh-profile-aside')).toBeVisible();
  await expect(page.locator('.tx-gh-works-col > h1')).toBeHidden();
  const tagGeo = await page.evaluate(()=>({
    aside: document.querySelector('.tx-gh-profile-aside').getBoundingClientRect().right,
    col: document.querySelector('.tx-gh-works-col').getBoundingClientRect().left,
    pos: getComputedStyle(document.querySelector('.tx-topbar')).position,
  }));
  expect(tagGeo.aside).toBeLessThan(tagGeo.col);
  expect(tagGeo.pos).toBe('relative');

  const totalTags = await page.locator('.tx-tag-section').count();
  expect(totalTags).toBeGreaterThan(2);
  await expect(page.locator('.tx-gh-tag-head').first()).toBeVisible();
  await expect(page.locator('.tx-gh-list-head[data-gh-list-kind="tags"] .tx-gh-list-search')).toBeVisible();

  await page.locator('.tx-gh-list-search').fill('Desmos');
  await expect(page.locator('.tx-tag-section:visible')).toHaveCount(1);
  await expect(page.locator('.tx-tag-cloud .tx-tag-pill:visible')).toHaveCount(1);
  await expect(page.locator('.tx-gh-list-status')).toBeVisible();

  await page.locator('.tx-gh-list-search').fill('no-such-tag-zzz');
  await expect(page.locator('.tx-tag-section:visible')).toHaveCount(0);
  await expect(page.locator('.tx-tag-cloud')).toBeHidden();
  await expect(page.locator('.tx-gh-list-empty')).toBeVisible();

  await page.locator('.tx-gh-list-clear').click();
  await expect(page.locator('.tx-tag-section:visible')).toHaveCount(totalTags);
  await expect(page.locator('.tx-tag-cloud .tx-tag-pill:visible')).toHaveCount(totalTags);

  // 2. About: profile rail + Primer about.md document box + preserved heading id
  await page.goto(base+'about/index.html');
  await expect(page.locator('.tx-gh-profile-aside')).toBeVisible();
  const aboutGeo = await page.evaluate(()=>({
    aside: document.querySelector('.tx-gh-profile-aside').getBoundingClientRect().right,
    col: document.querySelector('.tx-gh-works-col').getBoundingClientRect().left,
    pos: getComputedStyle(document.querySelector('.tx-topbar')).position,
    fontSize: parseFloat(getComputedStyle(document.querySelector('.tx-prose')).fontSize),
    lineHeight: parseFloat(getComputedStyle(document.querySelector('.tx-prose')).lineHeight),
  }));
  expect(aboutGeo.aside).toBeLessThan(aboutGeo.col);
  expect(aboutGeo.pos).toBe('relative');
  expect(aboutGeo.fontSize).toBeCloseTo(16, 1);
  expect(aboutGeo.lineHeight).toBeCloseTo(24, 1);
  await expect(page.locator('.tx-gh-doc-box .tx-gh-box-head')).toContainText('about.md');
  await expect(page.locator('#sec-texel-post')).toBeVisible();

  // 3. Graph: Primer panels, bullet-free node list, and high-contrast dark primary CTA
  await page.goto(base+'graph.html');
  await page.evaluate(()=>{document.documentElement.dataset.theme='dark'});
  await expect(page.locator('#tx-graph-canvas canvas')).toBeVisible();
  await expect(page.locator('.tx-gh-graph-head')).toBeVisible();
  await expect(page.locator('#tx-graph-open')).toBeVisible();
  const graphStyle = await page.evaluate(()=>{
    const panel = getComputedStyle(document.querySelector('#tx-graph-preview'));
    const list = getComputedStyle(document.querySelector('#tx-graph-list'));
    const open = getComputedStyle(document.querySelector('#tx-graph-open'));
    return {
      panelBorder: parseFloat(panel.borderTopWidth),
      panelPad: parseFloat(panel.paddingTop),
      listStyle: list.listStyleType,
      openColor: open.color,
      openBg: open.backgroundColor,
    };
  });
  expect(graphStyle.panelBorder).toBeGreaterThanOrEqual(1);
  expect(graphStyle.panelPad).toBeGreaterThanOrEqual(10);
  expect(graphStyle.listStyle).toBe('none');
  expect(graphStyle.openColor).toBe('rgb(255, 255, 255)');
  expect(graphStyle.openBg).toBe('rgb(31, 111, 235)');

  // 4. Mobile zero overflow & Source theme isolation
  await page.setViewportSize({width:375,height:810});
  for (const route of ['tags/index.html','about/index.html','graph.html']) {
    await page.goto(base+route);
    if (route !== 'graph.html') await expect(page.locator('.tx-gh-profile-aside')).toBeHidden();
    expect(await page.evaluate(()=>document.documentElement.scrollWidth), route).toBeLessThanOrEqual(375);
  }
  await page.setViewportSize({width:1440,height:900});
  await page.goto(base+'tags/index.html');
  await choose(page,'source');
  await expect(page.locator('.tx-gh-profile-aside')).toBeHidden();
  await expect(page.locator('.tx-gh-list-toolbar')).toBeHidden();
  await page.goto(base+'about/index.html');
  await expect(page.locator('.tx-gh-profile-aside')).toBeHidden();
  await expect(page.locator('.tx-gh-box-head')).toBeHidden();
  await page.goto(base+'graph.html');
  expect(await page.evaluate(()=>getComputedStyle(document.querySelector('#tx-graph-list')).listStyleType)).toBe('none');
});

test('GitHub Posts and Books lists paginate with Primer Previous/Next controls by default and support disabling pagination', async ({page}) => {
  mkdirSync('target/m37', {recursive:true});
  const project = mkdtempSync('target/m37/pagination-');
  const writeConfig = (githubExpr) => writeFileSync(
    project+'/texel.config.ts',
    `import { defineThemeSet } from 'texel/theme';\nimport github from 'texel/themes/github';\nexport default { site: { title: 'Paginated' }, theme: defineThemeSet({ initial: ${githubExpr}, alternatives: ['source'] }) };\n`,
  );
  for (let i = 1; i <= 5; i++) {
    const slug = `post-${String(i).padStart(2,'0')}`;
    const dir = `${project}/blogs/${slug}`;
    mkdirSync(dir, {recursive:true});
    const cat = i <= 3 ? 'Math' : 'Graphics';
    writeFileSync(`${dir}/index.md`, `---\ntitle: Post ${i}\ndate: 2026-01-${String(10 + i).padStart(2,'0')}\ncategories: ${cat}\n---\n\n# Post ${i}\n\nBody ${i}.\n`);
  }
  for (let i = 1; i <= 3; i++) {
    const dir = `${project}/books/book-${i}`;
    mkdirSync(dir, {recursive:true});
    writeFileSync(`${dir}/index.md`, `---\ntitle: Book ${i}\nchapters: [ch1.md]\n---\n`);
    writeFileSync(`${dir}/ch1.md`, `# Chapter 1\n\nBook ${i}.\n`);
  }

  // 1. Paginated mode (pageSize: 2 -> 3 pages of posts, 2 pages of books)
  writeConfig('github.configure({ pagination: { pageSize: 2 } })');
  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', project]);
  const projBase = 'http://127.0.0.1:18765/' + project.replaceAll('\\','/') + '/dist/';
  await page.emulateMedia({colorScheme:'dark'});
  await page.goto(projBase + 'blog/index.html');

  const pager = page.locator('.tx-gh-paginate-container');
  const prev = page.locator('.tx-gh-page-prev');
  const next = page.locator('.tx-gh-page-next');
  await expect(pager).toBeVisible();
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(2);
  await expect(prev).toBeDisabled();
  await expect(next).toBeEnabled();
  // Primer dark tokens: disabled #656c76, accent #4493f8
  await expect(prev).toHaveCSS('color', 'rgb(101, 108, 118)');
  await expect(next).toHaveCSS('color', 'rgb(68, 147, 248)');

  // Navigate to page 2 -> both buttons enabled, URL updates to ?page=2
  await next.click();
  await expect(page).toHaveURL(/blog\/index\.html\?page=2$/);
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(2);
  await expect(prev).toBeEnabled();
  await expect(next).toBeEnabled();

  // Navigate to page 3 (last page, 1 item) -> Next disabled
  await next.click();
  await expect(page).toHaveURL(/blog\/index\.html\?page=3$/);
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(1);
  await expect(prev).toBeEnabled();
  await expect(next).toBeDisabled();

  // Browser Back returns to page 2
  await page.goBack();
  await expect(page).toHaveURL(/blog\/index\.html\?page=2$/);
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(2);

  // Filtering across all posts resets to page 1 and hides pagination when results fit on one page
  await page.locator('.tx-gh-select-menu[data-gh-filter="category"] > summary').click();
  await page.locator('.tx-gh-select-menu[data-gh-filter="category"] .tx-gh-select-item[data-gh-option="Graphics"]').click();
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(2);
  await expect(pager).toBeHidden();
  await page.locator('.tx-gh-list-clear').click();
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(2);
  await expect(pager).toBeVisible();
  await expect(prev).toBeDisabled();

  // Switching to Source reveals all items and hides GitHub pagination
  await choose(page, 'source');
  await expect(pager).toBeHidden();
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(5);
  await choose(page, 'github');
  await expect(pager).toBeVisible();
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(2);

  // Books list also paginates
  await page.locator('[data-nav=books]').click();
  await expect(page).toHaveURL(projBase + 'books/index.html');
  await expect(pager).toBeVisible();
  await expect(page.locator('.tx-work-item:visible')).toHaveCount(2);
  await next.click();
  await expect(page.locator('.tx-work-item:visible')).toHaveCount(1);
  await expect(next).toBeDisabled();

  // 2. Disabled pagination (`pagination: false`) renders all items with no pager container
  writeConfig('github.configure({ pagination: false })');
  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', project]);
  await page.goto(projBase + 'blog/index.html');
  await expect(page.locator('.tx-gh-paginate-container')).toHaveCount(0);
  await expect(page.locator('.tx-feed-item:visible')).toHaveCount(5);
  await page.goto(projBase + 'books/index.html');
  await expect(page.locator('.tx-gh-paginate-container')).toHaveCount(0);
  await expect(page.locator('.tx-work-item:visible')).toHaveCount(3);
});

test('GitHub Posts and Books display configurable reading time and word count metrics', async ({page}) => {
  mkdirSync('target/m37', {recursive:true});
  const project = mkdtempSync('target/m37/metrics-');
  const writeConfig = (githubExpr) => writeFileSync(
    project+'/texel.config.ts',
    `import github from 'texel/themes/github';\nexport default { site: { title: 'Metrics' }, theme: ${githubExpr} };\n`,
  );
  mkdirSync(`${project}/blogs/alpha`, {recursive:true});
  writeFileSync(`${project}/blogs/alpha/index.md`, '---\ntitle: Alpha Post\ndate: 2026-02-01\ncategories: Math\n---\n\n# Alpha Post\n\nOne two three four five.\n');
  mkdirSync(`${project}/books/algebra`, {recursive:true});
  writeFileSync(`${project}/books/algebra/index.md`, '---\ntitle: Algebra\nchapters: [ch1.md]\n---\n');
  writeFileSync(`${project}/books/algebra/ch1.md`, '# Chapter 1\n\nLinear spaces and matrices.\n');

  // 1. Default: both Posts and Books show reading time and word count
  writeConfig('github');
  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', project]);
  const projBase = 'http://127.0.0.1:18765/' + project.replaceAll('\\','/') + '/dist/';

  await page.goto(projBase + 'blog/index.html');
  await expect(page.locator('.tx-feed-item .tx-gh-row-meta').first()).toContainText('min read');
  await expect(page.locator('.tx-feed-item .tx-gh-row-meta').first()).toContainText('words');
  await page.goto(projBase + 'books/index.html');
  await expect(page.locator('.tx-work-item .tx-gh-row-meta').first()).toContainText('min read');
  await expect(page.locator('.tx-work-item .tx-gh-row-meta').first()).toContainText('words');
  await page.goto(projBase + 'books/algebra/index.html');
  await expect(page.locator('.tx-gh-box-meta')).toContainText('words');
  await expect(page.locator('.tx-gh-box-meta')).toContainText('min read');

  // 2. Toggle off selectively: hide posts metrics, hide books reading time only
  writeConfig('github.configure({ posts: { showReadingTime: false, showWordCount: false }, books: { showReadingTime: false, showWordCount: true } })');
  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', project]);

  await page.goto(projBase + 'blog/index.html');
  await expect(page.locator('.tx-feed-item .tx-gh-row-meta').first()).not.toContainText('min read');
  await expect(page.locator('.tx-feed-item .tx-gh-row-meta').first()).not.toContainText('words');
  await page.goto(projBase + 'blog/alpha/index.html');
  await expect(page.locator('.tx-gh-doc-aside')).not.toContainText('min read');
  await expect(page.locator('.tx-gh-doc-aside')).not.toContainText('words');
  await page.goto(projBase + 'blog/archives/index.html');
  await expect(page.locator('.tx-archive-list').first()).not.toContainText('min read');
  await page.goto(projBase + 'books/index.html');
  await expect(page.locator('.tx-work-item .tx-gh-row-meta').first()).not.toContainText('min read');
  await expect(page.locator('.tx-work-item .tx-gh-row-meta').first()).toContainText('words');
  await page.goto(projBase + 'books/algebra/chapters/ch-ch1.html');
  await expect(page.locator('.tx-gh-box-meta')).not.toContainText('min read');
  await expect(page.locator('.tx-gh-box-meta')).toContainText('words');
});

test('GitHub reader matches Primer .markdown-body typography, nested lists, blocks, code, tables, kbd and alerts', async ({page}) => {
  mkdirSync('target/m37', {recursive:true});
  const project = mkdtempSync('target/m37/gh-reader-');
  writeFileSync(
    project+'/texel.config.ts',
    `import github from 'texel/themes/github';\nexport default { site: { title: 'Reader' }, theme: github.configure({ colorScheme: 'dark' }) };\n`,
  );
  mkdirSync(`${project}/blogs/parity`, {recursive:true});
  writeFileSync(
    `${project}/blogs/parity/index.md`,
    [
      '---',
      'title: Reader Parity',
      'date: 2026-03-01',
      '---',
      '',
      '# Reader Parity',
      '',
      '> [!NOTE]',
      '> Alert note body.',
      '',
      '## Section Heading `fn()`',
      '',
      'Intro with **bold** and `inline`.',
      '',
      '- Level 1 A',
      '  - Level 2 A',
      '    - Level 3 A',
      '  - Level 2 B',
      '- Level 1 B',
      '',
      '1. Ordered 1',
      '   1. Ordered 2',
      '      1. Ordered 3',
      '',
      '- Multi paragraph item',
      '',
      '  Second paragraph in item.',
      '',
      '- [x] Checked task',
      '- [ ] Open task',
      '',
      '> Outer quote',
      '>',
      '>> Nested quote',
      '',
      '```ts',
      'const x = 1;',
      '```',
      '',
      '::: table {#tbl-parity caption="Summary Table"}',
      '| Col A | Col B |',
      '| --- | --- |',
      '| 1 | 2 |',
      ':::',
      '',
      'See @tbl-parity.',
      '',
    ].join('\n'),
  );
  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', project]);
  const projBase = 'http://127.0.0.1:18765/' + project.replaceAll('\\','/') + '/dist/';
  await page.goto(projBase + 'blog/parity/index.html');

  const prose = page.locator('.tx-prose');

  // 1. Nested unordered list markers: disc -> circle -> square, 2em (32px) indent, tight spacing
  const ul1 = prose.locator('> ul').first();
  const ul2 = ul1.locator('> li > ul').first();
  const ul3 = ul2.locator('> li > ul').first();
  await expect(ul1).toHaveCSS('list-style-type', 'disc');
  await expect(ul2).toHaveCSS('list-style-type', 'circle');
  await expect(ul3).toHaveCSS('list-style-type', 'square');
  await expect(ul1).toHaveCSS('padding-left', '32px');
  await expect(ul2).toHaveCSS('padding-left', '32px');
  await expect(ul2).toHaveCSS('margin-top', '0px');
  await expect(ul2).toHaveCSS('margin-bottom', '0px');
  await expect(ul2.locator('> li').first()).toHaveCSS('margin-top', '0px');
  await expect(ul2.locator('> li').first()).toHaveCSS('margin-bottom', '0px');
  await expect(ul2.locator('> li > p').first()).toHaveCSS('margin-top', '0px');
  await expect(ul2.locator('> li > p').first()).toHaveCSS('margin-bottom', '0px');
  await expect(ul2.locator('> li').nth(1)).toHaveCSS('margin-top', '4px');

  // 2. Nested ordered list markers: decimal -> lower-roman -> lower-alpha
  const ol1 = prose.locator('> ol').first();
  const ol2 = ol1.locator('> li > ol').first();
  const ol3 = ol2.locator('> li > ol').first();
  await expect(ol1).toHaveCSS('list-style-type', 'decimal');
  await expect(ol2).toHaveCSS('list-style-type', 'lower-roman');
  await expect(ol3).toHaveCSS('list-style-type', 'lower-alpha');

  // 3. Multi-paragraph list item separates second paragraph by 16px; task list stays compact without bullet
  const multiLi = prose.locator('> ul').nth(1).locator('> li').first();
  await expect(multiLi.locator('> p').nth(0)).toHaveCSS('margin-top', '0px');
  await expect(multiLi.locator('> p').nth(1)).toHaveCSS('margin-top', '16px');
  const taskLi = prose.locator('li.tx-task').first();
  await expect(taskLi).toHaveCSS('list-style-type', 'none');
  await expect(taskLi.locator('> p').first()).toHaveCSS('margin-top', '0px');

  // 4. Nested blockquote keeps Primer styling
  const nestedQuote = prose.locator('blockquote blockquote').first();
  await expect(nestedQuote).toHaveCSS('border-left-width', '4px');
  await expect(nestedQuote).toHaveCSS('padding-left', '16px');

  // 5. Headings, heading code & strong match GitHub (letter-spacing normal, weight 600, inherit code size)
  await expect(prose.locator('h2').first()).toHaveCSS('letter-spacing', 'normal');
  await expect(prose.locator('h2').first()).toHaveCSS('font-weight', '600');
  await expect(prose.locator('h2 code').first()).toHaveCSS('font-size', '24px');
  await expect(prose.locator('strong').first()).toHaveCSS('font-weight', '600');

  // 6. Code block matches GitHub: borderless muted <pre>, hidden language bar, floating Octicon copy icon, 13.6px code
  const pre = prose.locator('pre').first();
  await expect(pre).toHaveCSS('border-top-width', '0px');
  await expect(pre).toHaveCSS('border-radius', '6px');
  await expect(prose.locator('.tx-code-bar .tx-code-language').first()).toBeHidden();
  await expect(prose.locator('.tx-code-copy .tx-code-copy-icon svg').first()).toBeVisible();
  const codeFontSize = await prose.locator('pre > code').first().evaluate(el => parseFloat(getComputedStyle(el).fontSize));
  expect(Math.abs(codeFontSize - 13.6)).toBeLessThan(0.2);

  // 7. Table body font-size matches 16px Primer markdown-body; hover preview card also uses Primer table borders & centered caption
  await expect(prose.locator('table.tx-table').first()).toHaveCSS('font-size', '16px');
  await prose.locator('a.tx-ref').first().hover();
  const hoverCard = page.locator('.tx-hover-card');
  await expect(hoverCard).toBeVisible();
  await expect(hoverCard.locator('table.tx-table td').first()).toHaveCSS('border-left-width', '1px');
  await expect(hoverCard.locator('.tx-table-caption').first()).toHaveCSS('text-align', 'center');

  // 8. GitHub Alert uses emphasis border color (#1f6feb in dark mode) and 16px title
  const noteAlert = prose.locator('.tx-callout-note').first();
  await expect(noteAlert).toHaveCSS('border-left-color', 'rgb(31, 111, 235)');
  await expect(noteAlert.locator('.tx-callout-title')).toHaveCSS('font-size', '16px');

  // 9. Post header omits redundant "← Posts" back button
  await expect(page.locator('.tx-gh-doc-header .tx-gh-doc-actions a', { hasText: 'Posts' })).toHaveCount(0);

  // 10. Posts toolbar uses Primer SelectMenu (<details>) instead of native <select>
  await page.goto(projBase + 'blog/index.html');
  await expect(page.locator('.tx-gh-list-toolbar select')).toHaveCount(0);
  const sortMenu = page.locator('.tx-gh-select-menu[data-gh-sort]');
  await expect(sortMenu).toBeVisible();
  await sortMenu.locator('> summary').click();
  await expect(sortMenu).toHaveAttribute('open', '');
  await expect(sortMenu.locator('.tx-gh-select-title')).toHaveText('Select order');
  await expect(sortMenu.locator('.tx-gh-select-item[data-gh-option="default"]')).toHaveAttribute('aria-checked', 'true');
  await sortMenu.locator('.tx-gh-select-item[data-gh-option="name"]').click();
  await expect(sortMenu).not.toHaveAttribute('open', '');
  await expect(sortMenu.locator('.tx-gh-select-item[data-gh-option="name"]')).toHaveAttribute('aria-checked', 'true');
  await expect(page.locator('.tx-gh-list-status')).toBeHidden();
  await sortMenu.locator('> summary').click();
  await sortMenu.locator('.tx-gh-select-close').click();
  await expect(sortMenu).not.toHaveAttribute('open', '');
});

test('GitHub Book uses full-bleed Files tree with Go to file filter, collapsible parts, and directory table above README', async ({page}) => {
  await page.setViewportSize({width:1920, height:1080});
  await page.emulateMedia({colorScheme:'dark'});
  await page.goto(base+'books/notes/index.html');

  // 1. Full-bleed viewport shell: sidebar docked flush at x=0, no wasted side margins
  const sidebarBox = await page.locator('#tx-book-sidebar').boundingBox();
  const shellBox = await page.locator('.tx-book-shell').boundingBox();
  const mainBox = await page.locator('main.tx-book-main').boundingBox();
  expect(Math.round(sidebarBox.x)).toBe(0);
  expect(Math.round(shellBox.width)).toBe(1920);
  expect(mainBox.width).toBeGreaterThan(1400);

  // 2. GitHub Files header, collapse/expand toggles, Go to file live filter, and collapsible Part tree
  await expect(page.locator('.tx-gh-files-bar')).toBeVisible();
  await expect(page.locator('.tx-gh-files-expand')).toBeHidden();
  await page.locator('.tx-gh-files-toggle').click();
  await expect(page.locator('html')).toHaveAttribute('data-sidebar', 'collapsed');
  await expect(page.locator('.tx-gh-files-expand')).toBeVisible();
  await page.locator('.tx-gh-files-expand').click();
  await expect(page.locator('html')).toHaveAttribute('data-sidebar', 'open');
  await expect(page.locator('.tx-gh-files-expand')).toBeHidden();

  const fileFilter = page.locator('.tx-gh-file-search');
  await expect(fileFilter).toBeVisible();
  const partToggle = page.locator('.tx-sidebar-part .tx-gh-tree-toggle').first();
  const partList = page.locator('.tx-sidebar-part > ul').first();
  await expect(partToggle).toHaveAttribute('aria-expanded', 'true');
  await expect(partList).toBeVisible();
  await partToggle.click();
  await expect(partToggle).toHaveAttribute('aria-expanded', 'false');
  await expect(partList).toBeHidden();
  await partToggle.click();
  await expect(partToggle).toHaveAttribute('aria-expanded', 'true');
  await expect(partList).toBeVisible();

  await fileFilter.fill('导数');
  await expect(page.locator('.tx-sidebar-tree a:visible')).toHaveCount(2);
  await fileFilter.fill('');
  expect(await page.locator('.tx-sidebar-tree a:visible').count()).toBeGreaterThan(3);

  // 3. Directory table renders ABOVE README.md card on Book Home
  const dirBox = page.locator('.tx-gh-dir-box');
  const docBox = page.locator('.tx-gh-doc-box');
  await expect(dirBox).toBeVisible();
  await expect(docBox).toBeVisible();
  const dirRect = await dirBox.boundingBox();
  const docRect = await docBox.boundingBox();
  expect(dirRect.y + dirRect.height).toBeLessThanOrEqual(docRect.y + 1);
  await expect(dirBox.locator('.tx-gh-dir-head')).toContainText('Name');

  // 4. Part page directory table starts with `..` parent link back to Book Home
  await dirBox.locator('.tx-contents a').first().click();
  await expect(page.locator('.tx-gh-dir-box .tx-gh-dir-parent a')).toHaveText('..');
  await page.locator('.tx-gh-dir-box .tx-gh-dir-parent a').click();
  await expect(page).toHaveURL(base+'books/notes/index.html');

  // 4b. Split-pane sidebar fits viewport cleanly, keeps Files/Go-to-file pinned while tree scrolls, and resizes wide (>420px)
  const topbarBox = await page.locator('.tx-topbar').boundingBox();
  const fittedSidebarBox = await page.locator('#tx-book-sidebar').boundingBox();
  expect(Math.abs((topbarBox.height + fittedSidebarBox.height) - 1080)).toBeLessThanOrEqual(4);
  await expect(page.locator('#tx-book-sidebar .tx-sidebar-tree')).toHaveCSS('overscroll-behavior-y', 'contain');
  const resizer = page.locator('#tx-book-sidebar .tx-sidebar-resizer');
  const resizerBox = await resizer.boundingBox();
  await page.mouse.move(resizerBox.x + resizerBox.width / 2, resizerBox.y + 120);
  await page.mouse.down();
  await page.mouse.move(720, resizerBox.y + 120, { steps: 6 });
  await page.mouse.up();
  const resizedBox = await page.locator('#tx-book-sidebar').boundingBox();
  expect(resizedBox.width).toBeGreaterThan(600);
  await page.reload();
  const reloadedBox = await page.locator('#tx-book-sidebar').boundingBox();
  expect(reloadedBox.width).toBeGreaterThan(600);
  await page.locator('#tx-book-sidebar .tx-sidebar-resizer').dblclick();
  await expect.poll(async () => Math.round((await page.locator('#tx-book-sidebar').boundingBox()).width)).toBe(300);

  // 4c. Chapter page preserves Part breadcrumb segment, has collapsible Outline drawer with Filter headings, plus sticky header & Top button
  await page.goto(base+'books/notes/chapters/ch-limits.html');
  const partCrumb = page.locator('.tx-gh-doc-crumb a', { hasText: 'part-analysis' });
  await expect(partCrumb).toBeVisible();
  await expect(partCrumb).toHaveAttribute('href', '../parts/part-analysis.html');
  const outlineToggle = page.locator('.tx-gh-box-head .tx-gh-outline-toggle');
  const outlineAside = page.locator('#tx-book-outline');
  await expect(outlineToggle).toBeVisible();
  await expect(outlineToggle).toHaveAttribute('aria-expanded', 'false');
  await expect(outlineAside).toBeHidden();
  await outlineToggle.click();
  await expect(outlineToggle).toHaveAttribute('aria-expanded', 'true');
  await expect(outlineAside).toBeVisible();
  await expect(outlineAside.locator('.tx-gh-outline-heading')).toHaveText('Outline');
  const outlineSearch = outlineAside.locator('.tx-gh-outline-search');
  await expect(outlineSearch).toBeVisible();
  const totalOutlineItems = await outlineAside.locator('.tx-outline-list > li').count();
  expect(totalOutlineItems).toBeGreaterThan(0);
  const firstHeadingText = (await outlineAside.locator('.tx-outline-list > li a').first().innerText()).trim();
  await outlineSearch.fill('___nonexistent_heading___');
  await expect(outlineAside.locator('.tx-outline-list > li:visible')).toHaveCount(0);
  await expect(outlineAside.locator('.tx-gh-outline-empty')).toBeVisible();
  await outlineSearch.fill(firstHeadingText.slice(0, 4));
  expect(await outlineAside.locator('.tx-outline-list > li:visible').count()).toBeGreaterThanOrEqual(1);
  await outlineSearch.fill('');
  // Scrolling down to the very bottom (footer visible) must NOT push Files header above y=0
  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  await expect(page.locator('.tx-gh-doc-header')).toHaveAttribute('data-stuck', 'true');
  await expect.poll(async () => Math.round((await page.locator('#tx-book-sidebar').boundingBox()).y)).toBeGreaterThanOrEqual(0);
  await expect.poll(async () => Math.round((await page.locator('#tx-book-sidebar .tx-gh-files-bar').boundingBox()).y)).toBeGreaterThanOrEqual(0);
  const backTop = page.locator('.tx-gh-doc-header .tx-gh-back-top');
  await expect(backTop).toBeVisible();
  await backTop.click();
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBeLessThan(10);
  await outlineAside.locator('.tx-gh-outline-close').click();
  await expect(outlineAside).toBeHidden();
  await expect(outlineToggle).toHaveAttribute('aria-expanded', 'false');

  // 4d. Collapsed Part state persists across chapter navigation, while active chapter's Part auto-expands
  const secondPartToggle = page.locator('.tx-sidebar-part .tx-gh-tree-toggle').nth(1);
  await secondPartToggle.click();
  await expect(secondPartToggle).toHaveAttribute('aria-expanded', 'false');
  await page.locator('.tx-sidebar-part').first().locator('ul a').nth(1).click();
  await expect(page.locator('.tx-sidebar-part .tx-gh-tree-toggle').nth(1)).toHaveAttribute('aria-expanded', 'false');
  await expect(page.locator('.tx-sidebar-part .tx-gh-tree-toggle').first()).toHaveAttribute('aria-expanded', 'true');

  // 5. Switching to Source hides GitHub Files chrome and directory table cleanly
  await page.goto(base+'books/notes/index.html');
  await choose(page, 'source');
  await expect(page.locator('.tx-gh-files-bar')).toBeHidden();
  await expect(page.locator('.tx-gh-dir-box')).toBeHidden();
  await expect(page.locator('.tx-prose .tx-contents')).toBeVisible();
});

test('inline math renders in environment titles, chapter/section headings, sidebar, directory table, and TOC', async ({page}) => {
  mkdirSync('target/m37', {recursive:true});
  const project = mkdtempSync('target/m37/math-titles-');
  mkdirSync(`${project}/books/measure`, {recursive:true});
  mkdirSync(`${project}/blogs/sigma`, {recursive:true});
  writeFileSync(
    `${project}/texel.config.ts`,
    `import github from 'texel/themes/github';\nexport default { site: { title: 'Measure Notes', lang: 'zh-CN' }, math: { renderer: 'katex' }, theme: github };\n`,
  );
  writeFileSync(
    `${project}/books/measure/index.md`,
    "---\ntitle: '测度论与 $\\sigma$-代数'\nchapters:\n  - ch1.md\n---\n\n# 测度论与 $\\sigma$-代数\n\n简介。\n",
  );
  writeFileSync(
    `${project}/books/measure/ch1.md`,
    "---\ntitle: '生成的 $\\sigma$-代数'\n---\n\n# 生成的 $\\sigma$-代数\n\n## Borel $\\sigma$-代数\n\n### $\\sigma$-有限测度\n\n::: definition {#def-sigma title=\"生成的 $\\\\sigma$-代数与 Borel $\\\\sigma$-代数\"}\n设 $\\mathcal{C}$ 为子集族。\n:::\n",
  );
  writeFileSync(
    `${project}/blogs/sigma/index.md`,
    "---\ntitle: '关于 $\\sigma$-代数'\ndate: 2026-05-01\n---\n\n# 关于 $\\sigma$-代数\n\n## $\\sigma$-代数简介\n\n正文。\n",
  );

  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', project]);
  const projBase = 'http://127.0.0.1:18765/' + project.replaceAll('\\','/') + '/dist/';

  // Book Home: book h1, sidebar book & chapter links, and directory table all render KaTeX
  await page.goto(projBase + 'books/measure/index.html');
  await page.waitForSelector('body[data-math-ready]');
  await expect(page.locator('.tx-prose > h1 .katex')).toHaveCount(1);
  await expect(page.locator('#tx-book-sidebar .tx-sidebar-title .katex')).toHaveCount(1);
  await expect(page.locator('#tx-book-sidebar .tx-sidebar-tree .katex')).toHaveCount(1);
  await expect(page.locator('.tx-gh-dir-box .tx-gh-dir-col-name .katex')).toHaveCount(1);

  // Chapter page: h1, h2, h3, right-rail TOC, and definition environment title all render KaTeX
  await page.goto(projBase + 'books/measure/chapters/ch-ch1.html');
  await page.waitForSelector('body[data-math-ready]');
  await expect(page.locator('.tx-prose > h1 .katex')).toHaveCount(1);
  await expect(page.locator('.tx-prose section > h2 .katex')).toHaveCount(1);
  await expect(page.locator('.tx-prose section > h3 .katex')).toHaveCount(1);
  await expect(page.locator('.tx-env-definition .tx-env-title .katex')).toHaveCount(2);
  expect(await page.locator('.tx-env-definition .tx-env-title').innerText()).not.toContain('$\\sigma$');
  await expect(page.locator('.tx-book-aside .tx-outline .katex')).toHaveCount(2);

  // Blog post page: h1 and TOC render KaTeX
  await page.goto(projBase + 'blog/sigma/index.html');
  await page.waitForSelector('body[data-math-ready]');
  await expect(page.locator('.tx-post-header > h1 .katex')).toHaveCount(1);
  await expect(page.locator('.tx-article-toc .katex')).toHaveCount(1);
});





