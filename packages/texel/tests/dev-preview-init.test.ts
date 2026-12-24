import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { initProject } from '../dist/init.js';
import { startDevServer, type DevBuildEvent } from '../dist/server/dev.js';
import { parseSingleByteRange, startPreviewServer } from '../dist/server/preview.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CLI_PATH = path.resolve(__dirname, '../dist/cli.js');
const REPO_ROOT = path.resolve(__dirname, '../../..');
const CREATE_CLI_PATH = path.resolve(REPO_ROOT, 'packages/create-texel/dist/cli.js');
const ENGINE_BIN = path.join(
  REPO_ROOT,
  'target',
  'debug',
  process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine',
);

function httpRequest(
  url: string,
  headers: Record<string, string> = {},
): Promise<{ status: number; headers: http.IncomingHttpHeaders; body: Buffer }> {
  return new Promise((resolve, reject) => {
    const req = http.get(url, { headers }, (res) => {
      const chunks: Buffer[] = [];
      res.on('data', (c: Buffer) => chunks.push(c));
      res.on('end', () =>
        resolve({
          status: res.statusCode ?? 0,
          headers: res.headers,
          body: Buffer.concat(chunks),
        }),
      );
    });
    req.on('error', reject);
  });
}

test.describe('M38: create-texel, texel init, texel preview (Range), and texel dev', () => {
  test('create-texel and texel init scaffold valid v2 projects (flat & --parts) that pass check and build', () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-m38-create-'));
    try {
      const siteA = path.join(tmp, 'my-notes');
      execFileSync(process.execPath, [CREATE_CLI_PATH, siteA], { encoding: 'utf8' });

      // Must have package.json scripts + texel.config.ts + ZERO texel.toml
      const pkg = JSON.parse(fs.readFileSync(path.join(siteA, 'package.json'), 'utf8'));
      assert.equal(pkg.scripts.dev, 'texel dev');
      assert.equal(pkg.scripts.build, 'texel build');
      assert.equal(pkg.scripts.preview, 'texel preview');
      assert.equal(pkg.scripts.check, 'texel check');
      assert.ok(fs.existsSync(path.join(siteA, 'texel.config.ts')));
      assert.match(fs.readFileSync(path.join(siteA, 'texel.config.ts'),'utf8'), /theme: 'github'/);
      assert.ok(!fs.existsSync(path.join(siteA, 'texel.toml')));

      // Run real `texel check` and `texel build` directly on scaffolded project
      const checkOut = execFileSync(
        process.execPath,
        [CLI_PATH, 'check', '--project', siteA, '--json'],
        { encoding: 'utf8', env: { ...process.env, TEXEL_ENGINE_BIN: ENGINE_BIN } },
      );
      assert.equal(JSON.parse(checkOut).ok, true);

      const buildOut = execFileSync(
        process.execPath,
        [CLI_PATH, 'build', '--project', siteA, '--json'],
        { encoding: 'utf8', env: { ...process.env, TEXEL_ENGINE_BIN: ENGINE_BIN } },
      );
      const parsedBuild = JSON.parse(buildOut);
      assert.equal(parsedBuild.ok, true);
      assert.ok(parsedBuild.pages >= 8);
      assert.ok(fs.existsSync(path.join(siteA, 'dist', 'index.html')));

      // Also test `texel init --parts --locale en` and refusal on non-empty directory
      const siteB = path.join(tmp, 'en-book');
      const initRes = initProject(siteB, { parts: true, locale: 'en', title: 'Analysis Book' });
      assert.equal(initRes.dryRun, false);
      assert.match(fs.readFileSync(path.join(siteB, 'texel.config.ts'),'utf8'), /theme: 'github'/);
      assert.ok(fs.existsSync(path.join(siteB, 'books', 'notes', 'foundations', 'index.md')));
      assert.throws(() => initProject(siteB), /not empty/i);

      const buildB = execFileSync(
        process.execPath,
        [CLI_PATH, 'build', '--project', siteB, '--json'],
        { encoding: 'utf8', env: { ...process.env, TEXEL_ENGINE_BIN: ENGINE_BIN } },
      );
      assert.equal(JSON.parse(buildB).ok, true);
    } finally {
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });

  test('texel preview serves static assets with full HTTP Byte Range (206/416) and blocks path traversal', async () => {
    // Unit-check range parser edge cases
    assert.deepEqual(parseSingleByteRange('bytes=0-9', 100), { start: 0, end: 9 });
    assert.deepEqual(parseSingleByteRange('bytes=90-', 100), { start: 90, end: 99 });
    assert.deepEqual(parseSingleByteRange('bytes=-10', 100), { start: 90, end: 99 });
    assert.equal(parseSingleByteRange('bytes=200-300', 100), 'unsatisfiable');

    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-m38-preview-'));
    const pub = path.join(tmp, 'dist');
    fs.mkdirSync(path.join(pub, 'assets'), { recursive: true });
    fs.writeFileSync(path.join(tmp, 'secret.txt'), 'TOP_SECRET', 'utf8');
    fs.writeFileSync(path.join(pub, 'index.html'), '<!doctype html><h1>Preview OK</h1>', 'utf8');

    const videoBytes = Buffer.alloc(1024);
    for (let i = 0; i < videoBytes.length; i++) videoBytes[i] = i % 251;
    fs.writeFileSync(path.join(pub, 'assets', 'clip.mp4'), videoBytes);

    const server = await startPreviewServer({ rootDir: pub, host: '127.0.0.1', port: 0 });
    try {
      const home = await httpRequest(`${server.url}`);
      assert.equal(home.status, 200);
      assert.equal(home.headers['accept-ranges'], 'bytes');
      assert.equal(home.headers['x-content-type-options'], 'nosniff');
      assert.ok(home.body.toString('utf8').includes('Preview OK'));

      // Partial range 0-99
      const r1 = await httpRequest(`${server.url}assets/clip.mp4`, { Range: 'bytes=0-99' });
      assert.equal(r1.status, 206);
      assert.equal(r1.headers['content-type'], 'video/mp4');
      assert.equal(r1.headers['content-range'], 'bytes 0-99/1024');
      assert.equal(r1.body.length, 100);
      assert.deepEqual(r1.body, videoBytes.subarray(0, 100));

      // Suffix range -64
      const r2 = await httpRequest(`${server.url}assets/clip.mp4`, { Range: 'bytes=-64' });
      assert.equal(r2.status, 206);
      assert.equal(r2.headers['content-range'], 'bytes 960-1023/1024');
      assert.deepEqual(r2.body, videoBytes.subarray(960, 1024));

      // Unsatisfiable range -> 416
      const r3 = await httpRequest(`${server.url}assets/clip.mp4`, { Range: 'bytes=5000-6000' });
      assert.equal(r3.status, 416);
      assert.equal(r3.headers['content-range'], 'bytes */1024');

      // Path traversal must be rejected
      const trav = await httpRequest(`${server.url}%2e%2e/secret.txt`);
      assert.ok(trav.status === 403 || trav.status === 404);
      assert.ok(!trav.body.toString('utf8').includes('TOP_SECRET'));
    } finally {
      await server.close();
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });

  test('texel dev skips Rust engine on style-only config edits, runs engine on content edits, and preserves dist on errors', async () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-m38-dev-'));
    const prevEnv = process.env.TEXEL_ENGINE_BIN;
    process.env.TEXEL_ENGINE_BIN = ENGINE_BIN;

    initProject(tmp, { title: 'Dev Watch Test', locale: 'zh-CN' });

    const builds: DevBuildEvent[] = [];
    let nextBuildResolve: ((evt: DevBuildEvent) => void) | null = null;
    const waitForNextBuild = () =>
      new Promise<DevBuildEvent>((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error('Timed out waiting for dev rebuild')), 15000);
        nextBuildResolve = (evt) => {
          clearTimeout(timer);
          nextBuildResolve = null;
          resolve(evt);
        };
      });

    const dev = await startDevServer(tmp, {
      host: '127.0.0.1',
      port: 0,
      debounceMs: 80,
      quiet: true,
      onBuild: (evt) => {
        builds.push(evt);
        nextBuildResolve?.(evt);
      },
    });

    try {
      assert.equal(dev.getStats().engineRuns, 1);
      assert.equal(dev.getStats().styleOnlyRuns, 0);

      // The live-reload script belongs only to the in-memory response.
      const diskHtml = fs.readFileSync(path.join(tmp, 'dist', 'index.html'), 'utf8');
      assert.ok(!diskHtml.includes('__texel_hmr_client.js'));
      const servedHome = await httpRequest(`${dev.url}index.html`);
      assert.equal(servedHome.status, 200);
      assert.ok(servedHome.body.toString('utf8').includes('/__texel_hmr_client.js'));

      // Find chapter HTML path
      const chDir = path.join(tmp, 'dist', 'books', 'notes', 'chapters');
      const chFile = fs.readdirSync(chDir).find((f) => f.endsWith('.html'))!;
      const chBefore = (await httpRequest(`${dev.url}books/notes/chapters/${chFile}`)).body.toString('utf8');
      assert.ok(!chBefore.includes('data-line-numbers="true"'));
      assert.ok(!chBefore.includes('data-theme="dark"'));

      // 1. Style-only edit in `texel.config.ts` -> MUST skip texel-engine!
      const pStyle = waitForNextBuild();
      const cfgPath = path.join(tmp, 'texel.config.ts');
      const origCfg = fs.readFileSync(cfgPath, 'utf8');
      fs.writeFileSync(
        cfgPath,
        `import github from 'texel/themes/github';\n` +
          origCfg.replace("theme: 'github'", "theme: github.configure({ colorScheme: 'dark', lineNumbers: true })"),
        'utf8',
      );
      const styleEvt = await pStyle;
      assert.equal(styleEvt.ok, true);
      assert.equal(styleEvt.mode, 'style');
      assert.equal(dev.getStats().engineRuns, 1, 'style-only config change MUST skip texel-engine');
      assert.equal(dev.getStats().styleOnlyRuns, 1);

      const chAfterStyle = (await httpRequest(`${dev.url}books/notes/chapters/${chFile}`)).body.toString('utf8');
      assert.ok(chAfterStyle.includes('data-line-numbers="true"'));
      assert.ok(chAfterStyle.includes('data-theme="dark"'));

      // 2. Content edit in Markdown -> MUST run texel-engine!
      const pContent = waitForNextBuild();
      const chSrc = path.join(tmp, 'books', 'notes', 'ch01-intro.md');
      fs.appendFileSync(chSrc, '\n新增热更新验证段落 M38_LIVE_MARKER。\n', 'utf8');
      const contentEvt = await pContent;
      assert.equal(contentEvt.ok, true);
      assert.equal(contentEvt.mode, 'full');
      assert.equal(dev.getStats().engineRuns, 2);

      const chAfterContent = (await httpRequest(`${dev.url}books/notes/chapters/${chFile}`)).body.toString('utf8');
      assert.ok(chAfterContent.includes('M38_LIVE_MARKER'));

      // 3. Failing edit (E0105 blog title mismatch) -> preserves previous working dist/
      const pErr = waitForNextBuild();
      const blogPath = path.join(tmp, 'blogs', 'hello-texel', 'index.md');
      const goodBlog = fs.readFileSync(blogPath, 'utf8');
      fs.writeFileSync(
        blogPath,
        `---\ntitle: Wrong Title\ndate: 2026-12-17\n---\n\n# Mismatched Heading\n`,
        'utf8',
      );
      const errEvt = await pErr;
      assert.equal(errEvt.ok, false);
      assert.ok(errEvt.diagnostics.some((d) => d.code === 'E0105'));

      // Previous good chapter output MUST still be served untouched!
      const stillGood = await httpRequest(`${dev.url}books/notes/chapters/${chFile}`);
      assert.equal(stillGood.status, 200);
      assert.ok(stillGood.body.toString('utf8').includes('M38_LIVE_MARKER'));

      // 4. Restore valid blog -> rebuild succeeds again
      const pRecover = waitForNextBuild();
      fs.writeFileSync(blogPath, goodBlog, 'utf8');
      const recEvt = await pRecover;
      assert.equal(recEvt.ok, true);
    } finally {
      await dev.close();
      if (prevEnv === undefined) delete process.env.TEXEL_ENGINE_BIN;
      else process.env.TEXEL_ENGINE_BIN = prevEnv;
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });
});
