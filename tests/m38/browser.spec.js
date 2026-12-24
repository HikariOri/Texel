import { test, expect } from '@playwright/test';
import { execFileSync, spawn } from 'node:child_process';
import fs from 'node:fs/promises';
import fsSync from 'node:fs';
import net from 'node:net';
import path from 'node:path';

const root = process.cwd();
const createCli = path.join(root, 'packages', 'create-texel', 'dist', 'cli.js');
const texelCli = path.join(root, 'packages', 'texel', 'dist', 'cli.js');
const exeName = process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine';
const releaseBin = path.join(root, 'target', 'release', exeName);
const debugBin = path.join(root, 'target', 'debug', exeName);
const engineBin = process.env.TEXEL_ENGINE_BIN || (fsSync.existsSync(releaseBin) ? releaseBin : debugBin);

function getFreePort() {
  return new Promise((resolve, reject) => {
    const srv = net.createServer();
    srv.once('error', reject);
    srv.listen(0, '127.0.0.1', () => {
      const addr = srv.address();
      const port = typeof addr === 'object' && addr ? addr.port : 0;
      srv.close(() => resolve(port));
    });
  });
}

function waitForStdoutMatch(child, regex, timeoutMs = 15000) {
  return new Promise((resolve, reject) => {
    let buf = '';
    const timer = setTimeout(() => {
      reject(new Error(`Timed out waiting for ${regex}; output:\n${buf}`));
    }, timeoutMs);
    const onData = (chunk) => {
      buf += chunk.toString('utf8');
      if (regex.test(buf)) {
        clearTimeout(timer);
        child.stdout?.off('data', onData);
        child.stderr?.off('data', onData);
        resolve(buf);
      }
    };
    child.stdout?.on('data', onData);
    child.stderr?.on('data', onData);
    child.once('exit', (code) => {
      clearTimeout(timer);
      reject(new Error(`Process exited early with code ${code}; output:\n${buf}`));
    });
  });
}

test.describe('M38: create-texel + texel dev live-reload & error overlay + texel preview Range', () => {
  const workDir = path.join(root, `target/m38/browser-${process.pid}`);
  const projectDir = path.join(workDir, 'my-site');
  const themePath = path.join(projectDir, 'theme', 'reader.ts');
  let devProc = null;
  let devUrl = '';

  test.beforeAll(async () => {
    await fs.rm(workDir, { recursive: true, force: true });
    await fs.mkdir(workDir, { recursive: true });

    // 1. Scaffold fresh project via `create-texel`
    execFileSync(process.execPath, [createCli, projectDir], { encoding: 'utf8' });
    const configPath = path.join(projectDir, 'texel.config.ts');
    const config = await fs.readFile(configPath, 'utf8');
    expect(config).toContain("theme: 'github'");
    await fs.mkdir(path.dirname(themePath));
    const github = "import github from 'texel/themes/github'; export default github.configure(";
    await fs.writeFile(themePath, github + "{});");
    await fs.writeFile(configPath, "import reader from './theme/reader';\n" +
      config.replace("theme: 'github'", "theme: reader"));

    // 2. Launch real `texel dev` CLI process on an ephemeral loopback port
    const port = await getFreePort();
    devUrl = `http://127.0.0.1:${port}`;
    devProc = spawn(
      process.execPath,
      [texelCli, 'dev', '--project', projectDir, '--host', '127.0.0.1', '--port', String(port)],
      {
        stdio: ['ignore', 'pipe', 'pipe'],
        env: { ...process.env, TEXEL_ENGINE_BIN: engineBin },
      },
    );
    await waitForStdoutMatch(devProc, /Texel dev server listening at http:\/\/127\.0\.0\.1:/);
  });

  test.afterAll(async () => {
    if (devProc && !devProc.killed) {
      devProc.kill();
      await new Promise((r) => setTimeout(r, 300));
    }
    await fs.rm(workDir, { recursive: true, force: true });
  });

  test('auto-reloads browser on style-only config edit, displays error overlay on E0105, and recovers cleanly', async ({
    page,
  }) => {
    const externalRequests = [];
    const pageErrors = [];
    await page.route('**/*', (route) => {
      const url = route.request().url();
      const host = new URL(url).hostname;
      if (host !== '127.0.0.1') {
        externalRequests.push(url);
        return route.abort();
      }
      return route.continue();
    });
    page.on('pageerror', (err) => pageErrors.push(err.message));

    const chDir = path.join(projectDir, 'dist', 'books', 'notes', 'chapters');
    const chFile = fsSync.readdirSync(chDir).find((f) => f.endsWith('.html'));
    expect(chFile).toBeTruthy();

    await page.goto(`${devUrl}/books/notes/chapters/${chFile}`, { waitUntil: 'load' });
    await page.waitForFunction(() => document.body.dataset.mathReady === 'true');
    // Wait briefly for EventSource('/__texel_hmr') to connect
    await page.waitForTimeout(300);

    // GitHub default: lineNumbers false (attribute omitted on body) and Primer bordered table
    await expect(page.locator('body')).not.toHaveAttribute('data-line-numbers');
    await expect(page.locator('#tab-constants table.tx-table')).toBeVisible();
    const ghBorder = await page
      .locator('#tab-constants table td')
      .first()
      .evaluate((el) => getComputedStyle(el).borderLeftStyle);
    expect(ghBorder).toBe('solid');

    // Edit only the imported theme module. The site configuration stays unchanged.
    const github = "import github from 'texel/themes/github'; export default github.configure(";
    await fs.writeFile(themePath, github + "{colorScheme:'dark', lineNumbers:true});");

    await expect(page.locator('body')).toHaveAttribute('data-line-numbers', 'true', { timeout: 10000 });
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');

    // 2. Introduce E0105 blog title mismatch -> live error overlay appears while page stays intact
    const blogPath = path.join(projectDir, 'blogs', 'hello-texel', 'index.md');
    const origBlog = await fs.readFile(blogPath, 'utf8');
    await fs.writeFile(
      blogPath,
      `---\ntitle: Broken Title\ndate: 2026-12-17\n---\n\n# Mismatched H1\n`,
      'utf8',
    );
    const overlay = page.locator('#tx-dev-error-overlay');
    await expect(overlay).toBeVisible({ timeout: 10000 });
    await expect(overlay).toContainText('E0105');

    // 3. Fix blog title -> browser auto-reloads and overlay disappears
    await fs.writeFile(blogPath, origBlog, 'utf8');
    await expect(overlay).toHaveCount(0, { timeout: 10000 });
    await expect(page.locator('body')).toHaveAttribute('data-line-numbers', 'true');

    // A v2 configuration error must keep the last working page, then recover on edit.
    await fs.writeFile(themePath, github+"{cards:{count:0}});");
    await expect(overlay).toContainText('E0002',{timeout:10000});
    await expect(page.locator('body')).toHaveAttribute('data-line-numbers', 'true');
    await fs.writeFile(themePath, github+"{cards:{count:1,showCategory:false}});");
    await expect(overlay).toHaveCount(0,{timeout:10000});
    await expect(page.locator('body')).not.toHaveAttribute('data-line-numbers');
    await page.goto(devUrl+'/');
    await expect(page.locator('[data-tx-part=card]')).toHaveCount(1);
    await expect(page.locator('.tx-gh-category')).toHaveCount(0);

    expect(externalRequests).toEqual([]);
    expect(pageErrors).toEqual([]);
  });
});
