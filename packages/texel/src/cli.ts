#!/usr/bin/env node
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { Command } from 'commander';
import pc from 'picocolors';
import { ConfigError, extractEngineConfig, loadConfig } from './config.js';
import { invokeEngine } from './engine.js';
import { createI18n, formatDiagnosticTerminal, resolveLocale } from './i18n.js';
import { initProject } from './init.js';
import type { buildPanel } from './tui.js';
import { createBlog, createBook, createChapter, createPart } from './new.js';
import { startDevServer } from './server/dev.js';
import { startPreviewServer } from './server/preview.js';
import { buildSite } from './ssg/build.js';
import type { CompilerMode, EngineDiagnosticV3, GraphV3 } from './types.js';
import { IR_V3_SCHEMA_VERSION } from './types.js';

function resolveCompilerModeFlag(opts: { strict?: boolean; loose?: boolean }): CompilerMode | undefined | 'conflict' {
  if (opts.strict && opts.loose) return 'conflict';
  if (opts.strict) return 'strict';
  if (opts.loose) return 'loose';
  return undefined;
}

function parseJobsFlag(raw: string | undefined): number | undefined | 'invalid' {
  if (raw === undefined) return undefined;
  if (!/^\d+$/.test(raw.trim())) return 'invalid';
  const n = Number.parseInt(raw.trim(), 10);
  return Number.isSafeInteger(n) && n >= 1 ? n : 'invalid';
}

const program = new Command();

program
  .name('texel')
  .description('Texel v2 — structured math notes, books, and blog static site compiler')
  .version('0.2.0-alpha.0');

program.command('tui')
  .description('Choose a project command interactively')
  .option('--project <path>', 'Project root directory', '.')
  .option('--locale <locale>', 'Menu language (zh-CN | en | ja)')
  .action(async (opts: { project: string; locale?: string }) => {
    const locale = resolveLocale(opts.locale);
    let root = path.resolve(opts.project);
    const { browseTree, diagnosticPanel, buildPanel, chooseCommand, chooseParent, waitForServer, closeScreen } = await import('./tui.js');
    const { wizard } = await import('./wizard.js');
    const wasRaw = process.stdin.isRaw;
    try {
      for (;;) {
        const choice = await chooseCommand(locale, root);
        if (!choice) break;
        const { action } = choice;
        const parents = action === 'part' ? choice.partBooks : choice.parents;
        try {
          if (action === 'tree') {
            const node = await browseTree(root, locale);
            if (node?.create) await wizard(node.create, root, locale, node.parent);
          } else if (action === 'init' || action === 'book' || action === 'chapter' || action === 'part' || action === 'blog') {
            const parent = (action === 'chapter' || action === 'part') && parents.length ? await chooseParent(locale, parents, action === 'part') : '';
            if (parent !== undefined) root = await wizard(action, root, locale, parent || undefined) ?? root;
          } else if (action === 'build') {
            await runBuild({ project: root, cache: true, execute: false, includeDrafts: false, json: false }, buildPanel(locale));
          } else if (action === 'dev') {
            await waitForServer(locale, await startDevServer(root));
          } else if (action === 'preview') {
            const { config } = await loadConfig(root);
            const rootDir = path.resolve(root, config.site.output);
            if (!fs.existsSync(rootDir)) throw new Error('texel build → texel preview');
            await waitForServer(locale, await startPreviewServer({ rootDir, host: '127.0.0.1', port: 4173 }));
          } else {
            await runCheck({ project: root, locale, cache: true, execute: false, includeDrafts: false, json: false }, diagnosticPanel);
          }
        } catch (error) {
          console.error(pc.red(error instanceof Error ? error.message.replaceAll(root, '.') : String(error)));
        }
        if (Number(process.exitCode) === 130) break;
        process.exitCode = 0;
      }
    } finally {
      await closeScreen();
      if (process.stdin.isTTY && process.stdin.isRaw !== wasRaw) process.stdin.setRawMode(wasRaw);
    }
  });

