import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';

const root = process.cwd();
const bin = process.env.TEXEL_BIN || path.join(root, 'target/debug', process.platform === 'win32' ? 'texel.exe' : 'texel');

const smallRel = `target/m30/small-${process.pid}`;
const smallProject = path.join(root, smallRel);
const smallBase = `http://127.0.0.1:18765/${smallRel}/dist/html`;

const largeRel = `target/m30/large-${process.pid}`;
const largeProject = path.join(root, largeRel);
const largeBase = `http://127.0.0.1:18765/${largeRel}/dist`;

async function generateLargeBook(dir) {
  await fs.mkdir(path.join(dir, 'chapters'), { recursive: true });
  await fs.writeFile(
    path.join(dir, 'texel.toml'),
    [
      'schema_version = 2',
      '',
      '[project]',
      'kind = "book"',
      'title = "大规模图谱基准"',
      'language = "zh-CN"',
      '',
    ].join('\n'),
  );
  await fs.writeFile(
    path.join(dir, 'book.toml'),
    [
      'schema_version = 2',
      '',
      '[book]',
      'id = "large-graph"',
      'title = "大规模图谱基准"',
      '',
      '[[parts]]',
      'id = "part-scale"',
      'title = "大规模图谱"',
      '',
      '[[parts.chapters]]',
      'id = "ch-a"',
      'title = "第一章"',
      'source = "chapters/ch-a.md"',
      '',
      '[[parts.chapters]]',
      'id = "ch-b"',
      'title = "第二章"',
      'source = "chapters/ch-b.md"',
      '',
      '[[parts.chapters]]',
      'id = "ch-c"',
      'title = "第三章"',
      'source = "chapters/ch-c.md"',
      '',
    ].join('\n'),
  );
  const chapters = [
    { file: 'ch-a.md', title: '第一章', start: 0, count: 350 },
    { file: 'ch-b.md', title: '第二章', start: 350, count: 350 },
    { file: 'ch-c.md', title: '第三章', start: 700, count: 350 },
  ];
  for (const ch of chapters) {
    const lines = [`# ${ch.title}`, '', '## 节点集', ''];
    for (let k = 0; k < ch.count; k++) {
      const idx = ch.start + k;
      const id = `n-${String(idx).padStart(4, '0')}`;
      const kind = k % 5 === 0 ? 'definition' : 'theorem';
      const deps = [];
      if (k > 0) deps.push(`n-${String(idx - 1).padStart(4, '0')}`);
      if (k >= 10) deps.push(`n-${String(idx - 10).padStart(4, '0')}`);
      if (idx >= 350 && k % 25 === 0) deps.push(`n-${String(idx - 350).padStart(4, '0')}`);
      const depAttr = deps.length ? ` depends-on="${deps.join(',')}"` : '';
      lines.push(`::: ${kind} {#${id} title="节点 ${idx}"${depAttr}}`, `内容 ${idx}。`, ':::', '');
    }
    await fs.writeFile(path.join(dir, 'chapters', ch.file), lines.join('\n'));
  }
}

test.beforeAll(async () => {
  await fs.mkdir(smallProject, { recursive: true });
  await fs.cp(path.join(root, 'tests/m28/fixture'), smallProject, {
    recursive: true,
    filter: src => !['dist', '.texel'].includes(path.basename(src)),
  });
  execFileSync(bin, ['build', '--project', smallProject]);

  await generateLargeBook(largeProject);
  execFileSync(bin, ['build', '--project', largeProject, '--output', 'dist']);
});

test.afterAll(async () => {
  await fs.rm(smallProject, { recursive: true, force: true });
  await fs.rm(largeProject, { recursive: true, force: true });
});

test('M30 live physics: dragging a node pulls connected neighbors and settles to rest', async ({ page }) => {
  await page.goto(`${smallBase}/graph.html?focus=node-1`);
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  await page.selectOption('#tx-graph-depth', '1');
  await expect(page.locator('#tx-graph-status')).toHaveAttribute('data-node-count', /\d+/);

  const canvas = page.locator('#tx-graph-canvas canvas');
  await canvas.scrollIntoViewIfNeeded();
  const box = await canvas.boundingBox();
  const before = await page.evaluate(() => window.texelGraph.snapshot());
  expect(before.simulating).toBe(false);

  const dragged = before.nodes.find(n => n.id === 'node-1');
  const neighborEdge = before.edges.find(e => (e.from === 'node-1' || e.to === 'node-1') && e.from !== e.to);
  expect(neighborEdge).toBeTruthy();
  const neighborId = neighborEdge.from === 'node-1' ? neighborEdge.to : neighborEdge.from;
  const neighborBefore = before.nodes.find(n => n.id === neighborId);

  await page.mouse.move(box.x + dragged.x, box.y + dragged.y);
  await page.mouse.down();
  // Drag smoothly over several frames so the live spring physics pull connected neighbors.
  for (let s = 1; s <= 12; s++) {
    await page.mouse.move(box.x + dragged.x + s * 8, box.y + dragged.y + s * 5);
    await page.evaluate(() => new Promise(requestAnimationFrame));
  }
  const during = await page.evaluate(() => window.texelGraph.snapshot());
  expect(during.simulating).toBe(true);
  await page.mouse.up();

  // Wait for damped physics to settle cleanly back to idle.
  await expect.poll(() => page.evaluate(() => window.texelGraph.snapshot().simulating), { timeout: 10000 }).toBe(false);

  const after = await page.evaluate(() => window.texelGraph.snapshot());
  const draggedAfter = after.nodes.find(n => n.id === 'node-1');
  const neighborAfter = after.nodes.find(n => n.id === neighborId);

  // Dragged node stays where user released it; connected neighbor was pulled toward it.
  expect(draggedAfter.x - dragged.x).toBeCloseTo(96, 0);
  expect(draggedAfter.y - dragged.y).toBeCloseTo(60, 0);
  const neighborShift = Math.hypot(neighborAfter.x - neighborBefore.x, neighborAfter.y - neighborBefore.y);
  expect(neighborShift).toBeGreaterThan(2);
});

