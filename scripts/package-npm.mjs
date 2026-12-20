#!/usr/bin/env node
/**
 * Build & pack Texel v2 npm tarballs (`@texel/engine-*`, `texel`, `create-texel`, `@texel/theme-*`)
 * together with `LICENSE`, `THIRD-PARTY-LICENSES.md`, `workers/python`, and `.sha256` checksums.
 *
 * Usage:
 *   node scripts/package-npm.mjs [--target win32-x64|darwin-arm64|darwin-x64|linux-x64-gnu|linux-arm64-gnu]
 *                                [--binary <path-to-texel-engine>]
 *                                [--out-dir dist/npm]
 *                                [--engine-only | --js-only]
 */
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');

const TARGET_MAP = {
  'win32-x64': { pkgDir: 'packages/engine-win32-x64', exe: 'texel-engine.exe', rustTriple: 'x86_64-pc-windows-msvc' },
  'darwin-arm64': { pkgDir: 'packages/engine-darwin-arm64', exe: 'texel-engine', rustTriple: 'aarch64-apple-darwin' },
  'darwin-x64': { pkgDir: 'packages/engine-darwin-x64', exe: 'texel-engine', rustTriple: 'x86_64-apple-darwin' },
  'linux-x64-gnu': { pkgDir: 'packages/engine-linux-x64-gnu', exe: 'texel-engine', rustTriple: 'x86_64-unknown-linux-gnu' },
  'linux-arm64-gnu': { pkgDir: 'packages/engine-linux-arm64-gnu', exe: 'texel-engine', rustTriple: 'aarch64-unknown-linux-gnu' },
};

function detectHostTarget() {
  const key = `${process.platform}-${process.arch}`;
  if (key === 'win32-x64') return 'win32-x64';
  if (key === 'darwin-arm64') return 'darwin-arm64';
  if (key === 'darwin-x64') return 'darwin-x64';
  if (key === 'linux-x64') return 'linux-x64-gnu';
  if (key === 'linux-arm64') return 'linux-arm64-gnu';
  throw new Error(`Unsupported host platform: ${key}`);
}

function parseArgs(argv) {
  const opts = {
    target: detectHostTarget(),
    binary: null,
    outDir: path.join(ROOT, 'dist', 'npm'),
    engineOnly: false,
    jsOnly: false,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--target' && i + 1 < argv.length) opts.target = argv[++i];
    else if (a === '--binary' && i + 1 < argv.length) opts.binary = path.resolve(argv[++i]);
    else if (a === '--out-dir' && i + 1 < argv.length) opts.outDir = path.resolve(argv[++i]);
    else if (a === '--engine-only') opts.engineOnly = true;
    else if (a === '--js-only') opts.jsOnly = true;
    else throw new Error(`Unknown option: ${a}`);
  }
  if (opts.engineOnly && opts.jsOnly) throw new Error('Choose --engine-only or --js-only');
  if (!Object.hasOwn(TARGET_MAP,opts.target)) {
    throw new Error(`Unknown target '${opts.target}'. Expected one of: ${Object.keys(TARGET_MAP).join(', ')}`);
  }
  return opts;
}

function findPnpmCommand() {
  const localPnpm = process.env.LOCALAPPDATA
    ? path.join(process.env.LOCALAPPDATA, 'pnpm10', 'bin', 'pnpm.cjs')
    : null;
  if (localPnpm && fs.existsSync(localPnpm)) {
    return { bin: process.execPath, prefixArgs: [localPnpm] };
  }
  return { bin: process.platform === 'win32' ? 'pnpm.cmd' : 'pnpm', prefixArgs: [] };
}

function generateThirdPartyLicensesMarkdown() {
  const lockText = fs.readFileSync(path.join(ROOT, 'Cargo.lock'), 'utf8');
  const blocks = lockText.split(/\r?\n\[\[package\]\]\r?\n/).slice(1);
  const crates = [];
  for (const b of blocks) {
    const nameMatch = b.match(/^name = "([^"]+)"/m);
    const verMatch = b.match(/^version = "([^"]+)"/m);
    const srcMatch = b.match(/^source = "([^"]+)"/m);
    if (!nameMatch || !verMatch) continue;
    const name = nameMatch[1];
    const version = verMatch[1];
    const source = srcMatch ? srcMatch[1] : 'workspace/vendored';
    if (name.startsWith('texel-')) continue;
    crates.push({ name, version, source });
  }
  crates.sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));

  const lines = [
    '# Third-Party Licenses & Dependency Inventory',
    '',
    'First-party Texel code is licensed under the MIT License (see `LICENSE`).',
    'The compiled `texel-engine` binary incorporates the following locked Rust crates from `Cargo.lock`:',
    '',
    '| Crate | Version | Source |',
    '| --- | --- | --- |',
  ];
  for (const c of crates) {
    lines.push(`| \`${c.name}\` | \`${c.version}\` | ${c.source.startsWith('registry+') ? 'crates.io' : c.source} |`);
  }
  lines.push('');
  return lines.join('\n');
}