// ---------------------------------------------------------------------------
// `texel init [dir]`
// ---------------------------------------------------------------------------
program
  .command('init [dir]')
  .description('Initialize a new Texel v2 project (package.json, texel.config.ts, sample book/blog/about)')
  .option('--title <title>', 'Site display title')
  .option('--locale <locale>', 'Default site locale (zh-CN | en | ja)', 'zh-CN')
  .option('--parts', 'Create a book organized with parts instead of flat chapters', false)
  .option('--force', 'Allow initializing in a non-empty directory', false)
  .option('--dry-run', 'Print planned file changes without writing to disk', false)
  .action(
    (
      dir: string | undefined,
      opts: { title?: string; locale: string; parts: boolean; force: boolean; dryRun: boolean },
    ) => {
      runAuthorAction(() => initProject(dir ?? '.', opts));
    },
  );

// ---------------------------------------------------------------------------
// `texel new <book|part|chapter|blog>`
// ---------------------------------------------------------------------------
const newCmd = program
  .command('new')
  .description('Scaffold a new book, part, chapter, or blog post using Markdown + Frontmatter');

newCmd
  .command('book <slug>')
  .description('Create books/<slug>/index.md (flat chapters by default, or parts with --parts)')
  .option('--parts', 'Create a book organized with parts (<book>/<part>/index.md)', false)
  .option('--title <title>', 'Book display title')
  .option('--dry-run', 'Print planned file changes without writing to disk', false)
  .option('--project <path>', 'Project root directory', '.')
  .action((slug: string, opts: { parts: boolean; title?: string; dryRun: boolean; project: string }) => {
    runAuthorAction(() => createBook(path.resolve(opts.project), slug, opts));
  });

newCmd
  .command('part <target>')
  .description('Create books/<book>/<part>/index.md and append to book frontmatter `parts`')
  .option('--title <title>', 'Part display title')
  .option('--dry-run', 'Print planned file changes without writing to disk', false)
  .option('--project <path>', 'Project root directory', '.')
  .action((target: string, opts: { title?: string; dryRun: boolean; project: string }) => {
    const segs = target.replace(/\\/g, '/').split('/').filter(Boolean);
    if (segs.length !== 2) {
      console.error(pc.red('error[E0002]: Expected `<book>/<part>` target, e.g. `analysis/calculus`'));
      process.exitCode = 2;
      return;
    }
    runAuthorAction(() => createPart(path.resolve(opts.project), segs[0], segs[1], opts));
  });

newCmd
  .command('chapter <target>')
  .description('Create an atomic chapter (*.md or --notebook *.ipynb) and register it in parent `chapters`')
  .option('--notebook', 'Create a Jupyter Notebook (.ipynb) chapter instead of Markdown', false)
  .option('--title <title>', 'Chapter display title')
  .option('--dry-run', 'Print planned file changes without writing to disk', false)
  .option('--project <path>', 'Project root directory', '.')
  .action(
    (target: string, opts: { notebook: boolean; title?: string; dryRun: boolean; project: string }) => {
      runAuthorAction(() => createChapter(path.resolve(opts.project), target, opts));
    },
  );

newCmd
  .command('blog <slug>')
  .description('Create blogs/<slug>/index.md with matching YAML frontmatter title and `#` heading')
  .option('--title <title>', 'Article display title')
  .option('--dry-run', 'Print planned file changes without writing to disk', false)
  .option('--project <path>', 'Project root directory', '.')
  .action((slug: string, opts: { title?: string; dryRun: boolean; project: string }) => {
    runAuthorAction(() => createBlog(path.resolve(opts.project), slug, opts));
  });

// ---------------------------------------------------------------------------
// `texel build`
// ---------------------------------------------------------------------------
program
  .command('build')
  .description('Compile Markdown/Frontmatter/Notebooks via texel-engine and render static HTML site with React 19 SSG')
  .option('--project <path>', 'Project root directory', '.')
  .option('--output <dir>', 'Output directory (overrides texel.config.ts outDir)')
  .option('--execute', 'Execute explicitly trusted Jupyter notebooks', false)
  .option('--no-cache', 'Bypass incremental engine & math caches')
  .option('--include-drafts', 'Include draft works and chapters', false)
  .option('--strict', 'Use strict compiler mode (overrides texel.config.ts compiler.mode)', false)
  .option('--loose', 'Use loose compiler mode (downgrade recoverable authoring errors to warnings)', false)
  .option('-j, --jobs <n>', 'Parallel compilation worker count (positive integer; 1 forces serial)')
  .option('--json', 'Emit machine-readable JSON diagnostics and build summary', false)
  .option('--locale <locale>', 'Override UI and diagnostic language (zh-CN, en, ja, or custom)')
  .action(opts => runBuild(opts));

