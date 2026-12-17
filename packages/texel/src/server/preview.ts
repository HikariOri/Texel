import fs from 'node:fs';
import http from 'node:http';
import type { AddressInfo } from 'node:net';
import path from 'node:path';

export interface PreviewServerOptions {
  /** Directory to serve static files from. */
  rootDir: string;
  /** Bind host (defaults to loopback `127.0.0.1`). */
  host?: string;
  /** Bind port (`0` selects an ephemeral OS port; defaults to `4173`). */
  port?: number;
  /** Optional custom route interceptor (used by `texel dev` for SSE + client script). */
  middleware?: (req: http.IncomingMessage, res: http.ServerResponse) => boolean;
  /** Optional HTML transformer (used by `texel dev` to inject live-reload client script). */
  transformHtml?: (html: string, reqPath: string) => string;
  /** Optional dynamic root resolver (used by `texel dev` if `outDir` changes). */
  getRootDir?: () => string;
}

export interface RunningPreviewServer {
  server: http.Server;
  host: string;
  port: number;
  url: string;
  close: () => Promise<void>;
}

const MIME_TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.htm': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.gif': 'image/gif',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.ttf': 'font/ttf',
  '.otf': 'font/otf',
  '.mp4': 'video/mp4',
  '.webm': 'video/webm',
  '.ogv': 'video/ogg',
  '.ogg': 'audio/ogg',
  '.mp3': 'audio/mpeg',
  '.wav': 'audio/wav',
  '.pdf': 'application/pdf',
  '.xml': 'application/xml; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
  '.map': 'application/json; charset=utf-8',
};

function mimeFor(filePath: string): string {
  const ext = path.extname(filePath).toLowerCase();
  return MIME_TYPES[ext] ?? 'application/octet-stream';
}

interface ByteRange {
  start: number;
  end: number;
}

/**
 * Parse a single HTTP `Range: bytes=...` header according to RFC 9110 §14.1.2.
 * Returns `'unsatisfiable'` when syntax is invalid or outside `[0, size - 1]`.
 */
export function parseSingleByteRange(header: string, size: number): ByteRange | 'unsatisfiable' | null {
  if (!header.startsWith('bytes=')) return null;
  const spec = header.slice('bytes='.length).trim();
  if (!spec || spec.includes(',')) return 'unsatisfiable';
  if (size <= 0) return 'unsatisfiable';

  const dash = spec.indexOf('-');
  if (dash < 0) return 'unsatisfiable';
  const startStr = spec.slice(0, dash).trim();
  const endStr = spec.slice(dash + 1).trim();

  if (startStr === '' && endStr === '') return 'unsatisfiable';

  if (startStr === '') {
    // Suffix range: bytes=-N
    if (!/^\d+$/.test(endStr)) return 'unsatisfiable';
    const suffix = Number.parseInt(endStr, 10);
    if (!Number.isFinite(suffix) || suffix <= 0) return 'unsatisfiable';
    const start = Math.max(0, size - suffix);
    return { start, end: size - 1 };
  }

  if (!/^\d+$/.test(startStr)) return 'unsatisfiable';
  const start = Number.parseInt(startStr, 10);
  if (!Number.isFinite(start) || start >= size) return 'unsatisfiable';

  if (endStr === '') {
    return { start, end: size - 1 };
  }

  if (!/^\d+$/.test(endStr)) return 'unsatisfiable';
  const end = Math.min(size - 1, Number.parseInt(endStr, 10));
  if (!Number.isFinite(end) || end < start) return 'unsatisfiable';
  return { start, end };
}

/**
 * Resolve a request URL pathname strictly inside `rootDir`, rejecting `..` traversal,
 * NUL bytes, and symlinks pointing outside `rootDir`.
 */
function resolveSafeFile(
  rootDir: string,
  urlPathname: string,
): { kind: 'file'; fullPath: string; stat: fs.Stats } | { kind: 'redirect'; location: string } | { kind: 'not_found' } | { kind: 'forbidden' } {
  let decoded: string;
  try {
    decoded = decodeURIComponent(urlPathname);
  } catch {
    return { kind: 'forbidden' };
  }
  if (decoded.includes('\0') || decoded.includes('\\')) {
    return { kind: 'forbidden' };
  }

  const segments = decoded.split('/').filter((s) => s.length > 0);
  for (const seg of segments) {
    if (seg === '..' || seg === '.') return { kind: 'forbidden' };
  }

  if (!fs.existsSync(rootDir)) return { kind: 'not_found' };
  const canonRoot = fs.realpathSync(rootDir);
  let candidate = path.resolve(canonRoot, ...segments);
  const rel = path.relative(canonRoot, candidate);
  if (rel.startsWith('..') || path.isAbsolute(rel)) {
    return { kind: 'forbidden' };
  }

  if (!fs.existsSync(candidate)) {
    return { kind: 'not_found' };
  }

  let stat = fs.lstatSync(candidate);
  if (stat.isSymbolicLink()) {
    const target = fs.realpathSync(candidate);
    const targetRel = path.relative(canonRoot, target);
    if (targetRel.startsWith('..') || path.isAbsolute(targetRel)) {
      return { kind: 'forbidden' };
    }
    candidate = target;
    stat = fs.statSync(candidate);
  }

  if (stat.isDirectory()) {
    if (!urlPathname.endsWith('/')) {
      return { kind: 'redirect', location: `${urlPathname}/` };
    }
    const indexPath = path.join(candidate, 'index.html');
    if (!fs.existsSync(indexPath)) return { kind: 'not_found' };
    const idxReal = fs.realpathSync(indexPath);
    const idxRel = path.relative(canonRoot, idxReal);
    if (idxRel.startsWith('..') || path.isAbsolute(idxRel)) {
      return { kind: 'forbidden' };
    }
    return { kind: 'file', fullPath: idxReal, stat: fs.statSync(idxReal) };
  }

  const realFile = fs.realpathSync(candidate);
  const realRel = path.relative(canonRoot, realFile);
  if (realRel.startsWith('..') || path.isAbsolute(realRel)) {
    return { kind: 'forbidden' };
  }
  return { kind: 'file', fullPath: realFile, stat };
}

