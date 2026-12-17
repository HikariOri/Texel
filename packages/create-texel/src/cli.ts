#!/usr/bin/env node
import path from 'node:path';
import { scaffoldProject, type ScaffoldOptions } from './scaffold.js';

function printHelp(): void {
  console.log(`create-texel — Create a new Texel v2 project

Usage:
  pnpm create texel [dir] [options]
  npm create texel [dir] -- [options]

Options:
  --title <title>     Site display title
  --locale <locale>   Default locale (zh-CN | en | ja, default: zh-CN)
  --parts             Use a book-with-parts template instead of flat chapters
  --force             Allow scaffolding into a non-empty directory
  --dry-run           Print planned files without writing to disk
  -h, --help          Show this help message
`);
}

function parseArgs(argv: string[]): { dir: string; opts: ScaffoldOptions; help: boolean } {
  let dir = 'my-texel-site';
  let hasDir = false;
  let help = false;
  const opts: ScaffoldOptions = {};

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '-h' || arg === '--help') {
      help = true;
    } else if (arg === '--parts') {
      opts.parts = true;
    } else if (arg === '--force') {
      opts.force = true;
    } else if (arg === '--dry-run') {
      opts.dryRun = true;
    } else if (arg === '--title' && i + 1 < argv.length) {
      opts.title = argv[++i];
    } else if (arg.startsWith('--title=')) {
      opts.title = arg.slice('--title='.length);
    } else if (arg === '--locale' && i + 1 < argv.length) {
      opts.locale = argv[++i];
    } else if (arg.startsWith('--locale=')) {
      opts.locale = arg.slice('--locale='.length);
    } else if (!arg.startsWith('-') && !hasDir) {
      dir = arg;
      hasDir = true;
    } else {
      throw new Error(`Unknown argument: ${arg}`);
    }
  }
  return { dir, opts, help };
}

function main(): void {
  try {
    const { dir, opts, help } = parseArgs(process.argv.slice(2));
    if (help) {
      printHelp();
      return;
    }

    const res = scaffoldProject(dir, opts);
    const prefix = res.dryRun ? '[dry-run]' : 'ok';
    for (const f of res.files) {
      console.log(`${prefix} ${f.action} ${f.relPath}`);
    }

    if (!res.dryRun) {
      const relDir = path.relative(process.cwd(), res.targetDir) || '.';
      console.log('');
      console.log(`Created Texel v2 project in ${relDir}`);
      console.log('');
      console.log('Next steps:');
      if (relDir !== '.') console.log(`  cd ${relDir}`);
      console.log('  pnpm install');
      console.log('  pnpm dev');
    }
  } catch (err) {
    console.error(`error[E0002]: ${err instanceof Error ? err.message : String(err)}`);
    process.exitCode = 2;
  }
}

main();
