import { test, expect } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';

const root = process.cwd();
const relativeProject = `target/m28/browser-${process.pid}`;
const project = path.join(root, relativeProject);
const base = `http://127.0.0.1:18765/${relativeProject}/dist/html`;
test.beforeAll(async () => {
  await fs.mkdir(project, { recursive: true });
  await fs.cp(path.join(root, 'tests/m28/fixture'), project, { recursive: true, filter: src => !['dist', '.texel'].includes(path.basename(src)) });
  const bin = process.env.TEXEL_BIN || path.join(root, 'target/debug', process.platform === 'win32' ? 'texel.exe' : 'texel');
  execFileSync(bin, ['build', '--project', project]);
});

test.afterAll(async () => { await fs.rm(project, { recursive: true, force: true }); });

test('M28 graph interaction benchmark: 300 nodes', async ({ page }, testInfo) => {
  await page.goto(`${base}/graph.html?focus=hub`);
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  const result = await page.evaluate(async () => {
    const samples = [];
    let previous = performance.now();
    for (let i = 0; i < 90; i++) {
      await new Promise(requestAnimationFrame);
      const now = performance.now();
      samples.push(now - previous);
      previous = now;
      window.texelGraph.zoomBy(i % 2 ? 1 / 1.01 : 1.01);
    }
    samples.sort((a, b) => a - b);
    return { renderer: 'native', p95: samples[Math.floor(samples.length * .95)], mean: samples.reduce((a, b) => a + b, 0) / samples.length };
  });
  result.cpu = os.cpus()[0].model;
  result.platform = `${os.platform()} ${os.release()}`;
  result.browser = page.context().browser().version();
  await testInfo.attach('interaction-benchmark', { body: JSON.stringify(result, null, 2), contentType: 'application/json' });
  await fs.writeFile(path.join(root, `target/m28-${result.renderer}-benchmark.json`), JSON.stringify(result, null, 2));
  expect(result.p95).toBeLessThan(1000 / 30);
});

test('M28 native graph: capped star, drag, zoom, hover, filters and empty graph', async ({ page }) => {
  const errors = [], external = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.route('**/*', route => {
    if (new URL(route.request().url()).hostname !== '127.0.0.1') {
      external.push(route.request().url());
      return route.abort();
    }
    return route.continue();
  });
  await page.goto(`${base}/graph.html?focus=hub`);
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  await expect(page.locator('#tx-graph-canvas canvas')).toHaveCount(1);
  expect(await page.evaluate(() => typeof window.cytoscape)).toBe('undefined');
  await expect(page.locator('#tx-graph-status')).toHaveAttribute('data-node-count', '300');
  await expect(page.locator('#tx-graph-status')).toHaveAttribute('data-truncated', 'true');
  const canvas = page.locator('#tx-graph-canvas canvas');
  await canvas.scrollIntoViewIfNeeded();
  const box = await canvas.boundingBox();
  const initial = await page.evaluate(() => window.texelGraph.snapshot());
  const hub = initial.nodes.find(n => n.id === 'hub');
  await page.mouse.move(box.x + hub.x, box.y + hub.y);
  await expect.poll(() => page.evaluate(() => window.texelGraph.snapshot().hovered)).toBe('hub');
  await page.mouse.down();
  await page.mouse.move(box.x + hub.x + 35, box.y + hub.y + 25, { steps: 5 });
  await page.mouse.up();
  const moved = await page.evaluate(() => window.texelGraph.snapshot().nodes.find(n => n.id === 'hub'));
  expect(moved.x - hub.x).toBeCloseTo(35, 0);
  expect(moved.y - hub.y).toBeCloseTo(25, 0);
  await canvas.click({ position: { x: moved.x, y: moved.y } });
  await expect(page.locator('#tx-graph-selected-id')).toHaveText('hub');
  await page.locator('#tx-graph-zoom-in').click();
  expect(await page.evaluate(() => window.texelGraph.snapshot().zoom)).toBeGreaterThan(initial.zoom);
  await page.locator('#tx-graph-fit').click();
  const theme = await page.evaluate(() => window.texelGraph.snapshot().color);
  await page.evaluate(() => window.texelTheme.set(window.texelTheme.get() === 'dark' ? 'light' : 'dark'));
  await expect.poll(() => page.evaluate(() => window.texelGraph.snapshot().color)).not.toBe(theme);
  await page.selectOption('#tx-graph-mode', 'global');
  expect(await page.evaluate(() => window.texelGraph.snapshot().clusters.length)).toBe(3);
  await expect(page.locator('#tx-graph-status')).toHaveAttribute('data-node-count', '310');
  await page.locator('#tx-graph-search').fill('不存在的节点');
  await expect(page.locator('#tx-graph-status')).toHaveAttribute('data-node-count', '0');
  expect(await page.evaluate(() => window.texelGraph.snapshot().nodes)).toEqual([]);
  await page.locator('#tx-graph-search').fill('node-303');
  await expect(page.locator('#tx-graph-status')).toHaveAttribute('data-node-count', '1');
  const button = page.locator('.tx-graph-node-btn');
  await button.focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('#tx-graph-selected-id')).toHaveText('node-303');
  await expect(page.locator('#tx-graph-open')).toHaveAttribute('href', 'pages/sec-other.html#node-303');
  expect(errors).toEqual([]);
  expect(external).toEqual([]);
});

