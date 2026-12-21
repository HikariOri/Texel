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
  const header = await page.locator('.tx-topbar').elementHandle();
  const tab = id => page.locator('[data-nav=' + id + ']');
  await tab('books').click();
  await expect(page).toHaveURL(base + 'books/index.html');
  await expect(tab('books')).toHaveAttribute('aria-current','page');
  expect(await header.evaluate(el => el.isConnected)).toBe(true);
  await tab('archives').click();
  await expect(page).toHaveURL(base + 'blog/archives/index.html');
  await expect(page).toHaveTitle(/Archives/);
  expect(await page.locator('.tx-graph-link').evaluate(el=>el.href)).toBe(base+'graph.html');
  expect(await page.locator('.tx-brand').evaluate(el=>el.href)).toBe(base+'index.html');
  await expect(page.locator('link[rel=canonical]')).toHaveAttribute('href',/blog\/archives\//);
  await page.goBack();
  await expect(tab('books')).toHaveAttribute('aria-current','page');
  await page.goForward();
  await expect(tab('archives')).toHaveAttribute('aria-current','page');
  await tab('syntax').click();
  const input = page.locator('.tx-catalog input');
  await input.fill('no-such-example-123');
  await expect(page.locator('.tx-catalog [role=status]')).toBeVisible();
  await page.setViewportSize({width:375,height:810});
  for (const id of ['categories','series','tags','about']) {
    await tab(id).click();
    await expect(tab(id)).toHaveAttribute('aria-current','page');
    await expect(tab(id)).toBeInViewport({ratio:.99});
  }
  await tab('home').click();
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
  await expect(tab('blog')).not.toContainText('Posts');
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
    await plain.locator('[data-nav=books]').click();
    await expect(plain).toHaveURL(base+'books/index.html');
    await expect(plain.locator('main h1').first()).toBeVisible();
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
  await choose(page,'folio');
  await expect(categories.first()).toBeHidden();
  await expect(cards.first().locator('small > span').first()).toBeVisible();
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
  await expect(page.locator('.tx-gh-days > *').first()).toHaveAttribute('title','2025-12-19');
  await expect(page.locator('.tx-gh-days > *').last()).toHaveAttribute('title',/^2026-12-18/);
  await expect(page.locator('.tx-gh-months span')).toHaveText('Dec Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(' '));
  await expect(page.locator('.tx-gh-days a')).toHaveCount(8);
  await expect(page.locator('.tx-gh-activity input[type=radio]')).toHaveCount(1);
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
  await expect(page.locator('.tx-gh-year h2').first()).toHaveText('8 posts in the last year');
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

test('GitHub calendar leads directly to publishing activity on desktop and mobile', async ({page}) => {
  await page.goto(base+'index.html');
  await expect(page.locator('.tx-gh-summary, .tx-gh-quarters, [id^=activity-settings-]')).toHaveCount(0);
  await expect(page.getByRole('button',{name:'Activity settings'})).toHaveCount(0);
  const timeline = page.locator('.tx-gh-chart + h2');
  await expect(timeline).toHaveText('Publishing activity');
  for (const width of [1440, 375, 320]) {
    await page.setViewportSize({width,height:900});
    await page.getByRole('button',{name:'Learn how we count posts'}).click();
    await expect(page.getByText(/Only public posts/)).toBeInViewport({ratio:1});
    await page.keyboard.press('Escape');
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    const chart = await page.locator('.tx-gh-chart').boundingBox();
    expect(Math.round(chart.height)).toBe(width===320 ? 179 : 161);
    const rows = await page.locator('.tx-gh-weekdays span').evaluateAll(labels => {
      const top = document.querySelector('.tx-gh-days').getBoundingClientRect().top;
      return labels.map(label=>label.getBoundingClientRect().top-top);
    });
    expect(rows).toEqual([8,34,60]);
    expect(Math.round((await timeline.boundingBox()).y-chart.y-chart.height)).toBe(32);
  }
});

test('GitHub activity keeps overlapping dates distinct and includes leap day', async ({page}) => {
  mkdirSync('target/m37',{recursive:true});
  const project = mkdtempSync('target/m37/activity-');
  writeFileSync(project+'/texel.config.ts', "export default {site:{title:'Archive'},theme:{preset:'github'}};");
  for (const [i,date] of ['2025-01-01','2024-02-29','2024-02-29','2024-02-29','2024-02-29','2024-01-01'].entries()) {
    const dir = project+'/blogs/post-'+i;
    mkdirSync(dir,{recursive:true});
    writeFileSync(dir+'/index.md',`---\ntitle: Post ${i}\ndate: ${date}\n---\n\n# Post ${i}\n`);
  }
  execFileSync(process.execPath,['packages/texel/dist/cli.js','build','--project',project]);
  await page.goto('http://127.0.0.1:18765/'+project.replaceAll('\\','/')+'/dist/index.html');
  const selected = page.locator('.tx-gh-year:visible');
  await expect(selected.locator('h2').first()).toHaveText('5 posts in the last year');
  await expect(selected.locator('.tx-gh-days [data-level="4"]')).toHaveAttribute('href','#recent-posts-2024-02-29');
  await expect(page.locator('#recent-posts-2024-02-29 a')).toHaveCount(4);
  await page.getByRole('radio',{name:'2024'}).check();
  await expect(selected.locator('h2').first()).toHaveText('5 posts in 2024');
  await expect(selected.locator('.tx-gh-days > *')).toHaveCount(366);
  await selected.locator('.tx-gh-days [data-level="4"]').click();
  await expect(page).toHaveURL(/#posts-2024-02-29$/);
  await expect(page.locator('#posts-2024-02-29')).toBeInViewport();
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
    await expect(page.locator('.tx-gh-days i').first()).toHaveCSS('width','10px');
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
  await expect(page.locator('.tx-author h2')).toHaveCSS('letter-spacing','normal');
  await expect(page.locator('.tx-author > a:not(.tx-gh-status)').first()).toHaveCSS('font-weight','500');
  await expect(page.locator('.tx-gh-badge').first()).toHaveCSS('font-weight','500');
  await expect(page.locator('[data-nav=home]')).toHaveCSS('border-radius','6px');
  await page.locator('.tx-nav-menu-toggle').click();
  await expect(page.locator('[data-nav=about]')).toBeInViewport();
  await page.keyboard.press('Escape');
  await expect(page.locator('[data-nav=home]')).toBeVisible();
  await choose(page,'source');
  await expect(page.locator('[data-nav=home]')).toBeHidden();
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
  await card.locator('time').hover();
  expect(await hint()).toBe('none');
  await title.hover();
  expect(await hint()).toContain(await title.innerText());
  expect(await title.evaluate(el=>getComputedStyle(el,'::before').backgroundColor)).toBe('rgb(61, 68, 77)');
  await card.locator('time').hover();
  expect(await hint()).toBe('none');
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