/**
 * Start a loopback static preview HTTP server with full HTTP Byte Range support
 * (enabling smooth local `<video>` seeking) and strict path traversal protection.
 */
export function startPreviewServer(opts: PreviewServerOptions): Promise<RunningPreviewServer> {
  const host = opts.host ?? '127.0.0.1';
  const port = opts.port ?? 4173;
  const resolveRoot = opts.getRootDir ?? (() => path.resolve(opts.rootDir));

  const server = http.createServer((req, res) => {
    if (opts.middleware && opts.middleware(req, res)) {
      return;
    }

    const method = (req.method ?? 'GET').toUpperCase();
    if (method !== 'GET' && method !== 'HEAD') {
      res.writeHead(405, { 'Content-Type': 'text/plain; charset=utf-8', Allow: 'GET, HEAD' });
      res.end('Method Not Allowed');
      return;
    }

    const rawUrl = req.url ?? '/';
    const parsedUrl = new URL(rawUrl, `http://${host}`);
    const rootDir = resolveRoot();
    const resolved = resolveSafeFile(rootDir, parsedUrl.pathname);

    if (resolved.kind === 'forbidden') {
      res.writeHead(403, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end('Forbidden');
      return;
    }
    if (resolved.kind === 'not_found') {
      res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end('Not Found');
      return;
    }
    if (resolved.kind === 'redirect') {
      res.writeHead(301, { Location: resolved.location });
      res.end();
      return;
    }

    const { fullPath, stat } = resolved;
    const contentType = mimeFor(fullPath);
    const isHtml = contentType.startsWith('text/html');

    // In dev mode, HTML files can be transformed in memory (e.g. injecting live-reload script)
    if (isHtml && opts.transformHtml) {
      const rawHtml = fs.readFileSync(fullPath, 'utf8');
      const transformed = opts.transformHtml(rawHtml, parsedUrl.pathname);
      const buf = Buffer.from(transformed, 'utf8');
      res.writeHead(200, {
        'Content-Type': contentType,
        'Content-Length': String(buf.byteLength),
        'Cache-Control': 'no-store',
        'X-Content-Type-Options': 'nosniff',
      });
      if (method === 'HEAD') res.end();
      else res.end(buf);
      return;
    }

    const rangeHeader = req.headers.range;
    if (rangeHeader) {
      const parsedRange = parseSingleByteRange(rangeHeader, stat.size);
      if (parsedRange === 'unsatisfiable') {
        res.writeHead(416, {
          'Content-Range': `bytes */${stat.size}`,
          'Accept-Ranges': 'bytes',
        });
        res.end();
        return;
      }
      if (parsedRange) {
        const chunkLength = parsedRange.end - parsedRange.start + 1;
        res.writeHead(206, {
          'Content-Type': contentType,
          'Content-Range': `bytes ${parsedRange.start}-${parsedRange.end}/${stat.size}`,
          'Content-Length': String(chunkLength),
          'Accept-Ranges': 'bytes',
          'Cache-Control': 'no-cache',
          'X-Content-Type-Options': 'nosniff',
        });
        if (method === 'HEAD') {
          res.end();
          return;
        }
        const stream = fs.createReadStream(fullPath, {
          start: parsedRange.start,
          end: parsedRange.end,
        });
        stream.on('error', () => {
          if (!res.headersSent) res.writeHead(500);
          res.end();
        });
        stream.pipe(res);
        return;
      }
    }

    res.writeHead(200, {
      'Content-Type': contentType,
      'Content-Length': String(stat.size),
      'Accept-Ranges': 'bytes',
      'Cache-Control': 'no-cache',
      'X-Content-Type-Options': 'nosniff',
    });
    if (method === 'HEAD') {
      res.end();
      return;
    }
    const stream = fs.createReadStream(fullPath);
    stream.on('error', () => {
      if (!res.headersSent) res.writeHead(500);
      res.end();
    });
    stream.pipe(res);
  });

  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(port, host, () => {
      server.removeListener('error', reject);
      const addr = server.address() as AddressInfo;
      const actualPort = addr.port;
      const displayHost = host.includes(':') ? `[${host}]` : host;
      resolve({
        server,
        host,
        port: actualPort,
        url: `http://${displayHost}:${actualPort}/`,
        close: () =>
          new Promise<void>((done) => {
            server.close(() => done());
            server.closeAllConnections?.();
          }),
      });
    });
  });
}
