import { test, expect } from '@playwright/test';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';

const root = process.cwd();
const bin = process.env.TEXEL_BIN || path.join(root, 'target/debug', process.platform === 'win32' ? 'texel.exe' : 'texel');

const relProject = `target/m31/browser-${process.pid}`;
const project = path.join(root, relProject);
const base = `http://127.0.0.1:18765/${relProject}/dist`;

async function writeCalloutProject(dir) {
  await fs.mkdir(path.join(dir, 'chapters'), { recursive: true });
  await fs.writeFile(
    path.join(dir, 'texel.toml'),
    [
      'schema_version = 2',
      '',
      '[project]',
      'kind = "book"',
      'title = "Callout 验收样例"',
      'language = "zh-CN"',
      '',
      '[math]',
      'renderer = "mathjax"',
      'mode = "static"',
      '',
    ].join('\n'),
  );
  await fs.writeFile(
    path.join(dir, 'book.toml'),
    [
      'schema_version = 2',
      '',
      '[book]',
      'id = "callout-demo"',
      'title = "Callout 验收样例"',
      '',
      '[[parts]]',
      'id = "part-main"',
      'title = "正文"',
      '',
      '[[parts.chapters]]',
      'id = "ch-callout"',
      'title = "提示块"',
      'source = "chapters/ch-callout.md"',
      '',
    ].join('\n'),
  );
  await fs.writeFile(
    path.join(dir, 'chapters', 'ch-callout.md'),
    [
      '# 提示块',
      '',
      '## 双语法与折叠',
      '',
      '::: theorem {#thm-base title="基础定理"}',
      '对任意实数 $x$，有 $x^2 \\ge 0$。',
      ':::',
      '',
      '> [!note]',
      '> 默认标题按文档语言显示，支持公式 $a^2 + b^2 = c^2$ 与引用 @thm-base。',
      '',
      '> [!tip]+ 含公式标题 $e^{i\\pi}+1=0$',
      '> 默认展开的可折叠提示。',
      '>',
      '> > [!warning]- 嵌套收起警告',
      '> > 嵌套在内部的默认折叠警告。',
      '',
      '> \\[!note] 转义后保持普通引用块',
      '',
      ':::: callout {#cal-check type="important" title="容器写法" fold="closed"}',
      '容器写法可嵌套 Texel 自定义块：',
      '',
      '::: definition {#def-inner title="内部定义"}',
      '位于 Callout 内部的定义仍照常编号。',
      ':::',
      '::::',
      '',
      '参见 @ref(cal-check) 与 @def-inner。',
      '',
    ].join('\n'),
  );
}

test.beforeAll(async () => {
  await writeCalloutProject(project);
  execFileSync(bin, ['build', '--project', project, '--output', 'dist']);
});

test.afterAll(async () => {
  await fs.rm(project, { recursive: true, force: true });
});

test('M31 callout: dual syntax, folding, keyboard toggle, dark theme, math, and refs', async ({ page }) => {
  const errors = [], external = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.route('**/*', route => {
    if (new URL(route.request().url()).hostname !== '127.0.0.1') {
      external.push(route.request().url());
      return route.abort();
    }
    return route.continue();
  });

  await page.goto(`${base}/chapters/ch-callout.html`);

  // Non-collapsible note uses <aside> with localized Chinese default title and prerendered math.
  const note = page.locator('aside.tx-callout.tx-callout-note');
  await expect(note).toHaveCount(1);
  await expect(note.locator('.tx-callout-title-text')).toHaveText('注记');
  await expect(note.locator('span.tx-math[data-prerendered="true"] > svg')).toHaveCount(1);
  await expect(note.locator('a[href="#thm-base"]')).toHaveCount(1);

  // Expanded tip uses <details open> with prerendered inline math in title and nested collapsed warning.
  const tip = page.locator('details.tx-callout.tx-callout-tip');
  await expect(tip).toHaveCount(1);
  await expect(tip).toHaveAttribute('open', '');
  await expect(tip.locator('> summary > .tx-callout-title-text')).toContainText('含公式标题');
  await expect(tip.locator('> summary span.tx-math[data-prerendered="true"] > svg')).toHaveCount(1);

  const nestedWarning = tip.locator('details.tx-callout.tx-callout-warning');
  await expect(nestedWarning).toHaveCount(1);
  expect(await nestedWarning.evaluate(el => el.open)).toBe(false);

  // Keyboard toggle on <summary> opens the nested warning.
  const nestedSummary = nestedWarning.locator('> summary');
  await nestedSummary.focus();
  await page.keyboard.press('Enter');
  expect(await nestedWarning.evaluate(el => el.open)).toBe(true);

  // Escaped > \[!note] stays an ordinary blockquote, not a callout.
  const quote = page.locator('blockquote');
  await expect(quote).toHaveCount(1);
  await expect(quote).toContainText('[!note]');

  // Container ::: callout renders as collapsed <details> with id and nested numbered definition.
  const container = page.locator('details#cal-check.tx-callout.tx-callout-important');
  await expect(container).toHaveCount(1);
  expect(await container.evaluate(el => el.open)).toBe(false);
  await container.locator('> summary').click();
  expect(await container.evaluate(el => el.open)).toBe(true);
  await expect(container.locator('#def-inner')).toBeVisible();

  // Reference to callout id works.
  await expect(page.locator('a[href="#cal-check"]')).toContainText('容器写法');

  // Light and dark themes apply distinct callout border/background colors.
  const lightBorder = await note.evaluate(el => getComputedStyle(el).borderLeftColor);
  await page.evaluate(() => window.texelTheme.set('dark'));
  const darkBorder = await note.evaluate(el => getComputedStyle(el).borderLeftColor);
  expect(darkBorder).not.toBe(lightBorder);

  expect(errors).toEqual([]);
  expect(external).toEqual([]);
});

test('M31 callout: unknown type, missing type, and invalid fold fail with E0103', async () => {
  const cases = [
    '# 提示块\n\n## 错误类型\n\n> [!unknown-kind] 标题\n> 正文。\n',
    '# 提示块\n\n## 缺少类型\n\n::: callout {title="无类型"}\n正文。\n:::\n',
    '# 提示块\n\n## 容器未知类型\n\n::: callout {type="todo"}\n正文。\n:::\n',
    '# 提示块\n\n## 非法折叠\n\n::: callout {type="note" fold="maybe"}\n正文。\n:::\n',
  ];
  const badDir = path.join(root, `target/m31/bad-${process.pid}`);
  try {
    await writeCalloutProject(badDir);
    for (const content of cases) {
      await fs.writeFile(path.join(badDir, 'chapters', 'ch-callout.md'), content);
      const res = spawnSync(bin, ['check', '--project', badDir], { encoding: 'utf8' });
      expect(res.status).not.toBe(0);
      expect(res.stderr).toContain('E0103');
    }
  } finally {
    await fs.rm(badDir, { recursive: true, force: true });
  }
});