async function runBuild(opts: {
  project: string;
  output?: string;
  execute: boolean;
  cache: boolean;
  includeDrafts: boolean;
  strict?: boolean;
  loose?: boolean;
  jobs?: string;
  json: boolean;
  locale?: string;
}, panel?: ReturnType<typeof buildPanel>) {
  const compilerMode = resolveCompilerModeFlag(opts);
  if (compilerMode === 'conflict') {
    console.error(pc.red('error[E0002]: Cannot specify both --strict and --loose'));
    process.exitCode = 2;
    return;
  }
  const parsedJobs = parseJobsFlag(opts.jobs);
  if (parsedJobs === 'invalid') {
    console.error(pc.red(`error[E0002]: Invalid --jobs value: ${opts.jobs} (expected a positive integer)`));
    process.exitCode = 2;
    return;
  }
  const projectRoot = path.resolve(opts.project);
  let loaded;
  try {
    loaded = await loadConfig(projectRoot);
  } catch (err) {
    handleConfigFailure(err, projectRoot, opts.json, opts.locale);
    return;
  }

  const locale = resolveLocale(opts.locale, loaded.config.i18n.defaultLocale);
  const i18n = createI18n(locale, loaded.config.i18n.locales);

  let res: Awaited<ReturnType<typeof buildSite>> | undefined;
  try {
    res = await buildSite(projectRoot, {
      onStage: panel?.stage,
      outDir: opts.output,
      execute: opts.execute,
      noCache: !opts.cache,
      includeDrafts: opts.includeDrafts,
      compilerMode,
      jobs: parsedJobs,
      locale: opts.locale,
    });
  } finally {
    panel?.stop(res);
  }

  if (opts.json) {
    const rendered = res.diagnostics.diagnostics.map((d) => ({
      ...d,
      message: i18n.tDiagnostic(d.key, d.params, d.fallback_message),
    }));
    console.log(
      JSON.stringify(
        {
          schema_version: IR_V3_SCHEMA_VERSION,
          ok: res.ok,
          outDir: res.outDir,
          pages: res.pageCount,
          assets: res.assetCount,
          mathRenderer: res.mathRenderer,
          diagnostics: rendered,
        },
        null,
        2,
      ),
    );
  } else {
    for (const diag of res.diagnostics.diagnostics) {
      console.error(formatDiagnosticTerminal(diag, projectRoot, i18n));
    }
    if (res.ok && !panel) {
      console.log(
        pc.green(
          `build: ok (${res.pageCount} pages, ${res.assetCount} assets, math=${res.mathRenderer} -> ${res.outDir})`,
        ),
      );
    }
  }
  if (!panel || Number(process.exitCode) !== 130) process.exitCode = res.exitCode;
}

// ---------------------------------------------------------------------------
// `texel dev`
// ---------------------------------------------------------------------------
program
  .command('dev')
  .description('Start local live-reload dev server; style-only config edits skip texel-engine')
  .option('--project <path>', 'Project root directory', '.')
  .option('--host <host>', 'Bind host (loopback by default)', '127.0.0.1')
  .option('--port <port>', 'Bind port', '4173')
  .option('--output <dir>', 'Output directory override')
  .option('--execute', 'Execute explicitly trusted Jupyter notebooks', false)
  .option('--include-drafts', 'Include draft works and chapters', false)
  .option('--strict', 'Use strict compiler mode (overrides texel.config.ts compiler.mode)', false)
  .option('--loose', 'Use loose compiler mode (downgrade recoverable authoring errors to warnings)', false)
  .option('--locale <locale>', 'Override UI and diagnostic language')
  .action(
    async (opts: {
      project: string;
      host: string;
      port: string;
      output?: string;
      execute: boolean;
      includeDrafts: boolean;
      strict?: boolean;
      loose?: boolean;
      locale?: string;
    }) => {
      const compilerMode = resolveCompilerModeFlag(opts);
      if (compilerMode === 'conflict') {
        console.error(pc.red('error[E0002]: Cannot specify both --strict and --loose'));
        process.exitCode = 2;
        return;
      }
      const port = Number.parseInt(opts.port, 10);
      if (!Number.isFinite(port) || port < 0 || port > 65535) {
        console.error(pc.red(`error[E0002]: Invalid port: ${opts.port}`));
        process.exitCode = 2;
        return;
      }
      const running = await startDevServer(path.resolve(opts.project), {
        host: opts.host,
        port,
        outDir: opts.output,
        execute: opts.execute,
        includeDrafts: opts.includeDrafts,
        compilerMode,
        locale: opts.locale,
      });
      console.log(pc.cyan(`Texel dev server listening at ${running.url}`));
      const shutdown = () => {
        void running.close().then(() => process.exit(0));
      };
      process.once('SIGINT', shutdown);
      process.once('SIGTERM', shutdown);
    },
  );

