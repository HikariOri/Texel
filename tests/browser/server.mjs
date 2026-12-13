import http from 'node:http';
import { readFile, realpath } from 'node:fs/promises';
import path from 'node:path';
const root = await realpath('.');
const types = {'.html':'text/html', '.js':'text/javascript', '.mjs':'text/javascript', '.css':'text/css', '.woff2':'font/woff2', '.woff':'font/woff', '.svg':'image/svg+xml'};
http.createServer(async (req, res) => {
  try {
    const file = await realpath(path.join(root, decodeURIComponent(new URL(req.url, 'http://localhost').pathname)));
    const relative = path.relative(root, file);
    if (relative.startsWith('..') || path.isAbsolute(relative)) throw Error('outside root');
    res.setHeader('Content-Type', types[path.extname(file)] || 'application/octet-stream');
    res.end(await readFile(file));
  } catch { res.writeHead(404).end(); }
}).listen(18765, '127.0.0.1');
