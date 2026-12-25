import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { readFileSync, existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import * as texel from '../../packages/texel/dist/index.js';

const base = 'http://127.0.0.1:18765/examples/';
const build = name => execFileSync(process.execPath,['packages/texel/dist/cli.js','build','--project','examples/'+name]);
test('official packages own their CSS and export v2 definitions', async () => {
  expect(existsSync('packages/theme-github/theme.css')).toBe(true);
  expect(Object.keys(texel.themePresets)).toHaveLength(18);
  for (const id of Object.keys(texel.themePresets)) {
    const {default: spec} = await import('../../packages/theme-'+id+'/index.js');
    expect(spec).toMatchObject({id});
    expect(spec.stylesheet).toBeInstanceOf(URL);
    expect(spec.css).toBe(readFileSync('packages/theme-'+id+'/theme.css','utf8'));
    expect(spec.css).toContain('--tx-motion-duration');
    expect(texel.validateAndNormalizeConfig({theme:spec}).theme.preset).toBe(id);
  }
});

test('documentation site ships GitHub only and keeps chapter navigation on mobile', async ({page})=>{
  test.setTimeout(90000);
  const output = 'target/m37/docs-'+process.pid;
  execFileSync(process.execPath,['packages/texel/dist/cli.js','build','--project','site','--output',resolve(output)]);
  const css = readFileSync(output+'/assets/presets.css','utf8');
  expect(css).toContain('[data-preset=github]');
  expect(css).not.toContain('[data-preset=folio]');
  await page.setViewportSize({width:360,height:740});
  await page.goto('http://127.0.0.1:18765/'+output+'/index.html');
  await expect(page).toHaveTitle('Texel');
  await expect(page.locator('html')).toHaveAttribute('data-preset','github');
  await expect(page.locator('.tx-home-cards,.tx-preset-trigger,.tx-font-toggle')).toHaveCount(0);
  await expect(page.locator('.tx-shelf')).toHaveCount(0);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
  await page.locator('[data-nav=books]').click();
  await expect(page).toHaveTitle('Your Books');
  await page.locator('.tx-work-item a[href="guide/index.html"]').click();
  const chapter = page.locator('.tx-contents a').first();
  await expect(chapter).toBeVisible();
  await chapter.click();
  await expect(page.locator('html')).toHaveAttribute('data-preset','github');
  await expect(page.locator('main .tx-prose h1')).toBeVisible();
});

test('fixed theme sites use a single package and support book-only layouts',async ({page})=>{
  test.setTimeout(90000);
  build('custom-theme');
  const project = resolve('examples/custom-theme');
  const output = resolve('target/m37/themes-'+process.pid);
  const address = 'http://127.0.0.1:18765/target/m37/themes-'+process.pid+'/';
  await page.setViewportSize({width:360,height:740});
  await page.emulateMedia({colorScheme:'dark',reducedMotion:'reduce'});
  for (const id of Object.keys(texel.themePresets)) {
    const {default: theme} = await import('../../packages/theme-'+id+'/index.js');
    const config = texel.validateAndNormalizeConfig({theme,math:{renderer:'katex'}});
    await texel.renderSiteFromIr(project,config,resolve(project,'.texel/ir'),{outDir:output});
    const css = readFileSync(resolve(output,'assets/presets.css'),'utf8');
    const ids = [...css.matchAll(/\[data-preset="?([\w-]+)"?\]/g)].map(m=>m[1]);
    expect([...new Set(ids)]).toEqual([id]);
    await page.goto(address+'index.html?theme='+id);
    await expect(page.locator('.tx-preset-trigger')).toHaveCount(0);
    if (id === 'github') {
      await expect(page.locator('.tx-shelf')).toHaveCount(0);
      await expect(page.locator('.tx-lead a[href^="books/"]')).toBeVisible();
    } else await expect(page.locator('.tx-shelf h3')).toBeVisible();
    await expect(page.locator('html')).toHaveAttribute('data-theme','dark');
    expect(await page.evaluate(()=>document.documentElement.scrollWidth),id).toBeLessThanOrEqual(360);
  }
});

test('keyboard selection triggers the destination animation and Escape restores focus',async ({page})=>{
  build('playground');
  await page.goto(base+'playground/dist/index.html');
  const trigger = page.locator('.tx-preset-trigger');
  await trigger.press('Enter');
  await expect(page.locator('[data-choice=github]')).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(trigger).toBeFocused();
  await page.evaluate(()=>{
    document.addEventListener('animationstart',event=>{
      if (event.pseudoElement==='::view-transition-new(root)') document.body.dataset.arrival=event.animationName;
    });
  });
  await trigger.press('Enter');
  await page.locator('[data-choice=gazette]').press('Enter');
  await expect(page.locator('html')).toHaveAttribute('data-preset','gazette');
  if (await page.evaluate(()=>Boolean(document.startViewTransition) && !matchMedia('(prefers-reduced-motion: reduce)').matches)) {
    await expect(page.locator('body')).toHaveAttribute('data-arrival','tx-print');
  }
});

test('custom theme renders its own page slots and typed blocks offline',async ({page})=>{
  const {defineTheme} = await import('../../packages/texel/dist/theme-api.js');
  expect(typeof defineTheme).toBe('function');
  build('custom-theme');
  const fixed = readFileSync('examples/custom-theme/dist/assets/presets.css','utf8');
  expect(fixed).toContain('.tide-cover');
  expect(fixed).not.toContain('[data-preset=github]');
  await page.goto(base+'custom-theme/dist/index.html');
  await expect(page.locator('[data-edition]')).toBeVisible();
  await page.locator('[data-first-chapter]').click();
  await expect(page.locator('html')).toHaveAttribute('data-preset','soundings');
  await expect(page.locator('[data-observation] .tx-callout')).toBeVisible();
  await expect(page.locator('[data-log-table] table')).toBeVisible();
  await expect(page.locator('.katex').first()).toBeVisible();
  await expect(page.locator('html')).toHaveCSS('--tx-accent','#00695c');
  await page.locator('.tx-theme-toggle').click();
  await expect(page.locator('html')).toHaveCSS('--tx-accent','#76e3c1');
  await page.setViewportSize({width:360,height:760});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
});

test('motion follows the selected theme and reduced motion retains navigation',async ({page})=>{
  build('playground');
  await page.goto(base+'playground/dist/books/syntax/chapters/ch-callouts.html#fold-open');
  const current = () => page.evaluate(()=>getComputedStyle(document.documentElement).getPropertyValue('--tx-motion-duration'));
  expect(await current()).toMatch(/ms/);
  const first = await current();
  const position = () => page.locator('#fold-open').evaluate(el => el.getBoundingClientRect().top);
  const top = await position();
  await page.locator('.tx-preset-trigger').click();
  await expect(page.locator('html')).toHaveAttribute('data-preset','github');
  await page.locator('[data-choice=folio]').click();
  await expect(page.locator('html')).toHaveAttribute('data-preset','folio');
  expect(await current()).not.toBe(first);
  await expect(page.locator('#fold-open')).toBeInViewport();
  expect(Math.abs(await position() - top)).toBeLessThan(2);
  await page.emulateMedia({reducedMotion:'reduce'});
  await page.locator('.tx-preset-trigger').click();
  await page.locator('[data-choice=frost]').click();
  await expect(page.locator('html')).toHaveAttribute('data-preset','frost');
  await expect(page.locator('#fold-open details')).toHaveAttribute('open','');
  expect(await page.evaluate(()=>document.getAnimations().filter(a=>a.effect?.getTiming().duration>10).length)).toBe(0);
});

test('v2 GitHub display options stay local when switching layouts',async ({page})=>{
  await page.clock.setFixedTime(new Date('2026-12-21T12:00:00Z'));
  build('playground');
  const {default:github} = await import('../../packages/texel/dist/themes/github.js');
  const {defineThemeSet} = await import('../../packages/texel/dist/theme-api.js');
  const project = resolve('examples/playground');
  const {config} = await texel.loadConfig(project);
  const ir = JSON.parse(readFileSync(resolve(project,'.texel/ir/site-ir.json'),'utf8'));
  const available = ir.works.filter(w=>w.kind==='blog' && !w.meta.draft).length;
  expect(available).toBeGreaterThan(6);
  for (const count of [2,12]) {
    const initial = github.configure({
      cards:{count,showReadingTime:false,showCategory:false},
      profile:{showStatus:false,showStats:false,pronouns:'they/them',company:'Example Studio',
        timeZone:'Asia/Shanghai',socialAccounts:['https://example.org/user']}, activity:{showCalendar:false},
    });
    const theme = defineThemeSet({initial,alternatives:['folio']});
    const dir = 'target/m37/v2-'+process.pid+'-'+count;
    await texel.renderSiteFromIr(project,texel.validateAndNormalizeConfig({theme,site:config.site,exampleBook:config.exampleBook,previewSource:config.previewSource,previewIds:config.previewIds,showRelations:config.showRelations}),
      resolve(project,'.texel/ir'),{outDir:resolve(dir)});
    await page.goto('http://127.0.0.1:18765/'+dir+'/index.html');
    const choose = async id=>{
      await page.locator('.tx-preset-trigger').click();
      await page.locator('[data-choice='+id+']').click();
    };
    await expect(page.locator('[data-tx-part=card]:visible')).toHaveCount(Math.min(available,count));
    await expect(page.locator('.tx-gh-status,.tx-gh-category,.tx-gh-chart,.tx-gh-path')).toHaveCount(0);
    await expect(page.locator('.tx-gh-event').first()).toBeVisible();
    await expect(page.locator('.tx-stats:visible,.tx-stories em:visible')).toHaveCount(0);
    await expect(page.locator('.tx-gh-account')).toHaveText('Texel · they/them');
    await expect(page.locator('.tx-gh-facts li').first()).toHaveText('Example Studio');
    await expect(page.locator('.tx-gh-facts time')).toHaveText('20:00 (UTC +08:00)');
    await expect(page.locator('.tx-gh-facts a')).toHaveText('https://example.org/user');
    await choose('folio');
    await expect(page.locator('[data-tx-part=card]:visible')).toHaveCount(6);
    await choose('github');
    await expect(page.locator('[data-tx-part=card]:visible')).toHaveCount(Math.min(available,count));
    await expect(page.locator('[data-choice]')).toHaveCount(2);
  }
});

test('GitHub status handles text, emoji, empty, restricted and expired profiles',async ({page})=>{
  test.setTimeout(90000);
  await page.setViewportSize({width:1440,height:900});
  await page.emulateMedia({colorScheme:'dark'});
  await page.clock.install({time:new Date('2026-12-21T12:00:00Z')});
  build('playground');
  const {default:github} = await import('../../packages/texel/dist/themes/github.js');
  const project = resolve('examples/playground');
  const {config} = await texel.loadConfig(project);
  const badge = page.locator('.tx-gh-status');
  const dir = 'target/m37/status-'+process.pid;
  const show = async status=>{
    const theme = github.configure({profile:{status}});
    await texel.renderSiteFromIr(project,texel.validateAndNormalizeConfig({theme,site:config.site,exampleBook:config.exampleBook,previewSource:config.previewSource,previewIds:config.previewIds,showRelations:config.showRelations}),
      resolve(project,'.texel/ir'),{outDir:resolve(dir)});
    await page.goto('http://127.0.0.1:18765/'+dir+'/index.html');
    await badge.hover();
  };
  await show({message:'Working from home'});
  await expect(badge.locator('.tx-gh-status-icon')).toHaveText('💭');
  await expect(badge.locator('.tx-gh-status-text')).toBeVisible();
  await expect(badge).toHaveCSS('border-color','rgb(61, 68, 77)');
  const darkShadow = await badge.evaluate(el=>getComputedStyle(el).boxShadow);
  expect(darkShadow).toMatch(/rgba\(1, 4, 9, .*0px 1px 1px 0px, rgba\(1, 4, 9, .*0px 3px 6px 0px/);
  await show({emoji:':woman_technologist:'});
  await expect(badge).toHaveText('👩‍💻');
  await show({});
  await expect(badge.locator('svg')).toBeVisible();
  await expect(badge).toHaveText('');
  await show({message:'nonpublic marker',visibleTo:{organization:'example'}});
  expect(readFileSync(resolve(dir,'index.html'),'utf8')).not.toContain('nonpublic marker');
  await expect(badge.locator('svg')).toBeVisible();
  await page.emulateMedia({colorScheme:'light'});
  await show({message:'Available later',busy:true,expiresAt:'2026-12-21T12:01:00Z'});
  await expect(badge.locator('.tx-gh-status-text')).toBeVisible();
  await expect(badge).toHaveCSS('border-color','rgb(154, 103, 0)');
  await expect(badge).toHaveCSS('box-shadow',/rgba\(31, 35, 40, .*0px 1px 1px 0px, rgba\(31, 35, 40, .*0px 3px 6px 0px/);
  expect(await badge.evaluate(el=>getComputedStyle(el).boxShadow)).not.toBe(darkShadow);
  await page.clock.fastForward(61000);
  await expect(badge.locator('svg')).toBeVisible();
  await expect(badge.locator('.tx-gh-status-text')).toBeHidden();
  await expect(badge).not.toHaveCSS('border-color','rgb(154, 103, 0)');
});

test('independent v2 skins scope styles, preserve choice and reject layout overrides',async ({page})=>{
  const {defineTheme,defineThemeSet} = await import('../../packages/texel/dist/theme-api.js');
  const {pathToFileURL} = await import('node:url');
  const dir = 'target/m37/skins-'+process.pid;
  mkdirSync(dir,{recursive:true});
  build('custom-theme');
  const skin = (id,color,plan={})=>{
    const file = resolve(dir,id+'.css');
    writeFileSync(file,':root[data-preset="'+id+'"] [data-tx-part="header"] {border-top:4px solid '+color+'}');
    return defineTheme({id,displayName:id,apiVersion:2,kind:'skin',stylesheet:pathToFileURL(file),
      schema:{'~standard':{version:1,vendor:'test',validate:value=>({value})}},
      render:()=>({tokens:{accent:color},...plan})});
  };
  const render = theme=>texel.renderSiteFromIr(resolve(dir),texel.validateAndNormalizeConfig({theme}),
    resolve('examples/custom-theme/.texel/ir'));
  await render(defineThemeSet({initial:skin('studio-a','red'),alternatives:[skin('studio-b','blue')]}));
  await page.goto('http://127.0.0.1:18765/'+dir+'/dist/index.html');
  await expect(page.locator('[data-tx-part=header]')).toHaveCSS('border-top-color','rgb(255, 0, 0)');
  await page.locator('.tx-preset-trigger').click();
  await page.locator('[data-choice=studio-b]').click();
  await page.reload();
  await expect(page.locator('[data-tx-part=header]')).toHaveCSS('border-top-color','rgb(0, 0, 255)');
  expect(await page.locator('html').evaluate(e=>getComputedStyle(e).getPropertyValue('--tx-accent').trim())).toBe('blue');
  await expect(render(skin('bad','red',{slots:{home:()=>null}}))).rejects.toThrow(/bad.render/);
});

test('Folio Swiss Editorial theme renders dedicated home, filterable lists, 2-col post outline, chapter masthead, booktabs and zero overflow', async ({page}) => {
  test.setTimeout(90000);
  build('playground');
  const {default: folio} = await import('../../packages/texel/dist/themes/folio.js');
  const project = resolve('examples/playground');
  const {config} = await texel.loadConfig(project);
  const dir = 'target/m37/folio-' + process.pid;
  const theme = folio.configure({
    colorScheme: 'light',
    fontFamily: 'sans',
    accent: 'vermilion',
    measure: 'wide',
    lineNumbers: true,
    home: { postCount: 4 },
  });
  await texel.renderSiteFromIr(
    project,
    texel.validateAndNormalizeConfig({
      theme,
      site: config.site,
      exampleBook: config.exampleBook,
      previewSource: config.previewSource,
      previewIds: config.previewIds,
      showRelations: config.showRelations,
      graph: { enabled: true },
    }),
    resolve(project, '.texel/ir'),
    { outDir: resolve(dir) },
  );
  const rootUrl = 'http://127.0.0.1:18765/' + dir + '/';
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.goto(rootUrl + 'index.html');
  await expect(page.locator('html')).toHaveAttribute('data-preset', 'folio');
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await expect(page.locator('html')).toHaveAttribute('data-font', 'sans');
  await expect(page.locator('body')).toHaveAttribute('data-line-numbers', 'true');
  // Pure gallery white (#ffffff) and Swiss Vermilion (#d93829)
  await expect(page.locator('html')).toHaveCSS('--tx-accent', '#d93829');
  await expect(page.locator('body')).toHaveCSS('background-color', 'rgb(255, 255, 255)');
  expect(await page.locator('html').evaluate(el => getComputedStyle(el).getPropertyValue('--tx-measure').trim())).toBe('52rem');

  // Dedicated FolioHome structure: Masthead, Books showcase, 4 essay cards + category chips
  await expect(page.locator('.tx-fl-home')).toBeVisible();
  await expect(page.locator('.tx-fl-masthead')).toBeVisible();
  await expect(page.locator('.tx-fl-book-grid .tx-fl-book-cell').first()).toBeVisible();
  await expect(page.locator('[data-tx-part="card"]:visible')).toHaveCount(4);
  const catBtn = page.locator('[data-fl-cat]').nth(1);
  if (await catBtn.count()) {
    await catBtn.click();
    await expect(catBtn).toHaveAttribute('aria-pressed', 'true');
    expect(await page.locator('[data-tx-part="card"]:visible').count()).toBeGreaterThan(0);
    await page.locator('[data-fl-cat=""]').click();
    await expect(page.locator('[data-tx-part="card"]:visible')).toHaveCount(4);
  }

  // Posts list offline toolbar search/filter
  await page.goto(rootUrl + 'blog/index.html');
  await expect(page.locator('[data-fl-toolbar]')).toBeVisible();
  const totalPosts = await page.locator('[data-fl-list] > *:not([hidden])').count();
  expect(totalPosts).toBeGreaterThan(1);
  await page.locator('[data-fl-search-input]').fill('__no_match_xyz__');
  await expect(page.locator('[data-fl-list] > *:not([hidden])')).toHaveCount(0);
  await page.locator('[data-fl-clear]').click();
  await expect(page.locator('[data-fl-list] > *:not([hidden])')).toHaveCount(totalPosts);

  // Book chapter: Swiss masthead, clean theorem plate (top hairline, no left stripe), booktabs three-line table, dotless code bar
  await page.goto(rootUrl + 'books/notes/chapters/ch-limits.html');
  await expect(page.locator('.tx-fl-reading-head')).toBeVisible();
  const thm = page.locator('.tx-env[data-env="theorem"]').first();
  await expect(thm).toBeVisible();
  expect(await thm.evaluate(el => getComputedStyle(el).borderLeftWidth)).toBe('0px');
  expect(await thm.evaluate(el => parseFloat(getComputedStyle(el).borderTopWidth))).toBeGreaterThanOrEqual(1);

  await page.goto(rootUrl + 'books/notes/chapters/ch-markdown.html');
  const tableTd = page.locator('table.tx-table td').first();
  await expect(tableTd).toBeVisible();
  expect(await tableTd.evaluate(el => getComputedStyle(el).borderLeftStyle)).toBe('none');
  const codeDot = await page.locator('.tx-code-bar').first().evaluate(el => getComputedStyle(el, '::before').display);
  expect(codeDot).toBe('none');

  // Blog post: 2-column reading layout with sticky right outline & hidden inline TOC on desktop
  await page.goto(rootUrl + 'blog/knots/index.html');
  await expect(page.locator('.tx-fl-post-layout')).toBeVisible();
  await expect(page.locator('.tx-fl-post-aside')).toBeVisible();
  await expect(page.locator('.tx-fl-outline a').first()).toBeVisible();
  await expect(page.locator('.tx-article-toc')).toBeHidden();

  // Switch to dark mode -> Obsidian Ink (#0b0c0f) and dark vermilion (#f87171)
  await page.locator('.tx-theme-toggle').click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.locator('body')).toHaveCSS('background-color', 'rgb(11, 12, 15)');
  await expect(page.locator('html')).toHaveCSS('--tx-accent', '#f87171');

  // Mobile 375px zero horizontal overflow across all major Folio routes
  await page.setViewportSize({ width: 375, height: 812 });
  for (const route of [
    'index.html',
    'books/index.html',
    'blog/index.html',
    'blog/archives/index.html',
    'books/notes/chapters/ch-markdown.html',
    'blog/knots/index.html',
  ]) {
    await page.goto(rootUrl + route);
    expect(await page.evaluate(() => document.documentElement.scrollWidth), route).toBeLessThanOrEqual(375);
  }
});
