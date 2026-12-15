import { expect, test } from '@playwright/test';
import { execFileSync, spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import path from 'node:path';
import fs from 'node:fs';
import { installMathCdnRoute } from './cdn_mock.mjs';

const bin = process.env.TEXEL_BIN || path.resolve('target/debug/texel' + (process.platform === 'win32' ? '.exe' : ''));
const url = 'http://127.0.0.1:18765/examples/site/dist/';

test('local video plays and seeks through texel serve', async ({ page }) => {
  const external = [];
  await installMathCdnRoute(page, external);
  const server = spawn(bin, ['serve', '--project', 'tests/m27/fixture', '--port', '0', '--json']);
  try {
    const lines = createInterface({ input: server.stdout });
    const ready = await lines[Symbol.asyncIterator]().next();
    const { url: base } = JSON.parse(ready.value);
    await page.setViewportSize({ width: 360, height: 640 });
    await page.goto(base + 'chapters/ch-wave.html');
    const video = page.locator('#fig-wave video');
    await expect(video).toBeVisible();
    await expect(video).toHaveJSProperty('paused', true);
    await expect(video).toHaveJSProperty('controls', true);
    expect((await video.boundingBox()).width).toBeLessThan(360);
    await video.evaluate(v => v.play());
    await expect.poll(() => video.evaluate(v => v.currentTime)).toBeGreaterThan(0);
    await video.evaluate(v => { v.pause(); v.currentTime = 1.25; });
    await expect.poll(() => video.evaluate(v => !v.seeking && v.currentTime > 1)).toBe(true);
    await expect(video).toHaveJSProperty('videoWidth', 320);
    await page.locator('article a[data-target="fig-wave"]').first().click();
    await expect(page).toHaveURL(/#fig-wave$/);
    expect(external).toEqual([]);
  } finally {
    server.kill();
  }
});

test('lightbox keeps controls reachable and supports keyboard, drag and reset', async ({ page }) => {
  await installMathCdnRoute(page, []);
  execFileSync(bin, ['build', '--project', 'examples/textbook']);
  await page.setViewportSize({ width: 320, height: 600 });
  await page.goto('http://127.0.0.1:18765/examples/textbook/dist/html/chapters/ch-linear.html');
  const source = page.locator('#fig-circle img');
  const dialog = page.locator('.tx-lightbox-backdrop');
  const image = dialog.locator('img');
  await expect(source).toHaveJSProperty('naturalWidth', 160);
  await source.click();
  await expect(dialog).toBeVisible();
  for (const button of await dialog.locator('button').all()) {
    const box = await button.boundingBox();
    expect(box.height).toBeGreaterThanOrEqual(40);
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(320);
  }
  await image.click();
  const start = await image.boundingBox();
  await page.mouse.move(160, start.y + start.height / 2);
  await page.mouse.down();
  await page.mouse.move(220, start.y + start.height / 2, { steps: 5 });
  await page.mouse.up();
  await expect(dialog).toHaveAttribute('data-zoom', '2');
  expect((await image.boundingBox()).x).toBeGreaterThan(start.x + 30);
  await page.keyboard.press('ArrowRight');
  await expect(dialog).toHaveAttribute('data-zoom', '1');
  await expect(dialog.locator('.tx-lightbox-caption')).toContainText('单位圆参考');
  await page.keyboard.press('=');
  await page.keyboard.press('0');
  await expect(dialog).toHaveAttribute('data-zoom', '1');
  await page.keyboard.press('Escape');
  await expect(source).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(dialog.locator('.tx-lightbox-close')).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(dialog.locator('.tx-lightbox-prev')).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(dialog.locator('.tx-lightbox-close')).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
});

test('copy code preserves highlighted and plain text and reports denied access', async ({ page }) => {
  await installMathCdnRoute(page, []);
  const project = 'tests/m22/fixture';
  execFileSync(bin, ['build', '--project', project]);
  await page.setViewportSize({ width: 360, height: 720 });
  // Capture the exact API input without replacing the user's clipboard.
  await page.addInitScript(() => {
    window.copies = [];
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: {
      async writeText(text) {
        if (window.denyCopy) throw new DOMException('Denied', 'NotAllowedError');
        window.copies.push(text);
      },
    } });
  });
  await page.goto('http://127.0.0.1:18765/' + project + '/dist/html/chapters/ch-copy.html');
  await expect(page.locator('pre .tx-hl-kw').first()).toBeVisible();
  const buttons = page.locator('.tx-code-copy');
  await expect(buttons).toHaveCount(2, { timeout: 2000 });
  await buttons.first().press('Enter');
  await expect(buttons.first()).toHaveText('已复制');
  await buttons.last().click();
  await expect(buttons.last()).toHaveText('已复制');
  expect(await page.evaluate(() => window.copies)).toEqual([
    "def example():\n\n    return \"<中文> & 'text'\"\n", "\tplain text\n",
  ]);
  await page.evaluate(() => { window.denyCopy = true; });
  await buttons.first().click();
  await expect(buttons.first()).toHaveText('复制失败');
  await expect(buttons.first()).toHaveText('复制');
  await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { value: undefined }));
  await buttons.last().click();
  await expect(buttons.last()).toHaveText('复制失败');
  await page.emulateMedia({ media: 'print' });
  await expect(buttons.first()).toBeHidden();
  await expect(page.locator('pre code').first()).toBeVisible();
});

