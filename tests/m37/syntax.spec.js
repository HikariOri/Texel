import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const project = 'examples/playground';
const base = 'http://127.0.0.1:18765/' + project + '/dist/';
test.beforeAll(() => {
  execFileSync(process.execPath, ['packages/texel/dist/cli.js','build','--project',project]);
});

test('GFM task markers reach the IR and stay read-only in the browser', async ({page}) => {
  await page.goto(base+'books/notes/chapters/ch-derivative.html');
  const tasks = page.locator('li input[type=checkbox]');
  await expect(tasks).toHaveCount(3,{timeout:1500});
  await expect(tasks.first()).toBeDisabled();
  await expect(tasks.first()).toBeChecked();
  await expect(tasks.last()).not.toBeChecked();
});

test('named figure areas form a grid', async ({page}) => {
  await page.goto(base+'books/notes/chapters/ch-matrices.html');
  await expect(page.locator('#fig-transforms > div')).toHaveCSS('display','grid',{timeout:1500});
});

test('playground links to the classified syntax examples', async ({page}) => {
  await page.goto(base+'index.html');
  const entry = page.locator('[data-nav=syntax]');
  await expect(entry).toBeVisible({timeout:1500});
  await entry.click();
  await expect(page.locator('.tx-catalog')).toBeVisible();
  await expect(page.locator('.tx-catalog header p a')).toContainText('Notebook');
});

test('email autolinks have an email destination', async ({page}) => {
  await page.goto(base+'books/syntax/chapters/ch-links.html');
  await expect(page.locator('#autolink .tx-result a').last()).toHaveAttribute('href','mailto:notes@example.org',{timeout:800});
});

function exampleChapters() {
  const {works} = JSON.parse(readFileSync(project+'/.texel/ir/site-ir.json','utf8'));
  const book = works.find(w => w.slug === 'syntax');
  return book.parts.flatMap(p => p.chapters);
}

test('all published samples match the actual Markdown and produce typed blocks', () => {
  const chapters = exampleChapters();
  const sections = chapters.flatMap(c => c.sections);
  expect(chapters).toHaveLength(13);
  expect(sections).toHaveLength(109);
  for (const chapter of chapters) {
    const path = chapter.sections[0].blocks[0].meta.span.source;
    const file = readFileSync(project+'/'+path,'utf8').replaceAll('\r\n','\n');
    const pairs = file.split('\n\n````markdown\n').slice(1);
    expect(pairs,path).toHaveLength(chapter.sections.length);
    chapter.sections.forEach(({id,blocks},i) => {
      const [code,body] = pairs[i].split('\n````\n\n');
      expect(blocks[0],id).toMatchObject({kind:'code',language:'markdown'});
      expect(blocks[0].code.replaceAll('\r\n','\n').trimEnd(),id).toBe(code);
      // Structural headings are rendered by the chapter and section templates.
      const parts = code.split('\n\n');
      const prefix = id === 'heading-levels' ? 3 : id === 'setext' ? 1 : 0;
      for (const heading of parts.slice(0,prefix)) expect(file.split('````markdown')[i],id).toContain(heading);
      expect(body.startsWith(parts.slice(prefix).join('\n\n')+'\n'),id).toBe(true);
      expect(blocks.length,id).toBeGreaterThan(1);
    });
  }
  const samples = Object.fromEntries(sections.map(sec=>[sec.id,sec.blocks.slice(1)]));
  const kinds = new Set();
  function collectKinds(value) {
    if (value && typeof value === 'object') {
      if (value.kind) kinds.add(value.kind);
      Object.values(value).forEach(collectKinds);
    }
  }
  collectKinds(samples);
  const required = [
    'paragraph heading thematic_break list quote footnote code table environment equation callout tabs figure figure_group bibliography_slot',
    'text soft_break hard_break strikethrough emphasis strong math link inline_image footnote_ref ref citation',
    'of depends_on related_to derives_from generalizes specializes illustrates contradicts',
    'remote video',
  ].join(' ').split(' ');
  expect(required.filter(kind => !kinds.has(kind))).toEqual([]);
  for (const name of 'definition axiom assumption notation lemma theorem proof corollary proposition property identity conjecture counterexample example algorithm exercise solution remark technique'.split(' ')) {
    expect(samples['env-'+name][0]).toMatchObject({kind:'environment',env:name});
  }
  for (const name of 'note tip info important warning danger question abstract success example quote'.split(' ')) {
    expect(samples['callout-'+name][0]).toMatchObject({kind:'callout',callout_kind:name});
  }
  expect(samples.aliases.map(b=>b.callout_kind)).toEqual(['tip','warning','danger','question','abstract','success']);
  expect(samples['image-center'][0]).toMatchObject({kind:'figure',meta:{id:'fig-unit'}});
  expect(samples['image-ref'][0].kind).toBe('figure');
  expect(samples['group-areas'][0].kind).toBe('figure_group');
  expect(samples['math-id'][0].kind).toBe('equation');
  expect(samples['gfm-table'][0].alignments).toEqual(['left','center','right']);
  expect(samples['cite-bibliography'][0].kind).toBe('bibliography_slot');
});

