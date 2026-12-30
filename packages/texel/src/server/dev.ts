import fs from 'node:fs';
import type http from 'node:http';
import path from 'node:path';
import pc from 'picocolors';
import { ConfigError, extractEngineConfig, loadConfig } from '../config.js';
import { createI18n, formatDiagnosticTerminal, resolveLocale } from '../i18n.js';
import { buildSite, renderSiteFromIr } from '../ssg/build.js';
import type { CompilerMode, EngineDiagnosticV3, ResolvedTexelConfig } from '../types.js';
import { startPreviewServer, type RunningPreviewServer } from './preview.js';

export interface DevServerOptions {
  host?: string;
  port?: number;
  outDir?: string;
  execute?: boolean;
  includeDrafts?: boolean;
  compilerMode?: CompilerMode;
  locale?: string;
  debounceMs?: number;
  quiet?: boolean;
  onBuild?: (event: DevBuildEvent) => void;
}

export interface DevBuildEvent {
  buildId: number;
  ok: boolean;
  mode: 'full' | 'style';
  durationMs: number;
  pageCount: number;
  diagnostics: { code: string; severity: string; message: string; file?: string; line?: number }[];
}

export interface RunningDevServer {
  url: string;
  host: string;
  port: number;
  getStats: () => {
    buildId: number;
    engineRuns: number;
    styleOnlyRuns: number;
    lastBuild: DevBuildEvent | null;
  };
  triggerRebuild: (changedFiles?: string[]) => Promise<DevBuildEvent>;
  close: () => Promise<void>;
}

const CONFIG_BASENAMES = new Set([
  'texel.config.ts',
  'texel.config.mts',
  'texel.config.js',
  'texel.config.mjs',
]);

const IGNORED_DIRS = new Set(['.git', '.texel', 'node_modules']);

const DEV_HMR_CLIENT_JS = `(function(){
  if (typeof EventSource === 'undefined') return;
  var overlayId = 'tx-dev-error-overlay';
  function removeOverlay() {
    var el = document.getElementById(overlayId);
    if (el) el.remove();
  }
  function showOverlay(diags) {
    removeOverlay();
    var box = document.createElement('div');
    box.id = overlayId;
    box.setAttribute('role', 'alert');
    box.style.cssText = 'position:fixed;inset:16px;z-index:2147483647;background:rgba(15,23,42,0.96);color:#f8fafc;padding:24px;border-radius:12px;overflow:auto;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:13px;line-height:1.6;box-shadow:0 20px 50px rgba(0,0,0,0.45);';
    var header = document.createElement('div');
    header.style.cssText = 'display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;border-bottom:1px solid #334155;padding-bottom:12px;';
    var title = document.createElement('strong');
    title.textContent = 'Texel Dev Build Error';
    title.style.cssText = 'color:#f87171;font-size:15px;';
    var closeBtn = document.createElement('button');
    closeBtn.type = 'button';
    closeBtn.textContent = 'Dismiss';
    closeBtn.style.cssText = 'background:#334155;color:#f8fafc;border:none;border-radius:6px;padding:4px 10px;cursor:pointer;';
    closeBtn.onclick = removeOverlay;
    header.append(title, closeBtn);
    box.appendChild(header);
    var list = document.createElement('ul');
    list.style.cssText = 'list-style:none;padding:0;margin:0;display:grid;gap:12px;';
    (diags || []).forEach(function(d) {
      var li = document.createElement('li');
      li.style.cssText = 'background:#1e293b;padding:12px;border-left:4px solid #ef4444;border-radius:6px;';
      var loc = d.file ? (' (' + d.file + (d.line ? ':' + d.line : '') + ')') : '';
      li.textContent = '[' + d.code + '] ' + d.message + loc;
      list.appendChild(li);
    });
    box.appendChild(list);
    document.body.appendChild(box);
  }
  var es = new EventSource('/__texel_hmr');
  es.onmessage = function(ev) {
    try {
      var msg = JSON.parse(ev.data);
      if (msg.type === 'reload') {
        removeOverlay();
        window.location.reload();
      } else if (msg.type === 'error') {
        showOverlay(msg.diagnostics);
      }
    } catch (_) {}
  };
})();
`;