test.describe('single-image lightbox', () => {
  test.use({ hasTouch: true, viewport: { width: 375, height: 670 } });
  test('touch controls reset zoom and skip disabled navigation', async ({ page }) => {
    await installMathCdnRoute(page, []);
    execFileSync(bin, ['build', '--project', 'site']);
    await page.goto('http://127.0.0.1:18765/site/dist/html/books/guide/chapters/ch-overview.html');
    const source = page.locator('#fig-texel-pipeline img');
    await source.tap();
    const dialog = page.getByRole('dialog', { name: '图片灯箱预览' });
    await expect(dialog.getByRole('button', { name: '上一张' })).toBeDisabled();
    await expect(dialog.getByRole('button', { name: '下一张' })).toBeDisabled();
    await page.keyboard.press('Tab');
    await expect(dialog.getByRole('button', { name: '缩小' })).toBeFocused();
    await dialog.getByRole('button', { name: '放大' }).tap();
    await expect(dialog).toHaveAttribute('data-zoom', '1.25');
    await page.setViewportSize({ width: 670, height: 375 });
    await dialog.getByRole('button', { name: /重置缩放/ }).tap();
    await expect(dialog).toHaveAttribute('data-zoom', '1');
    await dialog.getByRole('button', { name: '关闭灯箱' }).tap();
    await expect(dialog).toBeHidden();
    await expect(source).toBeFocused();
  });
});

test('language links keep the reader in the same guide chapter', async ({ page }) => {
  const external = [];
  await installMathCdnRoute(page, external);
  execFileSync(bin, ['build', '--project', 'site']);
  const root = 'http://127.0.0.1:18765/site/dist/html/books/';
  const chapter = '/chapters/ch-config.html';
  await page.goto(root + 'guide' + chapter);
  for (const [id, label, title] of [
    ['guide-en', 'English', 'Configuration and publishing'],
    ['guide-ja', '日本語', '設定、書籍と記事の公開'],
    ['guide', '简体中文', '项目配置与目录结构'],
  ]) {
    const link = page.locator(`article a[data-target="${id}::ch-config"]`).first();
    await expect(link).toHaveText(label);
    await link.click();
    await expect(page).toHaveURL(root + id + chapter);
    await expect(page.locator('h1').first()).toContainText(title);
  }
  expect(external).toEqual([]);
});

for (const renderer of ['mathjax', 'katex']) {
  for (const mode of ['dynamic', 'static']) {
    test(`equation reference: ${renderer} ${mode} assets and numbers`, async ({ page }) => {
      const external = [];
      const requests = await installMathCdnRoute(page, external);
      const project = 'tests/m13/fixtures/equations';
      execFileSync(bin, ['build', '--project', project, '--renderer', renderer, '--math-mode', mode]);
      await page.goto('http://127.0.0.1:18765/' + project + '/dist/html/chapters/ch-sums.html');
      await expect(page.locator('#eq-first ' + (renderer === 'mathjax' ? 'svg' : '.katex'))).toBeVisible();
      await expect(page.locator('.tx-equation-number')).toHaveText(['(1.1)', '(1.2)', '(1.3)']);
      await expect(page.locator('#eq-skip .tx-equation-number')).toHaveCount(0);
      await page.evaluate(() => document.fonts.ready);
      if (renderer === 'mathjax') {
        if (mode === 'static') expect(requests).toEqual([]);
        else expect(requests.some(u => u.includes('/mathjax@'))).toBe(true);
      } else {
        expect(requests.some(u => u.endsWith('/katex.min.js'))).toBe(mode === 'dynamic');
        expect(requests.some(u => u.endsWith('/katex.min.css'))).toBe(true);
        expect(requests.some(u => u.endsWith('/copy-tex.min.js'))).toBe(true);
        expect(requests.some(u => u.includes('/fonts/'))).toBe(true);
      }
      expect(external).toEqual([]);
    });
  }
}

