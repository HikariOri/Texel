import fs from 'node:fs';
import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';

const base = 'http://127.0.0.1:18765/examples/site/dist';
const article = base + '/blog/rendering-pipeline/index.html';

test.beforeAll(() => {
  execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', 'examples/site']);
});

test('seven independent embeds, local formulas and printable source links', async ({ page }) => {
  const outside = [];
  await page.route('**/*', route => {
    const url = route.request().url();
    if (new URL(url).hostname === '127.0.0.1') return route.continue();
    outside.push(url);
    return route.abort();
  });
  await page.setViewportSize({ width: 390, height: 820 });
  await page.goto(base + '/index.html');
  const csp = page.locator('meta[http-equiv="Content-Security-Policy"]');
  await expect(csp).not.toHaveAttribute('content', /frame-src/);
  await page.goto(article);
  await expect(csp).toHaveAttribute('content', /frame-src https:\/\/sketchfab.com https:\/\/www.desmos.com https:\/\/www.youtube.com$/);
  await expect(page.locator('.tx-math mjx-container').first()).toBeVisible();
  await expect(page.locator('iframe')).toHaveCount(0);
  expect(outside).toEqual([]);
  await expect(page.locator('.tx-media + figcaption .tx-caption-label')).toHaveText([
    '模型 1', '图 1', '图 2', '图 3', '图 4', '图 5', '视频 1',
  ]);
  for (const [id, label] of [['fig-model', '模型 1'], ['fig-plane', '图 1'], ['video-demo', '视频 1']]) {
    await expect(page.locator('article a[href$="#' + id + '"]').first()).toHaveText(label);
  }
  const stages = page.locator('.tx-media-stage');
  await expect(stages).toHaveCount(7);
  const sources = [
    'https://sketchfab.com/models/25c098543a2d4f579bee56ba7d82b70d/embed',
    ...['4ssj1lzhvp','yj9pdz1cws','h4ung9cru1','tpsuk871fg'].map(id => 'https://www.desmos.com/calculator/' + id + '?embed'),
    'https://www.desmos.com/3d/23cep9amn9?embed',
    'https://www.youtube.com/embed/M7lc1UVf-VE',
  ];
  for (const [i, src] of sources.entries()) {
    await stages.nth(i).getByRole('button').press('Enter');
    await expect(stages.nth(i).locator('iframe')).toHaveAttribute('src', src);
    await expect.poll(() => outside.length).toBe(i + 1);
    expect(outside[i]).toBe(src);
  }
  await page.emulateMedia({ media: 'print' });
  await expect(stages.first()).toBeHidden();
  await expect(page.locator('.tx-media a:visible')).toHaveCount(7);
});

test('links work without JavaScript', async ({ browser }) => {
  const page = await browser.newPage({ javaScriptEnabled: false });
  await page.goto(article);
  await expect(page.locator('.tx-media a:visible')).toHaveCount(7);
  await expect(page.locator('iframe, .tx-media button:visible')).toHaveCount(0);
  await page.close();
});

if (process.env.TEXEL_LIVE_EMBEDS === '1') {
  test('provider pages respond and initialize interactive controls', async ({ page }) => {
    test.setTimeout(90000);
    page.on('requestfailed', req => {
      if (req.resourceType() === 'document') console.log(new URL(req.url()).hostname, req.failure()?.errorText);
    });
    page.on('response', res => {
      if (res.request().resourceType() === 'document') console.log(new URL(res.url()).hostname, res.status());
    });
    await page.goto(article);
    const stages = page.locator('.tx-media-stage');
    const indices = [0, 1, 5, 6];
    for (const index of indices) {
      await stages.nth(index).getByRole('button').click();
    }
    await Promise.all(indices.map(async index => {
      const stage = stages.nth(index);
      const frame = stage.frameLocator('iframe');
      const controls = index === 6 ? '.ytp-large-play-button' : index === 0 ? 'canvas, .start' : 'canvas';
      await expect.soft(frame.locator(controls).first()).toBeVisible({ timeout: 30000 });
    }));
  });
}

for (const [locale, model, video] of [['en', 'Model', 'Video'], ['ja', 'モデル', '動画'], ['zh-CN', '模型', '视频']]) {
  test('independent media counters and references: ' + locale, async ({ page }) => {
    const root = fs.mkdtempSync('target/media-');
    const dir = root + '/blogs/demo';
    fs.mkdirSync(dir + '/assets', { recursive: true });
    fs.copyFileSync('site/assets/wave.webm', dir + '/assets/wave.webm');
    fs.writeFileSync(root + '/texel.config.ts', 'export default ' + JSON.stringify({
      site: { title: 'Media' }, i18n: { defaultLocale: locale },
    }));
    fs.writeFileSync(dir + '/index.md', [
      '---', 'title: Demo', '---', '# Demo', '',
      '@ref(fig-model) / @ref(video-local) / @ref(video-online)', '',
      '::: embed {#video-local type="video" src="assets/wave.webm" title="Wave"}', ':::', '',
      '::: embed {type="youtube" src="M7lc1UVf-VE" title="Skip" numbered=false}', ':::', '',
      '::: embed {#fig-model type="sketchfab" src="25c098543a2d4f579bee56ba7d82b70d" title="3D"}', ':::', '',
      '::: embed {#video-online type="youtube" src="M7lc1UVf-VE" title="Video"}', ':::', '',
    ].join('\n'));
    execFileSync(process.execPath, ['packages/texel/dist/cli.js', 'build', '--project', root]);
    await page.goto(new URL('/' + root + '/dist/blog/demo/index.html', base).href);
    await expect(page.locator('.tx-caption-label')).toHaveText([video + ' 1', model + ' 1', video + ' 2']);
    await expect(page.locator('article .tx-ref')).toHaveText([model + ' 1', video + ' 1', video + ' 2']);
  });
}

test('author, pinned posts, category tree and series links', async ({page}) => {
  await page.setViewportSize({width:390,height:844});
  await page.goto(base+'/index.html');
  await expect(page.locator('.tx-stats b')).toHaveText(['3','1','4','4']);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth <= innerWidth)).toBeTruthy();
  const qr = page.locator('button[data-qr]');
  await qr.click();
  await expect(page.getByRole('dialog')).toBeVisible();
  await expect.poll(()=>page.locator('.tx-social dialog img').evaluate(img=>img.naturalWidth)).toBeGreaterThan(0);
  await page.keyboard.press('Escape');
  await expect(qr).toBeFocused();
  await page.locator('.tx-stats a').first().click();
  await expect(page.locator('.tx-feed-item h2').first()).toHaveText('矩阵的几何意义');
  await page.locator('.tx-read').first().click();
  await expect(page.locator('.tx-article-toc')).toHaveCount(0);
  await expect(page.locator('.tx-cover')).toBeVisible();
  await expect(page.locator('meta[name=description]')).toHaveAttribute('content',/旋转和反射/);
  await expect(page.locator('.tx-eq mjx-container')).toBeVisible();
  await page.locator('a[rel=next]').click();
  await expect(page.locator('.tx-article-toc')).toBeVisible();
  await expect(page.locator('a[rel=prev]')).toContainText('矩阵的几何意义');
  await page.locator('.tx-series-chip').click();
  await expect(page.locator('.tx-directory a')).toHaveText(['矩阵的几何意义','理解奇异值分解']);
  await page.goto(base+'/categories/index.html');
  await page.locator('.tx-directory a').filter({hasText:'数学'}).click();
  await expect(page.locator('.tx-directory li')).toHaveCount(2);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth <= innerWidth)).toBeTruthy();
});
