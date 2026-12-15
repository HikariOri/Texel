import { test, expect } from '@playwright/test';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';

const root = process.cwd();
const bin = process.env.TEXEL_BIN || path.join(root, 'target/debug', process.platform === 'win32' ? 'texel.exe' : 'texel');

const relProject = `target/m32a/browser-${process.pid}`;
const project = path.join(root, relProject);
const base = `http://127.0.0.1:18765/${relProject}/dist`;

const AVATAR_SVG = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96"><rect width="96" height="96" rx="16" fill="#1d4ed8"/><circle cx="48" cy="38" r="16" fill="#fff"/><path d="M22 80c4-14 14-22 26-22s22 8 26 22" fill="#fff"/></svg>';

async function writeSiteFixture(dir) {
  await fs.mkdir(path.join(dir, 'assets'), { recursive: true });
  await fs.mkdir(path.join(dir, 'books/analysis/chapters'), { recursive: true });
  await fs.mkdir(path.join(dir, 'blog/posts/first'), { recursive: true });

  await fs.writeFile(path.join(dir, 'assets/avatar.svg'), AVATAR_SVG);
  await fs.writeFile(
    path.join(dir, 'texel.toml'),
    [
      'schema_version = 2',
      '',
      '[project]',
      'kind = "project"',
      'title = "墨蓝札记"',
      'description = "分析学讲义与技术随笔"',
      'language = "zh-CN"',
      '',
      '[profile]',
      'name = "林知"',
      'bio = "记录数学分析与编译系统笔记。"',
      'avatar = "assets/avatar.svg"',
      '',
      '[[profile.links]]',
      'label = "GitHub"',
      'url = "https://github.com/example"',
      '',
      '[footer]',
      'text = "© 2026 林知"',
      '',
      '[[books]]',
      'id = "analysis"',
      'path = "books/analysis/book.toml"',
      '',
      '[blog]',
      'path = "blog/blog.toml"',
      '',
      '[math]',
      'renderer = "mathjax"',
      'mode = "static"',
      '',
    ].join('\n'),
  );

  await fs.writeFile(
    path.join(dir, 'books/analysis/book.toml'),
    [
      'schema_version = 2',
      '',
      '[book]',
      'id = "analysis"',
      'title = "数学分析札记"',
      'subtitle = "实数与极限"',
      'authors = ["林知"]',
      'date = "2026-01-10"',
      'updated = "2026-03-18"',
      '',
      '[[parts]]',
      'id = "part-foundations"',
      'title = "基础篇"',
      '',
      '[[parts.chapters]]',
      'id = "ch-limits"',
      'title = "数列极限"',
      'source = "chapters/ch-limits.md"',
      '',
      '[[parts.chapters]]',
      'id = "ch-continuity"',
      'title = "连续函数"',
      'source = "chapters/ch-continuity.md"',
      '',
    ].join('\n'),
  );

  await fs.writeFile(
    path.join(dir, 'books/analysis/chapters/ch-limits.md'),
    [
      '# 数列极限',
      '',
      '## 基本定义 {#sec-def}',
      '',
      '::: definition {#def-limit title="极限"}',
      '若对任意 $\\varepsilon > 0$，存在 $N$ 使 $|a_n - L| < \\varepsilon$，则 $\\lim_{n\\to\\infty} a_n = L$。',
      ':::',
      '',
      '> [!note]',
      '> 本节建立实数列收敛的 $\\varepsilon$-$N$ 语言。',
      '',
      '## 唯一性 {#sec-uniq}',
      '',
      '参见 @def-limit。',
      '',
      ...Array.from({ length: 14 }, (_, i) => `### 展开段落 ${i + 1}\n\n这里用于验证长页面的滚动百分比回到顶部与目录导航体验（段落 ${i + 1}）。\n`),
    ].join('\n'),
  );

  await fs.writeFile(
    path.join(dir, 'books/analysis/chapters/ch-continuity.md'),
    [
      '# 连续函数',
      '',
      '## 局部连续性 {#sec-local}',
      '',
      '由 @def-limit 可以定义函数在一点处的连续性。',
      '',
    ].join('\n'),
  );

  await fs.writeFile(
    path.join(dir, 'blog/blog.toml'),
    [
      'schema_version = 2',
      '',
      '[blog]',
      'title = "随笔"',
      '',
      '[[articles]]',
      'id = "first"',
      'title = "为什么重写阅读器样式"',
      'source = "posts/first/index.md"',
      'date = "2026-03-20"',
      'summary = "探讨学术个人主页、博客卡片与电子书阅读壳层的统一设计。"',
      'tags = ["设计", "数学"]',
      '',
    ].join('\n'),
  );

  await fs.writeFile(
    path.join(dir, 'blog/posts/first/index.md'),
    [
      '# 为什么重写阅读器样式',
      '',
      '## 首页的克制 {#sec-home-design}',
      '',
      '首页适合用扁平留白与细线划分结构，并引用 @ref(analysis::def-limit)。',
      '',
      '## 博客的双栏节奏 {#sec-blog-rhythm}',
      '',
      ...Array.from({ length: 18 }, (_, i) => `### 小节 ${i + 1}\n\n这是用于验证博客文章双栏卡片布局、目录切换与滚动百分比回到顶部的长文内容段落 ${i + 1}。\n`),
    ].join('\n'),
  );
}

test.beforeAll(async () => {
  await writeSiteFixture(project);
  execFileSync(bin, ['build', '--project', project, '--output', 'dist']);
});

test.afterAll(async () => {
  await fs.rm(project, { recursive: true, force: true });
});