test('chapter layout links book, part, chapter, section and object anchors', async ({ page }) => {
  const external = [];
  await installMathCdnRoute(page, external);
  const project = 'tests/m11/fixtures/chapters';
  execFileSync(bin, ['build', '--project', project]);
  const root = 'http://127.0.0.1:18765/' + project + '/dist/html/';
  await page.goto(root + 'index.html');
  await page.locator('main .tx-toc a[href="parts/part-basics.html"]').click();
  await page.locator('.tx-toc a[href="../chapters/ch-limits.html#sec-limit"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-limits.html#sec-limit');
  await expect(page.locator('h1')).toHaveCount(1);
  await expect(page.locator('article > section > h2')).toHaveCount(2);
  await page.locator('[data-section-id="sec-limit"] > p a[href="ch-derivatives.html#sec-definition"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-derivatives.html#sec-definition');
  await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
  await page.locator('aside.tx-book-sidebar a[href="#sec-rule"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-derivatives.html#sec-rule');
  await expect(page.locator('h2#sec-rule')).toHaveClass(/tx-jump-highlight/);
  await page.locator('[data-section-id="sec-rule"] > p a[href="#thm-smooth"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-derivatives.html#thm-smooth');
  await expect(page.locator('#thm-smooth')).toHaveClass(/tx-jump-highlight/);
  await page.locator('.tx-backlinks [data-backlink-target="sec-definition"] .tx-backlink-link[href="ch-limits.html#sec-limit"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-limits.html#sec-limit');
  expect(external).toEqual([]);
});

test('default site, NewCM and preview-only export', async ({ page }) => {
  const external = [];
  const requests = await installMathCdnRoute(page, external);
  for (const args of [[], ['--blog', 'svd']]) {
    // The examples default to KaTeX; select MathJax to exercise the v2 NewCM font.
    execFileSync(bin, ['build', '--project', 'examples/site', '--renderer', 'mathjax', ...args]);
  }
  await page.goto(url + 'html/index.html');
  await page.locator('.tx-topbar a[href="books/index.html"]').click();
  await expect(page.locator('.tx-books .tx-entry')).toHaveCount(1);
  await page.locator('.tx-books .tx-entry').click();
  await page.locator('main .tx-toc a[href="chapters/ch-matrices.html#sec-spectral"]').click();
  await expect(page.locator('.tx-side')).toHaveCount(0);
  await expect(page.locator('aside.tx-book-sidebar a[href="#sec-spectral"]')).toBeVisible();
  await expect(page.locator('.tx-chapter-toc')).toHaveCount(0);
  await expect(page.locator('body')).toHaveAttribute('data-math-ready', 'true');
  await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
  await expect(page.locator('.tx-math svg').first()).toBeVisible();
  expect(requests.some(r => r.includes('mathjax-newcm-font'))).toBeTruthy();
  await page.locator('.tx-theme-toggle').click();
  await page.goto(url + 'articles/svd/index.html');
  const ref = page.locator('.tx-unavailable').first();
  await expect(ref).not.toHaveAttribute('href', /.+/);
  await ref.hover();
  await expect(page.locator('.tx-hover-card')).toContainText('未包含');
  await expect(page.locator('.tx-hover-card svg').first()).toBeVisible();
  await page.setViewportSize({ width: 390, height: 844 });
  await ref.focus();
  await expect(page.locator('.tx-hover-card')).toBeVisible();
  expect(external).toEqual([]);
});