test('M28 native graph: pan, anchored wheel zoom, resize, deterministic layout and source navigation', async ({ page }) => {
  const url = `${base}/graph.html?focus=node-303`;
  await page.goto(url);
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  const first = await page.evaluate(() => window.texelGraph.snapshot());
  await page.reload();
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  expect(await page.evaluate(() => window.texelGraph.snapshot().nodes)).toEqual(first.nodes);
  const canvas = page.locator('#tx-graph-canvas canvas');
  await canvas.scrollIntoViewIfNeeded();
  let box = await canvas.boundingBox();
  await page.mouse.move(box.x + 15, box.y + 15);
  await page.mouse.down();
  await page.mouse.move(box.x + 65, box.y + 45, { steps: 5 });
  await page.mouse.up();
  const panned = await page.evaluate(() => window.texelGraph.snapshot().nodes[0]);
  expect(panned.x - first.nodes[0].x).toBeCloseTo(50, 0);
  expect(panned.y - first.nodes[0].y).toBeCloseTo(30, 0);
  await page.mouse.move(box.x + panned.x, box.y + panned.y);
  await page.mouse.wheel(0, -120);
  await expect.poll(() => page.evaluate(() => window.texelGraph.snapshot().zoom)).toBeGreaterThan(first.zoom);
  const zoomed = await page.evaluate(() => window.texelGraph.snapshot().nodes[0]);
  expect(zoomed.x).toBeCloseTo(panned.x, 0);
  expect(zoomed.y).toBeCloseTo(panned.y, 0);
  await page.setViewportSize({ width: 375, height: 800 });
  await page.locator('#tx-graph-fit').click();
  await canvas.scrollIntoViewIfNeeded();
  box = await canvas.boundingBox();
  const fitted = await page.evaluate(() => window.texelGraph.snapshot().nodes[0]);
  expect(fitted.x).toBeGreaterThan(0);
  expect(fitted.x).toBeLessThan(box.width);
  expect(fitted.y).toBeGreaterThan(0);
  expect(fitted.y).toBeLessThan(box.height);
  await canvas.dblclick({ position: { x: fitted.x, y: fitted.y } });
  await page.waitForURL(/pages\/sec-other.html#node-303$/);
});

test('M28 native graph: isolated-node hover fades unrelated painted nodes', async ({ page }, testInfo) => {
  await page.goto(`${base}/graph.html?focus=hub`);
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  await page.selectOption('#tx-graph-mode', 'global');
  const canvas = page.locator('#tx-graph-canvas canvas');
  await canvas.scrollIntoViewIfNeeded();
  const box = await canvas.boundingBox();
  const before = await page.evaluate(() => {
    const c = document.querySelector('#tx-graph-canvas canvas');
    const node = window.texelGraph.snapshot().nodes.find(n => n.id === 'hub');
    const dpr = c.width / c.clientWidth;
    return Array.from(c.getContext('2d').getImageData(Math.round(node.x * dpr), Math.round(node.y * dpr), 1, 1).data);
  });
  const isolated = await page.evaluate(() => window.texelGraph.snapshot().nodes.find(n => n.id === 'node-303'));
  await page.mouse.move(box.x + isolated.x, box.y + isolated.y);
  await expect.poll(() => page.evaluate(() => window.texelGraph.snapshot().hovered)).toBe('node-303');
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  const after = await page.evaluate(() => {
    const c = document.querySelector('#tx-graph-canvas canvas');
    const node = window.texelGraph.snapshot().nodes.find(n => n.id === 'hub');
    const dpr = c.width / c.clientWidth;
    return Array.from(c.getContext('2d').getImageData(Math.round(node.x * dpr), Math.round(node.y * dpr), 1, 1).data);
  });
  expect(after).not.toEqual(before);
  await testInfo.attach('global-graph', { body: await canvas.screenshot(), contentType: 'image/png' });
  await canvas.screenshot({ path: path.join(root, 'target/m28-global.png') });
});

test('M28 native graph: real touch pinch and cancellation preserve selection', async ({ page }) => {
  await page.goto(`${base}/graph.html?focus=hub`);
  await expect(page.locator('body')).toHaveAttribute('data-graph-ready', 'true');
  const canvas = page.locator('#tx-graph-canvas canvas');
  await canvas.scrollIntoViewIfNeeded();
  const box = await canvas.boundingBox();
  const zoom = await page.evaluate(() => window.texelGraph.snapshot().zoom);
  const client = await page.context().newCDPSession(page);
  const x = box.x + box.width / 2, y = box.y + box.height / 2;
  await client.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: x - 30, y, id: 1 }, { x: x + 30, y, id: 2 }] });
  await client.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: x - 60, y, id: 1 }, { x: x + 60, y, id: 2 }] });
  await client.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  await expect.poll(() => page.evaluate(() => window.texelGraph.snapshot().zoom)).toBeGreaterThan(zoom * 1.5);
  await expect(page.locator('#tx-graph-selected-id')).toHaveText('hub');
  await page.selectOption('#tx-graph-mode', 'global');
  const node = await page.evaluate(() => window.texelGraph.snapshot().nodes.find(n => n.id === 'node-303'));
  await client.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: box.x + node.x, y: box.y + node.y, id: 1 }] });
  await client.send('Input.dispatchTouchEvent', { type: 'touchCancel', touchPoints: [] });
  await expect(page.locator('#tx-graph-selected-id')).toHaveText('hub');
  await client.detach();
});

