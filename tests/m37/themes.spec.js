import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { readFileSync, existsSync } from 'node:fs';
import { resolve } from 'node:path';
import * as texel from '../../packages/texel/dist/index.js';

const base = 'http://127.0.0.1:18765/examples/';
const build = name => execFileSync(process.execPath,['packages/texel/dist/cli.js','build','--project','examples/'+name]);
test('official packages own their CSS and export v1 definitions', async () => {
  expect(existsSync('packages/theme-github/theme.css')).toBe(true);
  expect(Object.keys(texel.themePresets)).toHaveLength(18);
  for (const id of Object.keys(texel.themePresets)) {
    const {default: spec} = await import('../../packages/theme-'+id+'/index.js');
    expect(spec).toMatchObject({apiVersion:1,id,preset:id});
    expect(spec.presetCss).toBe(readFileSync('packages/theme-'+id+'/theme.css','utf8'));
    expect(spec.presetCss).toContain('--tx-motion-duration');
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
  await expect(page.locator('html')).toHaveAttribute('data-preset','github');
  await expect(page.locator('.tx-home-cards,.tx-preset-trigger,.tx-font-toggle')).toHaveCount(0);
  await expect(page.locator('.tx-shelf .tx-volume').first()).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
  const chapter = page.locator('.tx-chapter-link[data-kind=markdown]').first();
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
    await expect(page.locator('.tx-shelf h3')).toBeVisible();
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
  expect(typeof texel.defineTheme).toBe('function');
  build('custom-theme');
  const fixed = readFileSync('examples/custom-theme/dist/assets/presets.css','utf8');
  expect(fixed).toContain('[data-preset=folio]');
  expect(fixed).not.toContain('[data-preset=github]');
  await page.goto(base+'custom-theme/dist/index.html');
  await expect(page.locator('[data-edition]')).toBeVisible();
  await page.locator('[data-first-chapter]').click();
  await expect(page.locator('html')).toHaveAttribute('data-texel-theme','soundings');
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