test('static NewCM previews work without a CDN or the target pages', async ({ page }) => {
  const external = [];
  const requests = await installMathCdnRoute(page, external);
  const args = ['build', '--project', 'examples/site', '--blog', 'svd', '--renderer', 'mathjax',
    '--math-mode', 'static', '--output', 'dist/static-preview'];
  execFileSync(bin, args);
  await page.goto(url + 'static-preview/index.html');
  await expect(page.locator('.tx-math svg').first()).toBeVisible();
  await page.locator('.tx-unavailable').first().focus();
  await expect(page.locator('.tx-hover-card svg').first()).toBeVisible();
  await expect(page.locator('.tx-backlink-snippet')).toHaveCount(0);
  execFileSync(bin, ['build', '--project', 'examples/site', '--renderer', 'mathjax', '--math-mode', 'static',
    '--output', 'dist/static-full']);
  await page.goto(url + 'static-full/books/algebra/chapters/ch-matrices.html');
  const fromPost = page.locator('[data-backlink-from="svd::sec-texel-post"] .tx-backlink-snippet');
  await expect(fromPost.locator('.tx-ref-plain')).toHaveText('定理 1.1.1');
  await expect(fromPost.locator('svg')).toBeVisible();
  expect(requests).toEqual([]);
  expect(external).toEqual([]);
});