test('M30 controls: force sliders, arrow toggle, and reset restore deterministic layout', async ({ page }) => {
  await page.goto(`${smallBase}/graph.html?focus=node-1`);
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  const loadedInitial = await page.evaluate(() => window.texelGraph.snapshot());

  const settings = page.locator('#tx-graph-settings');
  await expect(settings).toBeVisible();
  await settings.locator('summary').click();

  // Verify reset restores exact initial load coordinates on the default view.
  await page.locator('#tx-graph-repel').fill('2.0');
  await page.locator('#tx-graph-repel').dispatchEvent('input');
  await page.locator('#tx-graph-reset').click();
  const afterDefaultReset = await page.evaluate(() => window.texelGraph.snapshot());
  expect(afterDefaultReset.nodes).toEqual(loadedInitial.nodes);

  // Switch to a compact depth-1 neighborhood and verify force tuning expands the layout and reset restores it.
  await page.selectOption('#tx-graph-depth', '1');
  await page.locator('#tx-graph-reset').click();
  const initial = await page.evaluate(() => window.texelGraph.snapshot());

  await page.locator('#tx-graph-repel').fill('2.4');
  await page.locator('#tx-graph-repel').dispatchEvent('input');
  await page.locator('#tx-graph-distance').fill('200');
  await page.locator('#tx-graph-distance').dispatchEvent('input');

  await expect.poll(() => page.evaluate(() => window.texelGraph.snapshot().simulating), { timeout: 10000 }).toBe(false);
  const tuned = await page.evaluate(() => window.texelGraph.snapshot());
  expect(tuned.forces.repel).toBeCloseTo(2.4, 1);
  expect(tuned.forces.distance).toBe(200);

  const spanOf = nodes => {
    const xs = nodes.map(n => n.x), ys = nodes.map(n => n.y);
    return Math.hypot(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys));
  };
  expect(spanOf(tuned.nodes)).toBeGreaterThan(spanOf(initial.nodes) * 1.1);

  await page.locator('#tx-graph-arrows').uncheck();
  expect(await page.evaluate(() => window.texelGraph.snapshot().showArrows)).toBe(false);

  await page.locator('#tx-graph-reset').click();
  await expect.poll(() => page.evaluate(() => window.texelGraph.snapshot().simulating), { timeout: 10000 }).toBe(false);
  const resetSnap = await page.evaluate(() => window.texelGraph.snapshot());
  expect(resetSnap.forces.repel).toBeCloseTo(1.0, 1);
  expect(resetSnap.forces.distance).toBe(100);
  expect(resetSnap.showArrows).toBe(true);
  expect(resetSnap.nodes).toEqual(initial.nodes);
});

test('M30 large global graph: 1050+ nodes compile, render smoothly, and pass zoom benchmark', async ({ page }, testInfo) => {
  const errors = [], external = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.route('**/*', route => {
    if (new URL(route.request().url()).hostname !== '127.0.0.1') {
      external.push(route.request().url());
      return route.abort();
    }
    return route.continue();
  });

  await page.goto(`${largeBase}/graph.html`);
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  const layoutStart = Date.now();
  await page.selectOption('#tx-graph-mode', 'global');
  await expect(page.locator('#tx-graph-status')).toHaveAttribute('data-node-count', /^(10[5-9]\d|1[1-9]\d\d)$/);
  const layoutMs = Date.now() - layoutStart;

  const snap = await page.evaluate(() => window.texelGraph.snapshot());
  expect(snap.nodes.length).toBeGreaterThanOrEqual(1050);
  expect(snap.clusters.length).toBeGreaterThanOrEqual(4);

  const result = await page.evaluate(async () => {
    const samples = [];
    let previous = performance.now();
    for (let i = 0; i < 90; i++) {
      await new Promise(requestAnimationFrame);
      const now = performance.now();
      samples.push(now - previous);
      previous = now;
      window.texelGraph.zoomBy(i % 2 ? 1 / 1.015 : 1.015);
    }
    samples.sort((a, b) => a - b);
    return {
      nodes: window.texelGraph.snapshot().nodes.length,
      p95: samples[Math.floor(samples.length * 0.95)],
      mean: samples.reduce((a, b) => a + b, 0) / samples.length,
    };
  });
  result.layoutMs = layoutMs;
  result.cpu = os.cpus()[0].model;
  result.platform = `${os.platform()} ${os.release()}`;
  result.browser = page.context().browser().version();
  await testInfo.attach('large-graph-benchmark', { body: JSON.stringify(result, null, 2), contentType: 'application/json' });
  await fs.writeFile(path.join(root, 'target/m30-large-benchmark.json'), JSON.stringify(result, null, 2));

  expect(result.p95).toBeLessThan(1000 / 30);
  expect(errors).toEqual([]);
  expect(external).toEqual([]);
});
