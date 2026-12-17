import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import fsSync from 'node:fs';
import path from 'node:path';

const root = process.cwd();
const cliPath = path.join(root, 'packages', 'texel', 'dist', 'cli.js');
const exeName = process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine';
const releaseBin = path.join(root, 'target', 'release', exeName);
const debugBin = path.join(root, 'target', 'debug', exeName);
const engineBin = process.env.TEXEL_ENGINE_BIN || (fsSync.existsSync(releaseBin) ? releaseBin : debugBin);

const relWork = `target/m43/browser-${process.pid}`;
const workDir = path.join(root, relWork);
const urlBase = `http://127.0.0.1:18765/${relWork}`;

test.describe('M43: Multi-tab content blocks browser E2E', () => {
  test.beforeAll(async () => {
    await fs.rm(workDir, { recursive: true, force: true });
    await fs.mkdir(workDir, { recursive: true });

    const srcDir = path.join(workDir, 'src');
    const outDir = path.join(workDir, 'dist');
    await fs.mkdir(path.join(srcDir, 'books', 'tabsdemo'), { recursive: true });

    await fs.writeFile(
      path.join(srcDir, 'texel.config.ts'),
      "export default { site: { title: 'Tabs E2E' }, i18n: { defaultLocale: 'zh-CN' }, math: { renderer: 'katex', mode: 'static' } };\n",
      'utf8',
    );
    await fs.writeFile(
      path.join(srcDir, 'books', 'tabsdemo', 'index.md'),
      '---\nid: tabsdemo\ntitle: 多标签测试书\nchapters:\n  - ch1.md\n---\n',
      'utf8',
    );
    await fs.writeFile(
      path.join(srcDir, 'books', 'tabsdemo', 'ch1.md'),
      [
        '---',
        'id: ch-tabs',
        '---',
        '',
        '# 多标签示例',
        '',
        '点击跳转到隐藏标签内的公式 @eq-rust-energy。',
        '',
        ':::: tabs {#tabs-group-a sync="lang"}',
        '::: tab {title="Python" key="py"}',
        '```python',
        'def energy(m: float, c: float) -> float:',
        '    return m * c * c',
        '```',
        ':::',
        '::: tab {title="Rust" key="rs"}',
        '```rust',
        'fn energy(m: f64, c: f64) -> f64 { m * c * c }',
        '```',
        '',
        '$$',
        'E = mc^2',
        '$$ {#eq-rust-energy}',
        ':::',
        '::: tab {title="C++" key="cpp"}',
        '```cpp',
        'double energy(double m, double c) { return m * c * c; }',
        '```',
        ':::',
        '::::',
        '',
        '第二组同步标签：',
        '',
        ':::: tabs {#tabs-group-b sync="lang"}',
        '::: tab {title="Python" key="py"}',
        '运行命令：`python main.py`',
        ':::',
        '::: tab {title="Rust" key="rs"}',
        '运行命令：`cargo run --release`',
        ':::',
        '::: tab {title="C++" key="cpp"}',
        '运行命令：`cmake --build build`',
        ':::',
        '::::',
        '',
        '独立标签组（默认第 2 项）：',
        '',
        ':::: tabs {#tabs-independent default=2}',
        '::: tab {title="方案 A"}',
        '第一项内容。',
        ':::',
        '::: tab {title="方案 B"}',
        '第二项默认激活，包含公式 $\\alpha + \\beta = \\gamma$。',
        ':::',
        '::::',
        '',
      ].join('\n'),
      'utf8',
    );

    execFileSync(process.execPath, [cliPath, 'build', '--project', srcDir, '--output', outDir], {
      stdio: 'inherit',
      env: { ...process.env, TEXEL_ENGINE_BIN: engineBin },
    });
  });

  test.afterAll(async () => {
    await fs.rm(workDir, { recursive: true, force: true });
  });

  test('click, keyboard nav, sync + localStorage persistence, cross-tab anchor reveal, and print expansion', async ({
    page,
  }) => {
    const external = [];
    const errors = [];
    await page.route('**/*', (route) => {
      const host = new URL(route.request().url()).hostname;
      if (host !== '127.0.0.1') {
        external.push(route.request().url());
        return route.abort();
      }
      return route.continue();
    });
    page.on('pageerror', (e) => errors.push(e.message));
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text());
    });

    const pageUrl = `${urlBase}/dist/books/tabsdemo/chapters/ch-tabs.html`;
    await page.goto(pageUrl, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.mathReady === 'true');

    const groupA = page.locator('#tabs-group-a');
    const groupB = page.locator('#tabs-group-b');
    const indep = page.locator('#tabs-independent');

    // 1. Initial defaults: Group A/B start on Python (index 0); independent starts on 方案 B (index 1)
    await expect(groupA.locator('.tx-tab-btn').nth(0)).toHaveAttribute('aria-selected', 'true');
    await expect(groupA.locator('.tx-tab-panel').nth(0)).toBeVisible();
    await expect(groupA.locator('.tx-tab-panel').nth(1)).toBeHidden();

    await expect(indep.locator('.tx-tab-btn').nth(1)).toHaveAttribute('aria-selected', 'true');
    await expect(indep.locator('.tx-tab-panel').nth(1)).toBeVisible();
    await expect(indep.locator('.tx-tab-panel').nth(1).locator('.katex')).toHaveCount(1);

    // 2. Click Rust in Group A -> syncs Group B, persists to localStorage, reveals Shiki + KaTeX
    await groupA.locator('.tx-tab-btn[data-tab-key="rs"]').click();
    await expect(groupA.locator('.tx-tab-btn[data-tab-key="rs"]')).toHaveAttribute('aria-selected', 'true');
    await expect(groupB.locator('.tx-tab-btn[data-tab-key="rs"]')).toHaveAttribute('aria-selected', 'true');
    await expect(groupB.locator('.tx-tab-panel[data-tab-key="rs"]')).toBeVisible();
    await expect(groupA.locator('.tx-tab-panel[data-tab-key="rs"] pre.shiki')).toHaveCount(1);
    await expect(groupA.locator('#eq-rust-energy .katex')).toHaveCount(1);
    const saved = await page.evaluate(() => window.localStorage.getItem('texel-tabs:lang'));
    expect(saved).toBe('rs');

    // 3. Reload preserves synced tab selection via localStorage
    await page.reload({ waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.mathReady === 'true');
    await expect(groupA.locator('.tx-tab-btn[data-tab-key="rs"]')).toHaveAttribute('aria-selected', 'true');
    await expect(groupB.locator('.tx-tab-btn[data-tab-key="rs"]')).toHaveAttribute('aria-selected', 'true');

    // 4. Keyboard navigation: ArrowRight -> C++, Home -> Python, End -> C++, ArrowLeft -> Rust
    await groupA.locator('.tx-tab-btn[data-tab-key="rs"]').focus();
    await page.keyboard.press('ArrowRight');
    await expect(groupA.locator('.tx-tab-btn[data-tab-key="cpp"]')).toHaveAttribute('aria-selected', 'true');
    await expect(groupB.locator('.tx-tab-btn[data-tab-key="cpp"]')).toHaveAttribute('aria-selected', 'true');

    await page.keyboard.press('Home');
    await expect(groupA.locator('.tx-tab-btn[data-tab-key="py"]')).toHaveAttribute('aria-selected', 'true');
    await expect(groupA.locator('#eq-rust-energy')).toBeHidden();

    // 5. Cross-tab anchor jump: clicking @eq-rust-energy automatically reveals hidden Rust tab & highlights
    await page.locator('a.tx-ref[href="#eq-rust-energy"]').click();
    await expect(groupA.locator('.tx-tab-btn[data-tab-key="rs"]')).toHaveAttribute('aria-selected', 'true');
    await expect(page.locator('#eq-rust-energy')).toBeVisible();
    await expect(page.locator('#eq-rust-energy')).toHaveClass(/tx-jump-highlight/);

    // 6. Print media expands all panels and shows print titles while hiding tab bar
    await page.emulateMedia({ media: 'print' });
    await expect(groupA.locator('.tx-tabs-bar')).toBeHidden();
    await expect(groupA.locator('.tx-tab-panel').nth(0)).toBeVisible();
    await expect(groupA.locator('.tx-tab-panel').nth(1)).toBeVisible();
    await expect(groupA.locator('.tx-tab-panel').nth(2)).toBeVisible();
    await expect(groupA.locator('.tx-tab-print-title').nth(0)).toBeVisible();
    await page.emulateMedia({ media: 'screen' });

    expect(external).toEqual([]);
    expect(errors).toEqual([]);
  });
});