// ---------------------------------------------------------------------------
// `texel preview`
// ---------------------------------------------------------------------------
program
  .command('preview')
  .description('Serve built static site over loopback HTTP with video Byte Range support')
  .option('--project <path>', 'Project root directory', '.')
  .option('--dir <dir>', 'Static directory override (defaults to texel.config.ts site.output)')
  .option('--host <host>', 'Bind host (loopback by default)', '127.0.0.1')
  .option('--port <port>', 'Bind port', '4173')
  .action(async (opts: { project: string; dir?: string; host: string; port: string }) => {
    const projectRoot = path.resolve(opts.project);
    let rootDir: string;
    if (opts.dir) {
      rootDir = path.resolve(projectRoot, opts.dir);
    } else {
      try {
        const loaded = await loadConfig(projectRoot);
        rootDir = path.resolve(projectRoot, loaded.config.site.output);
      } catch (err) {
        handleConfigFailure(err, projectRoot, false);
        return;
      }
    }
    if (!fs.existsSync(rootDir)) {
      console.error(
        pc.red(`error[E0002]: Output directory does not exist: ${rootDir}. Run \`texel build\` first.`),
      );
      process.exitCode = 2;
      return;
    }
    const port = Number.parseInt(opts.port, 10);
    if (!Number.isFinite(port) || port < 0 || port > 65535) {
      console.error(pc.red(`error[E0002]: Invalid port: ${opts.port}`));
      process.exitCode = 2;
      return;
    }
    const running = await startPreviewServer({ rootDir, host: opts.host, port });
    console.log(pc.green(`Texel preview server listening at ${running.url} (root: ${rootDir})`));
    const shutdown = () => {
      void running.close().then(() => process.exit(0));
    };
    process.once('SIGINT', shutdown);
    process.once('SIGTERM', shutdown);
  });

// ---------------------------------------------------------------------------
// `texel check`
// ---------------------------------------------------------------------------
program
  .command('check')
  .description('Validate config, frontmatter, structure, references, and bibliography without writing output')
  .option('--project <path>', 'Project root directory', '.')
  .option('--execute', 'Execute explicitly trusted Jupyter notebooks', false)
  .option('--no-cache', 'Bypass incremental caches')
  .option('--include-drafts', 'Include draft works and chapters', false)
  .option('--strict', 'Use strict compiler mode (overrides texel.config.ts compiler.mode)', false)
  .option('--loose', 'Use loose compiler mode (downgrade recoverable authoring errors to warnings)', false)
  .option('-j, --jobs <n>', 'Parallel compilation worker count (positive integer; 1 forces serial)')
  .option('--json', 'Emit machine-readable JSON diagnostics', false)
  .option('--locale <locale>', 'Override diagnostic language (zh-CN, en, ja, or custom)')
  .action(opts => runCheck(opts));