test('default glossary aligns column text and fits narrow screens', async ({ page }, info) => {
  await installMathCdnRoute(page, []);
  execFileSync(bin, ['build', '--project', 'examples/site', '--renderer', 'katex', '--output', 'dist/katex']);
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.goto(url + 'katex/books/algebra/pages/glossary.html');
  for (const width of [1440, 914, 390]) {
    await page.setViewportSize({ width, height: 800 });
    await expect(page.locator('.tx-outline')).toBeVisible();
    await page.screenshot({ path: info.outputPath('glossary-' + width + '.png') });
    const table = await page.locator('table.tx-table').boundingBox();
    const article = await page.locator('article').boundingBox();
    expect(Math.abs(table.x + table.width / 2 - article.x - article.width / 2)).toBeLessThan(1);
    expect(table.width).toBe(article.width);
    const offsets = await page.locator('table.tx-table').evaluate(table => {
      const start = cell => {
        const range = document.createRange();
        range.selectNodeContents(cell);
        return range.getBoundingClientRect().left;
      };
      return [...table.rows[0].cells].map((cell, i) =>
        Math.abs(start(cell) - start(table.rows[1].cells[i])));
    });
    for (const offset of offsets) expect(offset).toBeLessThan(1);
    if (width === 914) {
      await page.locator('.tx-theme-toggle').click();
      await page.screenshot({ path: info.outputPath('glossary-light.png') });
      await page.locator('.tx-theme-toggle').click();
    }
    expect.soft(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
});

test('explicit Markdown alignment applies to headers and data', async ({ page }) => {
  await installMathCdnRoute(page, []);
  execFileSync(bin, ['build', '--project', 'examples/textbook']);
  await page.goto('http://127.0.0.1:18765/examples/textbook/dist/html/chapters/ch-derivative.html');
  const table = page.locator('table.tx-table').filter({ hasText: '导数' }).first();
  for (const row of ['thead tr', 'tbody tr']) {
    const alignment = await table.locator(row).first().evaluate(tr =>
      [...tr.cells].map(cell => getComputedStyle(cell).textAlign));
    expect(alignment).toEqual(['left', 'center', 'right']);
  }
});

test('cross-work backlinks reuse rendered paragraphs and jump highlights expire', async ({ page }, info) => {
  await installMathCdnRoute(page, []);
  execFileSync(bin, ['build', '--project', 'examples/site', '--renderer', 'katex', '--output', 'dist/katex']);
  await page.goto(url + 'katex/articles/svd/index.html');
  await page.setViewportSize({ width: 1440, height: 980 });
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.locator('[data-target="algebra::thm-spectral"]').click();
  const target = page.locator('#thm-spectral');
  await expect(target).toHaveClass(/tx-jump-highlight/);
  await expect(target).not.toHaveClass(/tx-jump-highlight/);
  expect.soft(await target.evaluate(el => getComputedStyle(el).outlineStyle)).toBe('none');
  expect.soft(await target.getAttribute('data-jump-highlighted')).toBeNull();
  expect(page.url()).toContain('#thm-spectral');
  const card = page.locator('[data-backlink-from="svd::sec-texel-post"]');
  expect.soft(await card.innerText()).not.toContain('@ref(');
  expect.soft(await card.locator('.tx-ref-plain').allTextContents()).toContain('定理 1.1.1');
  expect.soft(await card.locator('.katex').count()).toBe(1);
  await page.screenshot({ path: info.outputPath('backlink.png'), fullPage: true });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.locator('.tx-backlink-group-head', { hasText: '来自其他页面' }).locator('.tx-backlink-target-link').click();
  await expect(target).toHaveClass(/tx-jump-highlight/);
  await expect(target).not.toHaveClass(/tx-jump-highlight/);
  await expect(target).toHaveCSS('box-shadow', 'none');
  await card.locator('.tx-backlink-link').click();
  const fromBook = page.locator('[data-backlink-from="algebra::sec-spectral"] .tx-backlink-snippet');
  await expect(fromBook).toContainText('公式 (1)');
  await expect(fromBook.locator('.katex')).toBeVisible();
});

test('Markdown include navigation follows the parent file and links across chapters', async ({ page }) => {
  const external = [];
  await installMathCdnRoute(page, external);
  const project = 'tests/m12/fixtures/include';
  execFileSync(bin, ['build', '--project', project]);
  const root = 'http://127.0.0.1:18765/' + project + '/dist/html/';
  await page.goto(root + 'parts/part-basic.html');
  await page.locator('main .tx-toc a[href="../chapters/ch-limits.html"]').click();
  await expect(page.locator('article h2')).toHaveText(['1.1数列极限', '1.2函数极限']);
  await page.locator('[data-section-id="sec-function"] > p [data-target="def-continuity"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-continuity.html#def-continuity');
  await page.locator('.tx-backlink-link[href="ch-limits.html#sec-function"]').click();
  await expect(page).toHaveURL(root + 'chapters/ch-limits.html#sec-function');
  expect(external).toEqual([]);
});

test('Default theme renders the same derivative chapter from TOML and Markdown', async ({ page }, info) => {
  await installMathCdnRoute(page, []);
  await page.setViewportSize({ width: 1440, height: 1280 });
  await page.emulateMedia({ colorScheme: 'dark' });
  const root = info.outputPath('comparison');
  fs.mkdirSync(root, { recursive: true });
  const section = name => fs.readFileSync('examples/textbook/analysis/' + name, 'utf8').replace(/\r\n/g, '\n');
  const product = section('product-rule.md').replace('## 乘积法则与数值微分\n', '## 乘积法则与数值微分 {#sec-product-rule}\n');
  fs.writeFileSync(path.join(root, 'derivative.md'), '# 导数、算法与习题\n\n' + section('derivative.md') + '\n' + product);
  fs.writeFileSync(path.join(root, 'intro.md'), '# 连续性\n\n::: definition {#def-continuity}\n连续性\n:::\n');
  fs.writeFileSync(path.join(root, 'part.md'), '\\include{intro.md}\n\\include{derivative.md}\n');
  const book = 'schema_version=2\n[book]\nid="math"\ntitle="分析"\n[[parts]]\nid="p"\ntitle="微积分"\n';
  const chapters = '[[parts.chapters]]\nid="ch-p-1"\ntitle="连续性"\nsource="intro.md"\n' +
    '[[parts.chapters]]\nid="ch-p-2"\ntitle="导数、算法与习题"\nsource="derivative.md"\n';
  const config = 'schema_version=2\n[project]\nkind="book"\ntitle="分析"\nlanguage="zh-CN"\n' +
    '[math]\nrenderer="katex"\n[math.macros]\nNN="\\\\mathbb{N}"\nRR="\\\\mathbb{R}"\n';
  const render = async mode => {
    fs.writeFileSync(path.join(root, 'texel.toml'), config + '[theme]\nname="default"\n');
    fs.writeFileSync(path.join(root, 'book.toml'), book + (mode === 'toml' ? chapters : 'source="part.md"\n'));
    execFileSync(bin, ['build', '--project', root]);
    const rel = path.relative(process.cwd(), root).split(path.sep).join('/');
    await page.goto('http://127.0.0.1:18765/' + rel + '/dist/html/chapters/ch-p-2.html?' + mode);
    await expect(page.locator('body')).toHaveAttribute('data-math-errors', '0');
    await page.evaluate(() => document.fonts.ready);
    const table = await page.locator('#tbl-derivatives').boundingBox();
    await page.evaluate(y => window.scrollTo(0, Math.round(y) - 100), table.y);
    const shot = await page.screenshot({ path: info.outputPath(mode + '.png') });
    return { width: table.width, shot };
  };
  const original = await render('toml');
  const current = await render('markdown');
  expect(original.width).toBeGreaterThan(600);
  expect(current.width).toBe(original.width);
  expect(current.shot.equals(original.shot)).toBe(true);
});
