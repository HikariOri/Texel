import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { verifyPackages } from '../../scripts/release-npm.mjs';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '../..');
const postcss = createRequire(path.join(ROOT, 'packages', 'texel', 'package.json'))('postcss');

function minifyCss(src) {
  const root = postcss.parse(src);
  root.walkComments((c) => {
    if (!c.text.startsWith('!') && c.text.trim() !== '@texel-presets') c.remove();
  });
  root.walk((node) => {
    node.raws.before = '';
    if ('between' in node.raws) node.raws.between = node.type === 'decl' ? ':' : '';
    if ('after' in node.raws) node.raws.after = '';
    if ('afterName' in node.raws && node.type === 'atrule') node.raws.afterName = ' ';
    if (node.type === 'rule') {
      node.selector = node.selector.replace(/\s*\n\s*/g, ' ').replace(/\s*,\s*/g, ',');
      node.raws.semicolon = false;
    } else if (node.type === 'decl') {
      node.value = node.value.replace(/\s*\n\s*/g, ' ').replace(/\s{2,}/g, ' ').trim();
    }
  });
  return root.toString();
}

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

async function main() {
  const target = hostTarget();
  const exe = process.platform === 'win32' ? 'texel-engine.exe' : 'texel-engine';
  const workDir = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-m40-cleanroom-'));
  const packDir = process.argv[2] ? path.resolve(process.argv[2]) : path.join(workDir,'tarballs');

  try {
    // CI reuses the archives it uploads. Direct invocation can also build a fresh set.
    if (!process.argv[2]) {
      execFileSync(process.execPath,
        [path.join(ROOT, 'scripts', 'package-npm.mjs'), '--target', target, '--out-dir', packDir],
        { stdio: 'inherit' });
    }
    const verified = verifyPackages(packDir, target);
    const [engine, texel, create, ...themes] = verified;

    // A host bundle must never qualify for a full five-platform release.
    assert.throws(() => verifyPackages(packDir), /Missing or unexpected release files/);
    const brokenDir = path.join(workDir, 'incomplete');
    fs.cpSync(packDir, brokenDir, { recursive: true });
    const last = path.join(brokenDir, path.basename(themes.at(-1).file));
    fs.appendFileSync(last, 'corruption');
    assert.throws(() => verifyPackages(brokenDir, target), /Invalid checksum/);
    fs.renameSync(last, last+'.missing');
    assert.throws(() => verifyPackages(brokenDir, target), /Missing or unexpected release files/);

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

    unpackTo(engine.file, installedEngineDir);
    unpackTo(texel.file, installedTexelDir);
    unpackTo(create.file, installedCreateDir);
    const { themePresets } = await import(pathToFileURL(path.join(installedTexelDir, 'dist/types.js')).href);
    assert.deepEqual(themes.map(pkg => pkg.name), Object.keys(themePresets).sort().map(id => '@texel/theme-'+id));
    for (const pkg of themes) {
      const id = pkg.name.slice('@texel/theme-'.length);
      const dest = path.join(nm,pkg.name);
      unpackTo(pkg.file, dest);
      for (const filename of ['LICENSE','README.md','index.d.ts','theme.css']) {
        assert.ok(fs.existsSync(path.join(dest,filename)), pkg.name+' is missing '+filename);
      }
      const {default: theme} = await import(pathToFileURL(path.join(dest,'index.js')).href);
      assert.equal(theme.id,id);
      assert.ok(theme.stylesheet instanceof URL);
      assert.equal(minifyCss(theme.css.replaceAll('\r\n', '\n')), fs.readFileSync(path.join(installedTexelDir,'dist/themes',id+'.css'),'utf8').replaceAll('\r\n', '\n'));
    }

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
    const userProject = path.join(cleanRoot, 'my-clean-site');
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
    assert.ok(buildJson.pages >= 11, `Expected >= 11 pages, got ${buildJson.pages}`);
    assert.ok(fs.existsSync(path.join(userProject, 'dist', 'index.html')));
    assert.ok(!fs.existsSync(path.join(userProject, 'dist', 'graph.html')));
    const homeHtml = fs.readFileSync(path.join(userProject, 'dist', 'index.html'), 'utf8');
    assert.ok(!homeHtml.includes('cdn.jsdelivr.net'));
    assert.match(homeHtml, /data-preset="github"/);
    const configPath = path.join(userProject,'texel.config.ts');
    const config = fs.readFileSync(configPath,'utf8');
    assert.match(config, /theme: 'github'/);
    // Published v2 subpaths and a separately packed third-party ESM theme.
    const win = process.platform === 'win32';
    const example = path.join(workDir,'paper');
    fs.cpSync(path.join(ROOT,'examples/theme-paper'),example,{recursive:true});
    const tarball = execFileSync(win ? 'cmd.exe' : 'npm',
      [...(win ? ['/d','/c','npm'] : []),'pack','--offline','--silent','--ignore-scripts'],
      {cwd:example,env:cleanEnv,encoding:'utf8'}).trim();
    unpackTo(path.join(example,tarball),path.join(userProject,'node_modules/@example/texel-theme-paper'));
    const buildTheme = (prefix, selection) => {
      fs.writeFileSync(configPath,prefix+'\n'+config.replace("theme: 'github'", "theme: "+selection));
      execFileSync(process.execPath,[installedTexelBin,'build','--project',userProject],
        {cwd:workDir,env:cleanEnv,encoding:'utf8'});
      return fs.readFileSync(path.join(userProject,'dist/index.html'),'utf8');
    };
    const paper = "import paper from '@example/texel-theme-paper';";
    const typeCheck = path.join(userProject,'check-theme.mts');
    fs.writeFileSync(typeCheck, paper+`
      import { defineConfig } from 'texel';
      import { defineThemeSet } from 'texel/theme';
      import github, { type GitHubOptions } from 'texel/themes/github';
      import folio, { type FolioOptions } from 'texel/themes/folio';
      const options = {colorScheme:'dark',lineNumbers:true,cards:{count:2}} satisfies GitHubOptions;
      const folioOpts = {accent:'vermilion',measure:'wide',fontFamily:'sans',home:{postCount:4}} satisfies FolioOptions;
      defineConfig({theme:defineThemeSet({initial:github.configure(options),alternatives:[folio.configure(folioOpts)]})});
      defineConfig({theme:paper.configure({measure:50}),previewIds:true,graph:{enabled:true}});
      // @ts-expect-error invalid private setting for this package
      github.configure({measure:58});
      // @ts-expect-error no GitHub cards option on Folio
      folio.configure({cards:{count:4}});
      // @ts-expect-error no GitHub features on Paper
      paper.configure({cards:{count:4}});
    `);
    execFileSync(process.execPath,[path.join(pkgNm,'typescript/bin/tsc'),'--ignoreConfig','--strict',
      '--skipLibCheck','--module','nodenext','--noEmit',typeCheck],{cwd:workDir,env:cleanEnv});
    const html = buildTheme(paper,'paper.configure({measure:61})');
    assert.match(html,/class="paper-home"/);
    assert.match(html,/--tx-measure: 61ch/);
    assert.equal(html,buildTheme(paper,'paper.configure({measure:61})'));
    const pair = buildTheme("import github from 'texel/themes/github'; import folio from 'texel/themes/folio'; "+
      "import {defineThemeSet} from 'texel/theme';",
      "defineThemeSet({initial:github.configure({activity:{enabled:false}}),alternatives:[folio]})");
    assert.match(pair,/data-presets="github folio"/);
    assert.doesNotMatch(pair,/class="tx-gh-activity/);

    // Exercise a named import from the installed package, including its own CSS.
    fs.writeFileSync(configPath, "import gazette from '@texel/theme-gazette';\n"+
      config.replace("theme: 'github'", "theme: gazette"));
    execFileSync(process.execPath, [installedTexelBin,'build','--project',userProject],
      { cwd:workDir, env:cleanEnv, encoding:'utf8' });
    const css = fs.readFileSync(path.join(userProject,'dist/assets/presets.css'),'utf8').replaceAll('\r\n', '\n');
    assert.ok(css.includes(minifyCss(fs.readFileSync(path.join(nm,'@texel/theme-gazette/theme.css'),'utf8').replaceAll('\r\n', '\n'))));
    assert.ok(!css.includes('[data-preset=github]'));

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
      `M40 clean-room npm tarball E2E PASSED (target=${target}, packages=${verified.length}, pages=${buildJson.pages}, zero TEXEL_ENGINE_BIN override)`,
    );
  } finally {
    fs.rmSync(workDir, { recursive: true, force: true });
  }
}

main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