async function runCheck(opts: {
  project: string;
  execute: boolean;
  cache: boolean;
  includeDrafts: boolean;
  strict?: boolean;
  loose?: boolean;
  jobs?: string;
  json: boolean;
  locale?: string;
}, panel?: typeof import('./tui.js').diagnosticPanel) {
  const compilerMode = resolveCompilerModeFlag(opts);
  if (compilerMode === 'conflict') {
    console.error(pc.red('error[E0002]: Cannot specify both --strict and --loose'));
    process.exitCode = 2;
    return;
  }
  const parsedJobs = parseJobsFlag(opts.jobs);
  if (parsedJobs === 'invalid') {
    console.error(pc.red(`error[E0002]: Invalid --jobs value: ${opts.jobs} (expected a positive integer)`));
    process.exitCode = 2;
    return;
  }
  const projectRoot = path.resolve(opts.project);
  let loaded;
  try {
    loaded = await loadConfig(projectRoot);
  } catch (err) {
    handleConfigFailure(err, projectRoot, opts.json, opts.locale);
    return;
  }

  const locale = resolveLocale(opts.locale, loaded.config.i18n.defaultLocale);
  const i18n = createI18n(locale, loaded.config.i18n.locales);
  const engineCfg = extractEngineConfig({
    ...loaded.config,
    compiler: {
      mode: compilerMode ?? loaded.config.compiler.mode,
    },
    includeDrafts: loaded.config.includeDrafts || opts.includeDrafts,
  });

  const args = ['check', '--project', projectRoot, '--config-stdin', '--json'];
  if (opts.execute) args.push('--execute');
  if (!opts.cache) args.push('--no-cache');
  if (parsedJobs !== undefined) args.push('--jobs', String(parsedJobs));

  const res = await invokeEngine(args, engineCfg);
  if (panel) {
    if (Number(process.exitCode) !== 130) await panel(projectRoot, i18n, locale, res.diagnostics.diagnostics);
    return;
  }
  emitDiagnostics(res.ok, res.diagnostics.diagnostics, projectRoot, i18n, opts.json);
  process.exitCode = res.exitCode;
}

// ---------------------------------------------------------------------------
// `texel graph`
// ---------------------------------------------------------------------------
program
  .command('graph')
  .description('Compile knowledge graph data (graph.json) or query a local neighborhood subgraph')
  .option('--project <path>', 'Project root directory', '.')
  .option('--focus <id>', 'Focus qualified node ID for BFS local subgraph')
  .option('--depth <n>', 'Local BFS neighborhood depth (1-3)', '2')
  .option('--include-drafts', 'Include draft works and chapters', false)
  .option('--locale <locale>', 'Override diagnostic language')
  .action(
    async (opts: {
      project: string;
      focus?: string;
      depth: string;
      includeDrafts: boolean;
      locale?: string;
    }) => {
      const projectRoot = path.resolve(opts.project);
      let loaded;
      try {
        loaded = await loadConfig(projectRoot);
      } catch (err) {
        handleConfigFailure(err, projectRoot, false, opts.locale);
        return;
      }

      const locale = resolveLocale(opts.locale, loaded.config.i18n.defaultLocale);
      const i18n = createI18n(locale, loaded.config.i18n.locales);
      const engineCfg = extractEngineConfig({
        ...loaded.config,
        includeDrafts: loaded.config.includeDrafts || opts.includeDrafts,
      });

      const tmpIr = fs.mkdtempSync(path.join(os.tmpdir(), 'texel-graph-'));
      try {
        const res = await invokeEngine(
          ['compile', '--project', projectRoot, '--out-ir', tmpIr, '--config-stdin', '--json'],
          engineCfg,
        );
        if (!res.ok) {
          emitDiagnostics(false, res.diagnostics.diagnostics, projectRoot, i18n, false);
          process.exitCode = res.exitCode;
          return;
        }
        const graph: GraphV3 = JSON.parse(fs.readFileSync(path.join(tmpIr, 'graph.json'), 'utf8'));
        if (opts.focus) {
          const depth = Math.max(1, Math.min(3, Number.parseInt(opts.depth, 10) || 2));
          const sub = sliceLocalGraph(graph, opts.focus, depth);
          console.log(JSON.stringify(sub, null, 2));
        } else {
          console.log(JSON.stringify(graph, null, 2));
        }
      } finally {
        fs.rmSync(tmpIr, { recursive: true, force: true });
      }
    },
  );

// ---------------------------------------------------------------------------
// `texel format <file>` & `texel trust <notebook>`
// ---------------------------------------------------------------------------
program
  .command('format <file>')
  .description('Preview, check, or apply CJK/Latin spacing formatting to a Markdown file')
  .option('--project <path>', 'Project root directory', '.')
  .option('--check', 'Check formatting without modifying the file', false)
  .option('--write', 'Write formatted text back to the file', false)
  .action(async (file: string, opts: { project: string; check: boolean; write: boolean }) => {
    const args = ['format', '--project', path.resolve(opts.project), '--file', file];
    if (opts.check) args.push('--check');
    if (opts.write) args.push('--write');
    const res = await invokeEngine(args);
    if (res.stdout) process.stdout.write(res.stdout);
    if (res.stderr) process.stderr.write(res.stderr);
    process.exitCode = res.exitCode;
  });

