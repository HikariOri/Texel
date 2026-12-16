import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';

const root = process.cwd();
const bin = process.env.TEXEL_BIN || path.join(root, 'target/debug', process.platform === 'win32' ? 'texel.exe' : 'texel');

const relProject = `target/m33/browser-${process.pid}`;
const project = path.join(root, relProject);
const base = `http://127.0.0.1:18765/${relProject}/dist/html`;

test.describe('M33 table styles (three-line vs normal)', () => {
  test.beforeAll(async () => {
    await fs.rm(project, { recursive: true, force: true });
    await fs.mkdir(path.join(project, 'chapters'), { recursive: true });

    await fs.writeFile(
      path.join(project, 'texel.toml'),
      [
        'schema_version = 2',
        '[project]',
        'kind = "book"',
        'title = "表格样式验收"',
        'language = "zh-CN"',
        '[math]',
        'renderer = "mathjax"',
        'mode = "static"',
        '[table]',
        'style = "normal"',
        '',
      ].join('\n'),
    );

    await fs.writeFile(
      path.join(project, 'book.toml'),
      [
        'schema_version = 2',
        '[book]',
        'id = "tables"',
        'title = "表格样式验收"',
        '[[chapters]]',
        'id = "ch-styles"',
        'title = "表格对比"',
        'source = "chapters/styles.md"',
        '',
      ].join('\n'),
    );

    await fs.writeFile(
      path.join(project, 'chapters/styles.md'),
      [
        '# 表格对比',
        '',
        '## 默认继承普通表 {#sec-compare}',
        '',
        '::: table {#tbl-global-normal caption="全局普通表"}',
        '| 算法 | 时间复杂度 | 备注 |',
        '|:---|:---:|---:|',
        '| 朴素 | $O(N^2)$ | 基准 |',
        '| Barnes-Hut | $O(N \\log N)$ | 推荐 |',
        ':::',
        '',
        '::: table {#tbl-local-three caption="单表覆写为三线表" style="three-line"}',
        '| 函数 | 导数 |',
        '|---|---|',
        '| $x^2$ | $2x$ |',
        '| $\\sin x$ | $\\cos x$ |',
        ':::',
        '',
        '参见 @tbl-global-normal 与 @tbl-local-three。',
        '',
      ].join('\n'),
    );

    execFileSync(bin, ['build', '--project', project], { stdio: 'inherit' });
  });

  test.afterAll(async () => {
    await fs.rm(project, { recursive: true, force: true });
  });

  test('renders full grid borders for normal tables and booktabs rules for three-line tables in light and dark themes', async ({ page }) => {
    await page.goto(`${base}/chapters/ch-styles.html`);
    await page.waitForLoadState('networkidle');

    const normalTable = page.locator('#tbl-global-normal');
    const threeLineTable = page.locator('#tbl-local-three');

    await expect(normalTable).toHaveAttribute('data-table-style', 'normal');
    await expect(threeLineTable).toHaveAttribute('data-table-style', 'three-line');

    // Light mode checks
    const lightNormal = await normalTable.evaluate((tbl) => {
      const th = tbl.querySelector('thead th');
      const td = tbl.querySelector('tbody td');
      const ts = getComputedStyle(tbl);
      const ths = getComputedStyle(th);
      const tds = getComputedStyle(td);
      return {
        tableTop: ts.borderTopStyle,
        tdLeft: tds.borderLeftStyle,
        tdRight: tds.borderRightStyle,
        tdBottom: tds.borderBottomStyle,
        thBg: ths.backgroundColor,
        tdBg: tds.backgroundColor,
      };
    });
    expect(lightNormal.tableTop).toBe('solid');
    expect(lightNormal.tdLeft).toBe('solid');
    expect(lightNormal.tdRight).toBe('solid');
    expect(lightNormal.tdBottom).toBe('solid');
    expect(lightNormal.thBg).not.toBe('rgba(0, 0, 0, 0)');
    expect(lightNormal.thBg).not.toBe(lightNormal.tdBg);

    const lightThree = await threeLineTable.evaluate((tbl) => {
      const td = tbl.querySelector('tbody td');
      const ts = getComputedStyle(tbl);
      const tds = getComputedStyle(td);
      return {
        tableTopWidth: parseFloat(ts.borderTopWidth),
        tableBottomWidth: parseFloat(ts.borderBottomWidth),
        tdLeft: tds.borderLeftStyle,
        tdRight: tds.borderRightStyle,
      };
    });
    expect(lightThree.tableTopWidth).toBeGreaterThanOrEqual(2);
    expect(lightThree.tableBottomWidth).toBeGreaterThanOrEqual(2);
    expect(lightThree.tdLeft).toBe('none');
    expect(lightThree.tdRight).toBe('none');

    // Switch to dark mode and verify normal table header stays visibly distinct
    await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
    const darkNormal = await normalTable.evaluate((tbl) => {
      const th = tbl.querySelector('thead th');
      const td = tbl.querySelector('tbody td');
      const ths = getComputedStyle(th);
      const tds = getComputedStyle(td);
      return {
        tdLeft: tds.borderLeftStyle,
        thBg: ths.backgroundColor,
        tdBg: tds.backgroundColor,
      };
    });
    expect(darkNormal.tdLeft).toBe('solid');
    expect(darkNormal.thBg).not.toBe(lightNormal.thBg);
    expect(darkNormal.thBg).not.toBe(darkNormal.tdBg);
  });
});
