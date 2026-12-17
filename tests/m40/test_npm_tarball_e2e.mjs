import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '../..');

function hostTarget() {
  const key = `${process.platform}-${process.arch}`;
  if (key === 'win32-x64') return 'win32-x64';
  if (key === 'darwin-arm64') return 'darwin-arm64';
  if (key === 'darwin-x64') return 'darwin-x64';
  if (key === 'linux-x64') return 'linux-x64-gnu';
  if (key === 'linux-arm64') return 'linux-arm64-gnu';
  throw new Error(`Unsupported host platform: ${key}`);
}

function extractTarball(tgzPath, destDir) {
  fs.mkdirSync(destDir, { recursive: true });
  execFileSync('tar', ['-xzf', tgzPath, '-C', destDir], { stdio: 'pipe' });
}

function verifySha256(tgzPath) {
  const expected = fs.readFileSync(`${tgzPath}.sha256`, 'utf8').trim().split(/\s+/)[0];
  const actual = crypto.createHash('sha256').update(fs.readFileSync(tgzPath)).digest('hex');
  assert.equal(actual, expected, `SHA-256 mismatch for ${path.basename(tgzPath)}`);
}

async function main() {
  const target = hostTarget();
  const exe = process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine';
  const workDir = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-m40-cleanroom-'));
  const packDir = path.join(workDir, 'tarballs');

  try {
    // 1. Pack all 3 tarballs (`@texel/engine-<host>`, `texel`, `create-texel`) into isolated packDir
    execFileSync(
      process.execPath,
      [path.join(ROOT, 'scripts', 'package-npm.mjs'), '--target', target, '--out-dir', packDir],
      { stdio: 'inherit' },
    );

    const files = fs.readdirSync(packDir);
    const engineTgz = files.find((f) => f.startsWith(`texel-engine-${target}-`) && f.endsWith('.tgz'));
    const texelTgz = files.find((f) => /^texel-\d/.test(f) && f.endsWith('.tgz'));
    const createTgz = files.find((f) => f.startsWith('create-texel-') && f.endsWith('.tgz'));

    assert.ok(engineTgz, `Missing engine tarball in ${files.join(', ')}`);
    assert.ok(texelTgz, `Missing texel tarball in ${files.join(', ')}`);
    assert.ok(createTgz, `Missing create-texel tarball in ${files.join(', ')}`);

    const engineTgzPath = path.join(packDir, engineTgz);
    const texelTgzPath = path.join(packDir, texelTgz);
    const createTgzPath = path.join(packDir, createTgz);

    verifySha256(engineTgzPath);
    verifySha256(texelTgzPath);
    verifySha256(createTgzPath);

    // 2. Unpack into clean-room `node_modules` completely outside the Texel repository
    const cleanRoot = path.join(workDir, 'installed');
    const nm = path.join(cleanRoot, 'node_modules');
    fs.mkdirSync(nm, { recursive: true });

    const unpackTo = (tgz, dstPkg) => {
      const stage = path.join(workDir, 'stage-' + path.basename(tgz));
      extractTarball(tgz, stage);
      fs.mkdirSync(path.dirname(dstPkg), { recursive: true });
      fs.renameSync(path.join(stage, 'package'), dstPkg);
      fs.rmSync(stage, { recursive: true, force: true });
    };

    const installedEngineDir = path.join(nm, '@texel', `engine-${target}`);
    const installedTexelDir = path.join(nm, 'texel');
    const installedCreateDir = path.join(nm, 'create-texel');

    unpackTo(engineTgzPath, installedEngineDir);
    unpackTo(texelTgzPath, installedTexelDir);
    unpackTo(createTgzPath, installedCreateDir);

    // Verify licenses, third-party inventory, workers, assets, and NO `workspace:` protocol leaks!
    const unpackedBin = path.join(installedEngineDir, 'bin', exe);
    assert.ok(fs.existsSync(unpackedBin), 'Missing native engine binary in tarball');
    if (process.platform !== 'win32') {
      assert.notEqual(
        fs.statSync(unpackedBin).mode & 0o111,
        0,
        'Engine binary inside Unix tarball must retain executable permission (+x)',
      );
    }
    assert.ok(fs.existsSync(path.join(installedEngineDir, 'LICENSE')), 'Missing LICENSE in engine tarball');
    const thirdParty = fs.readFileSync(path.join(installedEngineDir, 'THIRD-PARTY-LICENSES.md'), 'utf8');
    assert.ok(thirdParty.includes('hayagriva'), 'THIRD-PARTY-LICENSES.md missing locked Rust crate inventory');

    assert.ok(fs.existsSync(path.join(installedTexelDir, 'LICENSE')), 'Missing LICENSE in texel tarball');
    assert.ok(fs.existsSync(path.join(installedTexelDir, 'dist', 'assets', 'texel.js')), 'Missing built client assets in texel tarball');
    assert.ok(
      fs.existsSync(path.join(installedTexelDir, 'workers', 'python', 'requirements.lock')) &&
        fs.existsSync(path.join(installedTexelDir, 'workers', 'python', 'texel_worker')),
      'Missing Python notebook worker in texel tarball',
    );
    const packedTexelPkg = JSON.parse(fs.readFileSync(path.join(installedTexelDir, 'package.json'), 'utf8'));
    assert.equal(
      packedTexelPkg.optionalDependencies[`@texel/engine-${target}`],
      packedTexelPkg.version,
      'pnpm pack must rewrite workspace: protocol to exact semver in optionalDependencies',
    );
    for (const [dep, ver] of Object.entries(packedTexelPkg.optionalDependencies)) {
      assert.ok(!String(ver).startsWith('workspace:'), `Leaked workspace: protocol for ${dep}: ${ver}`);
    }

    assert.ok(fs.existsSync(path.join(installedCreateDir, 'LICENSE')), 'Missing LICENSE in create-texel tarball');

    // Provide runtime npm dependencies (`commander`, `jiti`, `react`, `shiki`, `katex`, `mathjax`, etc.)
    // via directory junction/symlink to the locked workspace node_modules — strictly offline!
    const pkgNm = path.join(ROOT, 'packages', 'texel', 'node_modules');
    const targetNm = path.join(installedTexelDir, 'node_modules');
    fs.mkdirSync(targetNm, { recursive: true });
    for (const entry of fs.readdirSync(pkgNm)) {
      if (entry === '@texel') continue; // MUST resolve `@texel/engine-*` from our unpacked tarball!
      const src = path.join(pkgNm, entry);
      const dst = path.join(targetNm, entry);
      if (!fs.existsSync(dst)) {
        fs.symlinkSync(src, dst, process.platform === 'win32' ? 'junction' : 'dir');
      }
    }

    // 3. Verify `resolveEngineBinary()` & `resolveWorkerDir()` resolve strictly from the unpacked tarballs
    //    with `TEXEL_ENGINE_BIN` and `TEXEL_WORKER_DIR` UNSET!
    const cleanEnv = { ...process.env };
    delete cleanEnv.TEXEL_ENGINE_BIN;
    delete cleanEnv.TEXEL_WORKER_DIR;

    const prevBin = process.env.TEXEL_ENGINE_BIN;
    const prevWorker = process.env.TEXEL_WORKER_DIR;
    delete process.env.TEXEL_ENGINE_BIN;
    delete process.env.TEXEL_WORKER_DIR;
    try {
      const engineMod = await import(pathToFileURL(path.join(installedTexelDir, 'dist', 'engine.js')).href);
      const resolvedBin = engineMod.resolveEngineBinary();
      assert.equal(
        path.resolve(resolvedBin),
        path.resolve(path.join(installedEngineDir, 'bin', exe)),
        `Expected engine binary from @texel/engine-${target} tarball, got ${resolvedBin}`,
      );
      const resolvedWorker = engineMod.resolveWorkerDir();
      assert.equal(
        path.resolve(resolvedWorker),
        path.resolve(path.join(installedTexelDir, 'workers', 'python')),
        `Expected bundled Python worker dir, got ${resolvedWorker}`,
      );
    } finally {
      if (prevBin !== undefined) process.env.TEXEL_ENGINE_BIN = prevBin;
      if (prevWorker !== undefined) process.env.TEXEL_WORKER_DIR = prevWorker;
    }

    // 4. Clean-room CLI E2E: `create-texel` -> `texel new book/blog` -> `texel check` -> `texel build`
    const userProject = path.join(workDir, 'my-clean-site');
    execFileSync(process.execPath, [path.join(installedCreateDir, 'dist', 'cli.js'), userProject], {
      cwd: workDir,
      env: cleanEnv,
      encoding: 'utf8',
    });

    const installedTexelBin = path.join(installedTexelDir, 'dist', 'cli.js');
    execFileSync(
      process.execPath,
      [installedTexelBin, 'new', 'book', 'algebra', '--parts', '--project', userProject],
      { cwd: workDir, env: cleanEnv, encoding: 'utf8' },
    );
    execFileSync(
      process.execPath,
      [installedTexelBin, 'new', 'blog', 'ship-v2', '--project', userProject],
      { cwd: workDir, env: cleanEnv, encoding: 'utf8' },
    );

    const checkOut = execFileSync(
      process.execPath,
      [installedTexelBin, 'check', '--project', userProject, '--json'],
      { cwd: workDir, env: cleanEnv, encoding: 'utf8' },
    );
    assert.equal(JSON.parse(checkOut).ok, true);

    const buildOut = execFileSync(
      process.execPath,
      [installedTexelBin, 'build', '--project', userProject, '--json'],
      { cwd: workDir, env: cleanEnv, encoding: 'utf8' },
    );
    const buildJson = JSON.parse(buildOut);
    assert.equal(buildJson.ok, true);
    assert.ok(buildJson.pages >= 12, `Expected >= 12 pages, got ${buildJson.pages}`);
    assert.ok(fs.existsSync(path.join(userProject, 'dist', 'index.html')));
    assert.ok(fs.existsSync(path.join(userProject, 'dist', 'graph.html')));
    const homeHtml = fs.readFileSync(path.join(userProject, 'dist', 'index.html'), 'utf8');
    assert.ok(!homeHtml.includes('cdn.jsdelivr.net'));

    // 5. Verify exit codes (E0105 content error -> exit code 1)
    fs.writeFileSync(
      path.join(userProject, 'blogs', 'ship-v2', 'index.md'),
      `---\ntitle: Title A\ndate: 2026-12-17\n---\n\n# Title B\n`,
      'utf8',
    );
    let errStatus = 0;
    try {
      execFileSync(process.execPath, [installedTexelBin, 'check', '--project', userProject, '--json'], {
        cwd: workDir,
        env: cleanEnv,
        encoding: 'utf8',
      });
    } catch (e) {
      errStatus = e.status ?? -1;
    }
    assert.equal(errStatus, 1, `Expected exit code 1 on E0105, got ${errStatus}`);

    console.log(
      `M40 clean-room npm tarball E2E PASSED (target=${target}, pages=${buildJson.pages}, zero TEXEL_ENGINE_BIN override)`,
    );
  } finally {
    fs.rmSync(workDir, { recursive: true, force: true });
    // Clean staged files in workspace packages
    fs.rmSync(path.join(ROOT, 'packages', `engine-${target}`, 'bin'), { recursive: true, force: true });
    fs.rmSync(path.join(ROOT, 'packages', `engine-${target}`, 'LICENSE'), { force: true });
    fs.rmSync(path.join(ROOT, 'packages', `engine-${target}`, 'THIRD-PARTY-LICENSES.md'), { force: true });
    fs.rmSync(path.join(ROOT, 'packages', 'texel', 'workers'), { recursive: true, force: true });
    fs.rmSync(path.join(ROOT, 'packages', 'texel', 'LICENSE'), { force: true });
    fs.rmSync(path.join(ROOT, 'packages', 'create-texel', 'LICENSE'), { force: true });
  }
}

main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
