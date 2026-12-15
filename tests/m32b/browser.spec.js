import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';

const root = process.cwd();
const bin = process.env.TEXEL_BIN || path.join(root, 'target/debug', process.platform === 'win32' ? 'texel.exe' : 'texel');

const relProject = `target/m32b/browser-${process.pid}`;
const project = path.join(root, relProject);
const base = `http://127.0.0.1:18765/${relProject}/dist`;

async function writePersonalSite(dir) {
  await fs.mkdir(path.join(dir, 'books/algebra/chapters'), { recursive: true });
  await fs.mkdir(path.join(dir, 'blog/posts/a'), { recursive: true });
  await fs.mkdir(path.join(dir, 'blog/posts/b'), { recursive: true });

  await fs.writeFile(
    path.join(dir, 'texel.toml'),
    [
      'schema_version = 2',
      '',
      '[project]',
      'kind = "project"',
      'title = "个人站验收"',
      'description = "书籍、博客与关于页"',
      'language = "zh-CN"',
      '',
      '[profile]',
      'name = "林知"',
      'bio = "数学笔记作者"',
      '',
      '[[profile.links]]',
      'label = "GitHub"',
      'url = "https://github.com/example"',
      '',
      '[about]',
      'path = "about.md"',
      'title = "关于"',
      '',
      '[footer]',
      'text = "© 2026 林知"',
      '',
      '[[books]]',
      'id = "algebra"',
      'path = "books/algebra/book.toml"',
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
    path.join(dir, 'about.md'),
    [
      '# 关于我',
      '',
      '欢迎阅读我的数学笔记，核心定理见 @ref(algebra::thm-core)，经典恒等式 $e^{i\\pi}+1=0$。',
      '',
      '> [!tip]',
      '> 本页使用完整 Texel Markdown 管线编译。',
      '',
    ].join('\n'),
  );

  await fs.writeFile(
    path.join(dir, 'books/algebra/book.toml'),
    [
      'schema_version = 2',
      '',
      '[book]',
      'id = "algebra"',
      'title = "代数讲义"',
      'date = "2026-01-05"',
      'tags = ["代数", "教材"]',
      '',
      '[[parts]]',
      'id = "part-1"',
      'title = "基础"',
      '',
      '[[parts.chapters]]',
      'id = "ch-1"',
      'title = "核心定理"',
      'source = "chapters/ch-1.md"',
      'tags = ["谱定理", "代数"]',
      '',
    ].join('\n'),
  );

  await fs.writeFile(
    path.join(dir, 'books/algebra/chapters/ch-1.md'),
    '# 核心定理\n\n## 引论 {#sec-1}\n\n::: theorem {#thm-core title="主定理"}\n若 $A$ 对称，则特征值为实数。\n:::\n',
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
      'id = "a"',
      'title = "今年的新文章"',
      'source = "posts/a/index.md"',
      'date = "2026-03-15"',
      'updated = "2026-04-01"',
      'summary = "包含更新日期与阅读统计的文章。"',
      'tags = ["代数", "笔记"]',
      '',
      '[[articles]]',
      'id = "b"',
      'title = "去年的随笔"',
      'source = "posts/b/index.md"',
      'date = "2025-10-08"',
      'summary = "用于验证按年归档与标签聚合。"',
      'tags = ["代数"]',
      '',
    ].join('\n'),
  );

  await fs.writeFile(
    path.join(dir, 'blog/posts/a/index.md'),
    '# 今年的新文章\n\n## 一节 {#sec-a}\n\n参见 @ref(algebra::thm-core) 与公式 $x^2 + 1 = 0$。\n',
  );
  await fs.writeFile(
    path.join(dir, 'blog/posts/b/index.md'),
    '# 去年的随笔\n\n旧文回顾。\n',
  );
}

test.beforeAll(async () => {
  await writePersonalSite(project);
  execFileSync(bin, ['build', '--project', project, '--output', 'dist']);
});

test.afterAll(async () => {
  await fs.rm(project, { recursive: true, force: true });
});

test('M32b personal site: about, books, blog, archives, tags navigation with static math and zero external requests', async ({ page }) => {
  const errors = [], external = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.route('**/*', route => {
    if (new URL(route.request().url()).hostname !== '127.0.0.1') {
      external.push(route.request().url());
      return route.abort();
    }
    return route.continue();
  });

  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto(`${base}/index.html`);
  await expect(page.locator('.tx-books')).toHaveCount(0);
  await expect(page.locator('.tx-articles')).toHaveCount(0);

  // Navigate to About page via topbar, verify static math SVG, callout, and cross-ref to book theorem.
  await page.locator('.tx-topbar a[href="about/index.html"]').click();
  await expect(page).toHaveURL(`${base}/about/index.html`);
  await expect(page.locator('span.tx-math[data-prerendered="true"] > svg')).toHaveCount(1);
  await expect(page.locator('aside.tx-callout.tx-callout-tip')).toHaveCount(1);
  await page.locator('a.tx-ref[data-target="algebra::thm-core"]').click();
  await expect(page).toHaveURL(`${base}/books/algebra/chapters/ch-1.html#thm-core`);
  await expect(page.locator('.tx-chapter-toc')).toHaveCount(0);
  await expect(page.locator('.tx-chapter-tags a')).toHaveCount(2);

  // Clicking a chapter tag jumps directly to the unified site tags page.
  await page.locator('.tx-chapter-tags a', { hasText: '谱定理' }).click();
  await expect(page).toHaveURL(new RegExp(`^${base.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}/tags/index\\.html#tag-`));
  await expect(page.locator('.tx-tag-cloud a')).toHaveCount(4);
  await expect(page.locator('.tx-tag-section a[href="../books/algebra/index.html"]').first()).toBeVisible();
  await expect(page.locator('.tx-tag-section a[href="../books/algebra/chapters/ch-1.html"]').first()).toBeVisible();

  // Navigate to Bookshelf, Blog stream, Archives, and unified Tags pages.
  await page.goto(`${base}/books/index.html`);
  await expect(page.locator('.tx-books .tx-entry')).toContainText('代数讲义');
  await expect(page.locator('.tx-books .tx-tags a')).toHaveCount(2);

  await page.goto(`${base}/blog/index.html`);
  await expect(page.locator('.tx-blog-feed .tx-post-card')).toHaveCount(2);
  await expect(page.locator('.tx-blog-feed .tx-post-card').first()).toContainText('2026-04-01');
  await expect(page.locator('.tx-blog-feed .tx-post-card').first().locator('.tx-reading-stats')).toBeVisible();

  await page.locator('.tx-topbar a[href="archives/index.html"]').click();
  await expect(page).toHaveURL(`${base}/blog/archives/index.html`);
  await expect(page.locator('.tx-archive-year')).toHaveText(['2026', '2025']);

  await page.locator('.tx-topbar a[href="../../tags/index.html"]').click();
  await expect(page).toHaveURL(`${base}/tags/index.html`);
  await page.locator('.tx-tag-section a[href="../articles/a/index.html"]').first().click();
  await expect(page).toHaveURL(`${base}/articles/a/index.html`);
  await expect(page.locator('.tx-updated')).toContainText('2026-04-01');
  await expect(page.locator('.tx-reading-stats')).toBeVisible();

  expect(errors).toEqual([]);
  expect(external).toEqual([]);
});