program
  .command('trust <notebook>')
  .description('Explicitly record trust for a Jupyter notebook path before using `--execute`')
  .option('--project <path>', 'Project root directory', '.')
  .action(async (notebook: string, opts: { project: string }) => {
    const res = await invokeEngine(['trust', '--project', path.resolve(opts.project), notebook]);
    if (res.stdout) process.stdout.write(res.stdout);
    if (res.stderr) process.stderr.write(res.stderr);
    process.exitCode = res.exitCode;
  });

program.parseAsync(process.argv).catch((err: unknown) => {
  console.error(pc.red(err instanceof Error ? err.message : String(err)));
  process.exitCode = 2;
});

function runAuthorAction(fn: () => { dryRun: boolean; files: { relPath: string; action: string }[] }): void {
  try {
    const res = fn();
    const prefix = res.dryRun ? pc.yellow('[dry-run]') : pc.green('ok');
    for (const f of res.files) {
      console.log(`${prefix} ${f.action} ${f.relPath}`);
    }
  } catch (err) {
    console.error(pc.red(`error[E0002]: ${err instanceof Error ? err.message : String(err)}`));
    process.exitCode = 2;
  }
}

function handleConfigFailure(
  err: unknown,
  projectRoot: string,
  jsonMode: boolean,
  cliLocale?: string,
): void {
  const diag: EngineDiagnosticV3 =
    err instanceof ConfigError
      ? err.diagnostic
      : {
          code: 'E0002',
          severity: 'error',
          key: 'config_load_failed',
          fallback_message: err instanceof Error ? err.message : String(err),
        };
  const i18n = createI18n(resolveLocale(cliLocale));
  emitDiagnostics(false, [diag], projectRoot, i18n, jsonMode);
  process.exitCode = 2;
}

function emitDiagnostics(
  ok: boolean,
  diagnostics: EngineDiagnosticV3[],
  projectRoot: string,
  i18n: ReturnType<typeof createI18n>,
  jsonMode: boolean,
): void {
  if (jsonMode) {
    const localized = diagnostics.map((d) => ({
      ...d,
      message: i18n.tDiagnostic(d.key, d.params, d.fallback_message),
    }));
    console.log(
      JSON.stringify(
        {
          schema_version: IR_V3_SCHEMA_VERSION,
          ok,
          locale: i18n.locale,
          diagnostics: localized,
        },
        null,
        2,
      ),
    );
    return;
  }
  for (const d of diagnostics) {
    console.error(formatDiagnosticTerminal(d, projectRoot, i18n));
  }
  if (ok) {
    const warnCount = diagnostics.filter((d) => d.severity === 'warning').length;
    console.log(pc.green(`check: ok (${warnCount} warnings)`));
  }
}

function sliceLocalGraph(graph: GraphV3, focus: string, depth: number): GraphV3 & { truncated: boolean } {
  const adj = new Map<string, Set<string>>();
  for (const e of graph.edges) {
    if (e.kind === 'contains') continue;
    if (!adj.has(e.from)) adj.set(e.from, new Set());
    if (!adj.has(e.to)) adj.set(e.to, new Set());
    adj.get(e.from)!.add(e.to);
    adj.get(e.to)!.add(e.from);
  }
  const visited = new Set<string>();
  const queue: [string, number][] = [];
  if (graph.nodes.some((n) => n.id === focus)) {
    visited.add(focus);
    queue.push([focus, 0]);
  }
  let truncated = false;
  while (queue.length > 0) {
    const [cur, d] = queue.shift()!;
    if (d >= depth) continue;
    for (const next of adj.get(cur) ?? []) {
      if (visited.has(next)) continue;
      if (visited.size >= graph.max_local_nodes) {
        truncated = true;
        break;
      }
      visited.add(next);
      queue.push([next, d + 1]);
    }
  }
  return {
    schema_version: graph.schema_version,
    max_local_nodes: graph.max_local_nodes,
    nodes: graph.nodes.filter((n) => visited.has(n.id)),
    edges: graph.edges.filter((e) => e.kind !== 'contains' && visited.has(e.from) && visited.has(e.to)),
    backlinks: Object.fromEntries(Object.entries(graph.backlinks).filter(([k]) => visited.has(k))),
    truncated,
  };
}