function injectDevClient(html: string): string {
  // Relax ONLY `connect-src 'none'` -> `connect-src 'self'` in-memory for SSE EventSource;
  // GitHub tab pages already permit same-origin requests.
  let out = html
    .replace(/connect-src &#x27;none&#x27;/g, "connect-src &#x27;self&#x27;")
    .replace(/connect-src 'none'/g, "connect-src 'self'");
  const scriptTag = '<script defer src="/__texel_hmr_client.js"></script>';
  if (out.includes('</body>')) {
    out = out.replace('</body>', `${scriptTag}</body>`);
  } else {
    out += scriptTag;
  }
  return out;
}

/**
 * Start the Texel v2 development server (`texel dev`):
 * - Performs an initial two-stage build (`texel-engine` -> React 19 SSG).
 * - Watches `texel.config.ts` and content/asset directories with debouncing.
 * - Frontend-only config edits (`theme.*`, `site.*`, `i18n.*`, `math.renderer/mode/font`)
 *   bypass `texel-engine` and re-render directly from `.texel/ir/` in milliseconds.
 * - Broadcasts SSE live-reload or error overlay events to connected browsers while
 *   preserving the last known good `dist/` on build failures.
 */
export async function startDevServer(
  projectRoot: string,
  opts: DevServerOptions = {},
): Promise<RunningDevServer> {
  const absRoot = path.resolve(projectRoot);
  const irDir = path.join(absRoot, '.texel', 'ir');
  const debounceMs = opts.debounceMs ?? 120;
  const log = (msg: string) => {
    if (!opts.quiet) console.log(msg);
  };

  let currentOutDir = path.resolve(absRoot, opts.outDir ?? 'dist');
  let lastEngineConfigJson: string | null = null;
  let buildId = 0;
  let engineRuns = 0;
  let styleOnlyRuns = 0;
  let lastBuild: DevBuildEvent | null = null;
  let lastErrorPayload: { type: 'error'; diagnostics: DevBuildEvent['diagnostics'] } | null = null;

  const sseClients = new Set<http.ServerResponse>();

  function broadcast(payload: unknown): void {
    const frame = `data: ${JSON.stringify(payload)}\n\n`;
    for (const res of sseClients) {
      try {
        res.write(frame);
      } catch {
        sseClients.delete(res);
      }
    }
  }

  function formatDiagList(
    diags: EngineDiagnosticV3[],
    i18n: ReturnType<typeof createI18n>,
  ): DevBuildEvent['diagnostics'] {
    return diags.map((d) => ({
      code: d.code,
      severity: d.severity,
      message: i18n.tDiagnostic(d.key, d.params, d.fallback_message),
      file: d.primary?.file,
      line: d.primary?.position?.line,
    }));
  }

  function resolveConfigWithOverrides(base: ResolvedTexelConfig): ResolvedTexelConfig {
    return {
      ...base,
      compiler: {
        mode: opts.compilerMode ?? base.compiler.mode,
      },
      site: {
        ...base.site,
        output: opts.outDir ?? base.site.output,
      },
      includeDrafts: base.includeDrafts || Boolean(opts.includeDrafts),
    };
  }

  async function executeBuild(changedRelPaths: string[] | null): Promise<DevBuildEvent> {
    const start = performance.now();
    buildId += 1;
    const currentId = buildId;

    const isConfigOnlyChange =
      changedRelPaths !== null &&
      changedRelPaths.length > 0 &&
      changedRelPaths.every(p => CONFIG_BASENAMES.has(p) || /^themes?(?:\/[^/]+)*\.(?:[cm]?[jt]sx?|css|png|jpe?g|webp|gif|woff2?)$/.test(p));

    let loaded;
    try {
      loaded = await loadConfig(absRoot);
    } catch (err) {
      const diag: EngineDiagnosticV3 =
        err instanceof ConfigError
          ? err.diagnostic
          : {
              code: 'E0002',
              severity: 'error',
              key: 'config_load_failed',
              fallback_message: err instanceof Error ? err.message : String(err),
            };
      const i18n = createI18n(resolveLocale(opts.locale));
      if (!opts.quiet) console.error(formatDiagnosticTerminal(diag, absRoot, i18n));
      const formatted = formatDiagList([diag], i18n);
      const evt: DevBuildEvent = {
        buildId: currentId,
        ok: false,
        mode: 'full',
        durationMs: Math.round(performance.now() - start),
        pageCount: 0,
        diagnostics: formatted,
      };
      lastBuild = evt;
      lastErrorPayload = { type: 'error', diagnostics: formatted };
      broadcast(lastErrorPayload);
      opts.onBuild?.(evt);
      return evt;
    }

    const config = resolveConfigWithOverrides(loaded.config);
    currentOutDir = path.resolve(absRoot, config.site.output);
    const locale = resolveLocale(opts.locale, config.i18n.defaultLocale);
    const i18n = createI18n(locale, config.i18n.locales);
    const nextEngineConfigJson = JSON.stringify(extractEngineConfig(config));

    const canSkipEngine =
      isConfigOnlyChange &&
      lastEngineConfigJson !== null &&
      nextEngineConfigJson === lastEngineConfigJson &&
      fs.existsSync(path.join(irDir, 'site-ir.json'));

    try {
      const mode: 'full' | 'style' = canSkipEngine ? 'style' : 'full';
      const result = canSkipEngine
        ? await renderSiteFromIr(absRoot, config, irDir, {
            outDir: config.site.output,
            locale,
          })
        : await buildSite(absRoot, {
            outDir: config.site.output,
            execute: opts.execute,
            includeDrafts: opts.includeDrafts,
            compilerMode: config.compiler.mode,
            locale,
          });

      if (canSkipEngine) {
        styleOnlyRuns += 1;
      } else {
        engineRuns += 1;
      }

      const durationMs = Math.round(performance.now() - start);
      const formatted = formatDiagList(result.diagnostics.diagnostics, i18n);

      if (!result.ok) {
        if (!opts.quiet) {
          for (const d of result.diagnostics.diagnostics) {
            console.error(formatDiagnosticTerminal(d, absRoot, i18n));
          }
        }
        const evt: DevBuildEvent = {
          buildId: currentId,
          ok: false,
          mode,
          durationMs,
          pageCount: 0,
          diagnostics: formatted,
        };
        lastBuild = evt;
        lastErrorPayload = { type: 'error', diagnostics: formatted };
        broadcast(lastErrorPayload);
        opts.onBuild?.(evt);
        return evt;
      }

      if (!opts.quiet && result.diagnostics.diagnostics.length > 0) {
        for (const d of result.diagnostics.diagnostics) {
          console.error(formatDiagnosticTerminal(d, absRoot, i18n));
        }
      }

      lastEngineConfigJson = nextEngineConfigJson;
      lastErrorPayload = null;
      const evt: DevBuildEvent = {
        buildId: currentId,
        ok: true,
        mode,
        durationMs,
        pageCount: result.pageCount,
        diagnostics: formatted,
      };
      lastBuild = evt;
      log(
        mode === 'style'
          ? pc.cyan(`[dev] style-only rebuild: ${result.pageCount} pages in ${durationMs}ms (skipped texel-engine)`)
          : pc.green(`[dev] built ${result.pageCount} pages in ${durationMs}ms`),
      );
      if (currentId > 1) {
        broadcast({ type: 'reload', mode, durationMs, buildId: currentId });
      }
      opts.onBuild?.(evt);
      return evt;
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (!opts.quiet) console.error(pc.red(`[dev] build error: ${msg}`));
      const formatted = [{ code: 'E0002', severity: 'error', message: msg }];
      const evt: DevBuildEvent = {
        buildId: currentId,
        ok: false,
        mode: canSkipEngine ? 'style' : 'full',
        durationMs: Math.round(performance.now() - start),
        pageCount: 0,
        diagnostics: formatted,
      };
      lastBuild = evt;
      lastErrorPayload = { type: 'error', diagnostics: formatted };
      broadcast(lastErrorPayload);
      opts.onBuild?.(evt);
      return evt;
    }
  }

  // Serialized rebuild queue so rapid saves never race
  let building = false;
  let pendingChanges: Set<string> | null = null;
  let pendingResolvers: ((evt: DevBuildEvent) => void)[] = [];

  async function queueRebuild(files: string[]): Promise<DevBuildEvent> {
    if (building) {
      if (!pendingChanges) pendingChanges = new Set();
      for (const f of files) pendingChanges.add(f);
      return new Promise((resolve) => pendingResolvers.push(resolve));
    }

    building = true;
    let evt = await executeBuild(files);
    while (pendingChanges && pendingChanges.size > 0) {
      const nextFiles = Array.from(pendingChanges);
      const resolvers = pendingResolvers;
      pendingChanges = null;
      pendingResolvers = [];
      evt = await executeBuild(nextFiles);
      for (const r of resolvers) r(evt);
    }
    building = false;
    return evt;
  }

  // Initial build before accepting HTTP requests
  await executeBuild(null);

  // Start HTTP preview server with SSE endpoint & live-reload HTML injection
  const preview: RunningPreviewServer = await startPreviewServer({
    rootDir: currentOutDir,
    getRootDir: () => currentOutDir,
    host: opts.host ?? '127.0.0.1',
    port: opts.port ?? 4173,
    middleware: (req, res) => {
      const reqPath = new URL(req.url ?? '/', 'http://127.0.0.1').pathname;
      if (reqPath === '/__texel_hmr_client.js') {
        const buf = Buffer.from(DEV_HMR_CLIENT_JS, 'utf8');
        res.writeHead(200, {
          'Content-Type': 'application/javascript; charset=utf-8',
          'Content-Length': String(buf.byteLength),
          'Cache-Control': 'no-store',
        });
        res.end(buf);
        return true;
      }
      if (reqPath === '/__texel_hmr') {
        res.writeHead(200, {
          'Content-Type': 'text/event-stream',
          'Cache-Control': 'no-cache',
          Connection: 'keep-alive',
        });
        res.write(`data: ${JSON.stringify({ type: 'connected', buildId })}\n\n`);
        if (lastErrorPayload) {
          res.write(`data: ${JSON.stringify(lastErrorPayload)}\n\n`);
        }
        sseClients.add(res);
        req.on('close', () => {
          sseClients.delete(res);
        });
        return true;
      }
      return false;
    },
    transformHtml: (html) => injectDevClient(html),
  });

  // Cross-platform per-directory file watcher
  const watchers = new Map<string, fs.FSWatcher>();
  const stagedChanges = new Set<string>();
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  let closed = false;

  function isIgnoredPath(fullPath: string): boolean {
    const rel = path.relative(absRoot, fullPath).replace(/\\/g, '/');
    if (!rel || rel.startsWith('..')) return false;
    const outRel = path.relative(absRoot, currentOutDir).replace(/\\/g, '/');
    if (outRel && !outRel.startsWith('..') && (rel === outRel || rel.startsWith(`${outRel}/`))) {
      return true;
    }
    const segs = rel.split('/');
    for (const seg of segs) {
      if (IGNORED_DIRS.has(seg)) return true;
      if (seg.includes('.texel-ssg-staging-') || seg.includes('.texel-ssg-backup-')) return true;
    }
    return false;
  }

  function scheduleFileEvent(fullPath: string): void {
    if (closed || isIgnoredPath(fullPath)) return;
    const rel = path.relative(absRoot, fullPath).replace(/\\/g, '/');
    if (!rel || rel.startsWith('..')) return;

    // Watch any newly created subdirectories automatically
    try {
      if (fs.existsSync(fullPath) && fs.statSync(fullPath).isDirectory()) {
        watchTree(fullPath);
        return;
      }
    } catch {
      /* file may be mid-rename */
    }

    stagedChanges.add(rel);
    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      debounceTimer = null;
      const batch = Array.from(stagedChanges);
      stagedChanges.clear();
      if (batch.length > 0 && !closed) {
        void queueRebuild(batch);
      }
    }, debounceMs);
  }

  function watchTree(dir: string): void {
    if (closed || watchers.has(dir) || isIgnoredPath(dir)) return;
    try {
      const watcher = fs.watch(dir, (_eventType, filename) => {
        if (!filename) return;
        const full = path.join(dir, filename.toString());
        scheduleFileEvent(full);
      });
      watcher.on('error', () => {
        watcher.close();
        watchers.delete(dir);
      });
      watchers.set(dir, watcher);

      for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
        if (entry.isDirectory()) {
          watchTree(path.join(dir, entry.name));
        }
      }
    } catch {
      /* directory may not exist or be unreadable */
    }
  }

  watchTree(absRoot);

  return {
    url: preview.url,
    host: preview.host,
    port: preview.port,
    getStats: () => ({
      buildId,
      engineRuns,
      styleOnlyRuns,
      lastBuild,
    }),
    triggerRebuild: (changedFiles) => queueRebuild(changedFiles ?? ['books/']),
    close: async () => {
      closed = true;
      if (debounceTimer) {
        clearTimeout(debounceTimer);
        debounceTimer = null;
      }
      for (const w of watchers.values()) {
        try {
          w.close();
        } catch {
          /* ignore */
        }
      }
      watchers.clear();
      for (const res of sseClients) {
        try {
          res.end();
        } catch {
          /* ignore */
        }
      }
      sseClients.clear();
      await preview.close();
    },
  };
}