test('M32a rejects removed legacy themes and accepts sole default theme', async () => {
  for (const legacy of ['github', 'newsprint', 'night', 'pixyll', 'whitey', 'academic']) {
    const res = spawnSync(bin, ['build', '--project', project, '--output', 'dist-bad', '--theme', legacy], {
      encoding: 'utf-8',
    });
    expect(res.status, `legacy theme ${legacy} should fail`).not.toBe(0);
    expect(res.stderr + res.stdout).toMatch(/E000[12]/);
  }
  const ok = spawnSync(bin, ['check', '--project', project, '--theme', 'default'], { encoding: 'utf-8' });
  expect(ok.status).toBe(0);
});

test('M32a homepage shell: flat academic-blue light, NexT charcoal dark, and persistent font toggle', async ({ page }) => {
  const errors = [], external = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.route('**/*', route => {
    if (new URL(route.request().url()).hostname !== '127.0.0.1') {
      external.push(route.request().url());
      return route.abort();
    }
    return route.continue();
  });

  await page.emulateMedia({ colorScheme: 'light' });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto(`${base}/index.html`);

  await expect(page.locator('body')).toHaveClass(/tx-shell-home/);
  await expect(page.locator('.tx-topbar')).toHaveCSS('position', 'sticky');
  await expect(page.locator('body')).toHaveCSS('background-color', 'rgb(255, 255, 255)');
  const accent = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--tx-accent').trim());
  expect(accent.toLowerCase()).toBe('#1d4ed8');

  // Switch to dark mode -> pure deep charcoal (#16171a = rgb(22, 23, 26))
  await page.locator('.tx-theme-toggle').click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.locator('body')).toHaveCSS('background-color', 'rgb(22, 23, 26)');

  // Toggle font Sans -> Serif and verify persistence across reload
  await expect(page.locator('html')).toHaveAttribute('data-font', 'sans');
  const sansFont = await page.evaluate(() => getComputedStyle(document.body).fontFamily);
  await page.locator('.tx-font-toggle').click();
  await expect(page.locator('html')).toHaveAttribute('data-font', 'serif');
  const serifFont = await page.evaluate(() => getComputedStyle(document.body).fontFamily);
  expect(serifFont).not.toBe(sansFont);
  expect(serifFont.toLowerCase()).toContain('serif');

  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.locator('html')).toHaveAttribute('data-font', 'serif');

  expect(errors).toEqual([]);
  expect(external).toEqual([]);
});

test('M32a blog post shell: NexT two-column cards, TOC/Overview tabs, and back-to-top percentage', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto(`${base}/articles/first/index.html`);

  await expect(page.locator('body')).toHaveClass(/tx-shell-post/);
  await expect(page.locator('.tx-post-card')).toBeVisible();
  await expect(page.locator('.tx-post-sidebar')).toBeVisible();
  await expect(page.locator('.tx-outline')).toBeVisible();

  // Switch between TOC and Overview tabs
  const overviewTab = page.locator('.tx-sidebar-tab[data-tab="overview"]');
  const tocTab = page.locator('.tx-sidebar-tab[data-tab="toc"]');
  await overviewTab.click();
  await expect(page.locator('.tx-sidebar-overview')).toBeVisible();
  await expect(page.locator('.tx-sidebar-overview .tx-profile-name')).toHaveText('林知');
  await expect(page.locator('.tx-outline')).toBeHidden();
  await tocTab.click();
  await expect(page.locator('.tx-outline')).toBeVisible();

  // Scroll down -> back-to-top button shows percentage and scrolls back to top
  await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
  const btt = page.locator('.tx-back-to-top');
  await expect(btt).toBeVisible();
  await expect(btt).toContainText(/%/);
  await btt.click();
  await page.waitForFunction(() => window.scrollY < 10);
});

test('M32a book shell: mdBook collapsible/resizable sidebar, chapter pager, and mobile drawer', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto(`${base}/books/analysis/chapters/ch-limits.html`);

  await expect(page.locator('body')).toHaveClass(/tx-shell-book/);
  const sidebar = page.locator('aside.tx-book-sidebar');
  await expect(sidebar).toBeVisible();
  await expect(sidebar.locator('a[href="ch-limits.html"].is-active')).toHaveCount(1);
  await expect(sidebar.locator('a[href="#sec-def"]')).toBeVisible();

  // Resize sidebar width via drag handle
  const beforeBox = await sidebar.boundingBox();
  const handle = page.locator('.tx-sidebar-resizer');
  const hBox = await handle.boundingBox();
  await page.mouse.move(hBox.x + hBox.width / 2, hBox.y + 80);
  await page.mouse.down();
  await page.mouse.move(hBox.x + 60, hBox.y + 80, { steps: 6 });
  await page.mouse.up();
  const afterBox = await sidebar.boundingBox();
  expect(afterBox.width).toBeGreaterThan(beforeBox.width + 30);

  // Collapse sidebar and verify persistence when moving to next chapter via pager
  await page.locator('.tx-sidebar-toggle').click();
  await expect(page.locator('html')).toHaveAttribute('data-sidebar', 'collapsed');
  await page.locator('.tx-pager .tx-next').click();
  await expect(page).toHaveURL(/ch-continuity\.html$/);
  await expect(page.locator('html')).toHaveAttribute('data-sidebar', 'collapsed');
  await expect(page.locator('.tx-pager .tx-prev')).toBeVisible();

  // Re-open on desktop, then check mobile drawer with no horizontal overflow
  await page.locator('.tx-sidebar-toggle').click();
  await expect(page.locator('html')).not.toHaveAttribute('data-sidebar', 'collapsed');

  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(`${base}/books/analysis/chapters/ch-limits.html`);
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(1);
  await page.locator('.tx-sidebar-toggle').click();
  await expect(page.locator('body')).toHaveClass(/tx-sidebar-mobile-open/);
});