function sha256File(filePath) {
  const hash = crypto.createHash('sha256').update(fs.readFileSync(filePath)).digest('hex');
  return `${hash}  ${path.basename(filePath)}\n`;
}

function packWorkspacePackage(pkgDir, outDir) {
  const { bin, prefixArgs } = findPnpmCommand();
  const cmdArgs = [
    ...prefixArgs,
    'pack',
    '--pack-destination',
    outDir,
    '--config.manage-package-manager-versions=false',
  ];
  const stdout = execFileSync(bin, cmdArgs, {
    cwd: pkgDir,
    encoding: 'utf8',
    shell: bin.endsWith('.cmd'),
    env: { ...process.env, CI: 'true' },
  });
  const lines = stdout
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);
  const tgzLine = [...lines].reverse().find((l) => l.endsWith('.tgz'));
  if (!tgzLine) {
    throw new Error(`pnpm pack did not output a .tgz path in ${pkgDir}:\n${stdout}`);
  }
  const tgzPath = path.isAbsolute(tgzLine) ? tgzLine : path.resolve(pkgDir, tgzLine);
  fs.writeFileSync(`${tgzPath}.sha256`, sha256File(tgzPath), 'utf8');
  return tgzPath;
}

function copyDirRecursive(src, dst) {
  fs.mkdirSync(dst, { recursive: true });
  for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
    const s = path.join(src, entry.name);
    const d = path.join(dst, entry.name);
    if (entry.isDirectory()) copyDirRecursive(s, d);
    else fs.copyFileSync(s, d);
  }
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  fs.mkdirSync(opts.outDir, { recursive: true });

  const packed = [];
  const rootLicense = path.join(ROOT, 'LICENSE');
  const thirdPartyMd = generateThirdPartyLicensesMarkdown();

  if (!opts.jsOnly) {
    const meta = TARGET_MAP[opts.target];
    const pkgDir = path.join(ROOT, meta.pkgDir);
    const candidates = [
      opts.binary,
      path.join(ROOT, 'target', meta.rustTriple, 'release', meta.exe),
      opts.target === detectHostTarget() && path.join(ROOT, 'target', 'release', meta.exe),
    ].filter(Boolean);
    const binSrc = candidates.find((p) => fs.existsSync(p));
    if (!binSrc) {
      throw new Error(
        `Could not locate compiled ${meta.exe} for ${opts.target}. Checked:\n  ${candidates.join('\n  ')}`,
      );
    }

    const binDir = path.join(pkgDir, 'bin');
    fs.rmSync(binDir, { recursive: true, force: true });
    fs.mkdirSync(binDir, { recursive: true });
    const binDst = path.join(binDir, meta.exe);
    fs.copyFileSync(binSrc, binDst);
    if (!meta.exe.endsWith('.exe')) {
      fs.chmodSync(binDst, 0o755);
    }
    fs.copyFileSync(rootLicense, path.join(pkgDir, 'LICENSE'));
    fs.writeFileSync(path.join(pkgDir, 'THIRD-PARTY-LICENSES.md'), thirdPartyMd, 'utf8');

    const tgz = packWorkspacePackage(pkgDir, opts.outDir);
    packed.push(tgz);
  }

  if (!opts.engineOnly) {
    // Stage MIT license & Python notebook worker into `packages/texel`
    const texelDir = path.join(ROOT, 'packages', 'texel');
    if (!fs.existsSync(path.join(texelDir, 'dist', 'cli.js'))) {
      throw new Error('packages/texel/dist/cli.js is missing; run `tsc -p packages/texel/tsconfig.json` first');
    }
    if (!fs.existsSync(path.join(texelDir, 'dist', 'assets', 'texel.js'))) {
      throw new Error('packages/texel/dist/assets/texel.js is missing; run `pnpm --filter texel build` first');
    }
    fs.copyFileSync(rootLicense, path.join(texelDir, 'LICENSE'));
    const dstWorker = path.join(texelDir, 'workers', 'python');
    fs.rmSync(dstWorker, { recursive: true, force: true });
    copyDirRecursive(path.join(ROOT, 'workers', 'python'), dstWorker);
    packed.push(packWorkspacePackage(texelDir, opts.outDir));

    // Stage MIT license into `packages/create-texel`
    const createDir = path.join(ROOT, 'packages', 'create-texel');
    if (!fs.existsSync(path.join(createDir, 'dist', 'cli.js'))) {
      throw new Error('packages/create-texel/dist/cli.js is missing; run build first');
    }
    fs.copyFileSync(rootLicense, path.join(createDir, 'LICENSE'));
    packed.push(packWorkspacePackage(createDir, opts.outDir));
    const {themePresets} = await import('../packages/texel/dist/types.js');
    for (const id of Object.keys(themePresets)) {
      packed.push(packWorkspacePackage(path.join(ROOT, 'packages', 'theme-'+id), opts.outDir));
    }
  }

  console.log('Packed npm tarballs:');
  for (const p of packed) {
    const kb = Math.round(fs.statSync(p).size / 1024);
    console.log(`  - ${path.relative(ROOT, p)} (${kb} KiB) + .sha256`);
  }
}

await main();