test('filter by syntax, jump, fold, and switch themes without losing the example', async ({page}) => {
  await page.goto(base+'books/syntax/index.html');
  const search = page.locator('.tx-catalog input');
  await expect(page.locator('[data-example]')).toHaveCount(109);
  await search.fill('nothing-like-this');
  await expect(page.locator('.tx-catalog [role=status]')).toBeVisible();
  await search.fill('[!question]-');
  await page.locator('[data-example]:visible').click();
  await expect(page).toHaveURL(/ch-callouts.html#fold-closed$/);
  await page.locator('#fold-closed summary').click();
  await page.locator('.tx-preset-trigger').click();
  await page.locator('[data-choice=github]').click();
  await expect(page.locator('#fold-closed details')).toHaveAttribute('open','');
  await expect(page.locator('#fold-closed .tx-source')).toBeInViewport();
  await page.locator('.tx-example-controls input').check();
  await expect(page.locator('.tx-source:visible')).toHaveCount(0);
  await expect(page.locator('.tx-result:visible')).toHaveCount(18);
  await page.locator('.tx-example-controls select').selectOption('callout-info');
  await expect(page).toHaveURL(/#callout-info$/);
  await expect(page.locator('#callout-info')).toBeInViewport();
});

test('all reader themes retain the selected callout on narrow screens', async ({page}) => {
  await page.setViewportSize({width:375,height:850});
  await page.goto(base+'books/syntax/chapters/ch-callouts.html#fold-open');
  await page.locator('.tx-theme-toggle').click();
  const choices = page.locator('[data-choice]');
  await expect(choices).toHaveCount(17);
  for (const choice of await choices.all()) {
    await page.locator('.tx-preset-trigger').click();
    await choice.click();
    await expect(page.locator('#fold-open details')).toBeInViewport();
    await expect(page.locator('#fold-open details')).toHaveAttribute('open','');
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
  }
});

test('every example has live content on desktop and mobile', async ({page}) => {
  for (const width of [1366,375]) {
    await page.setViewportSize({width,height:850});
    for (const chapter of exampleChapters()) {
      await page.goto(base+'books/syntax/chapters/'+chapter.id+'.html');
      await expect(page.locator('.tx-sample')).toHaveCount(chapter.sections.length);
      await expect(page.locator('.tx-source .tx-code-copy')).toHaveCount(chapter.sections.length);
      await expect(page.locator('.tx-result > div:last-child:empty, .katex-error, iframe')).toHaveCount(0);
      expect(await page.evaluate(()=>document.documentElement.scrollWidth),chapter.id).toBeLessThanOrEqual(width);
      const columns = await page.locator('.tx-sample').first().evaluate(el=>getComputedStyle(el).gridTemplateColumns.split(' ').length);
      expect(columns).toBe(width > 1100 ? 2 : 1);
      if (chapter.id === 'ch-media') {
        await expect(page.locator('.tx-result [data-frame-src]')).toHaveCount(4);
        await expect.poll(()=>page.locator('video').evaluate(el=>el.readyState)).toBeGreaterThan(0);
      }
      if (chapter.id === 'ch-math') await expect(page.locator('.tx-result .katex').first()).toBeVisible();
      if (chapter.id === 'ch-references') await expect(page.locator('#cite-bibliography .tx-result')).toContainText(/Rudin/i);
    }
  }
});
