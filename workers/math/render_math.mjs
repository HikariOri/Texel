/**
 * Offline build-time math precompilation worker for Texel (`math.mode = "static"`).
 *
 * Reads one JSON request from stdin and writes one deterministic JSON response to stdout:
 * - renderer === "mathjax": outputs self-contained inline `<svg>...</svg>` (`fontCache: "none"`).
 * - renderer === "katex":   outputs static KaTeX HTML + MathML (`katex.renderToString`).
 *
 * Zero network access; reuses the repository's locked `mathjax@4.1.3` and `katex@0.19.1`.
 */
import path from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const require = createRequire(import.meta.url);

async function readStdinUtf8() {
  const chunks = [];
  for await (const chunk of process.stdin) {
    chunks.push(typeof chunk === 'string' ? Buffer.from(chunk, 'utf8') : chunk);
  }
  return Buffer.concat(chunks).toString('utf8');
}

async function renderMathJaxBatch(items, rawMacros, font) {
  const MathJax = require('mathjax');
  const fontRequire = font === 'newcm' ? createRequire(require.resolve('mathjax')) : require;
  const macros = Object.create(null);
  for (const [k, v] of Object.entries(rawMacros || {})) {
    macros[k] = v;
  }

  await MathJax.init({
    loader: {
      require: (file) =>
        import(pathToFileURL(path.isAbsolute(file) ? file : fontRequire.resolve(file)).href),
      load: [
        'input/tex-base',
        '[tex]/ams',
        '[tex]/newcommand',
        '[tex]/configmacros',
        'output/svg',
      ],
    },
    tex: {
      packages: ['base', 'ams', 'newcommand', 'configmacros'],
      tags: 'none',
      macros,
    },
    output: {
      font: font === 'newcm' ? 'mathjax-newcm' : 'mathjax-tex',
    },
    svg: {
      fontCache: 'none',
      linebreaks: { inline: false },
    },
  });

  const adaptor = MathJax.startup.adaptor;
  const results = Object.create(null);

  for (const item of items) {
    try {
      if (typeof MathJax.texReset === 'function') {
        MathJax.texReset();
      }
      const node = await MathJax.tex2svgPromise(String(item.tex || ''), {
        display: Boolean(item.display),
      });
      const outer = adaptor.outerHTML(node);
      if (outer.includes('data-mml-node="merror"')) {
        const errMatch = outer.match(/data-mml-node="merror"[^>]*>([\s\S]*?)<\/g>/);
        const titleMatch = outer.match(/<title>([^<]+)<\/title>/);
        const detail = titleMatch ? titleMatch[1] : (errMatch ? 'MathJax TeX error' : 'MathJax TeX error');
        results[item.key] = { ok: false, error: detail };
        continue;
      }
      const svgMatch = outer.match(/<svg[\s\S]*<\/svg>/);
      if (!svgMatch) {
        results[item.key] = { ok: false, error: 'MathJax produced no <svg> element' };
        continue;
      }
      results[item.key] = { ok: true, html: svgMatch[0] };
    } catch (err) {
      results[item.key] = {
        ok: false,
        error: err && err.message ? err.message : String(err),
      };
    }
  }
  return results;
}

function renderKatexBatch(items, strict, rawMacros) {
  const katex = require('katex');
  const baseMacros = Object.create(null);
  for (const [k, v] of Object.entries(rawMacros || {})) {
    baseMacros['\\' + k] = v;
  }

  const results = Object.create(null);
  for (const item of items) {
    try {
      const macros = Object.assign({}, baseMacros);
      const html = katex.renderToString(String(item.tex || ''), {
        displayMode: Boolean(item.display),
        trust: false,
        strict: strict ? 'error' : 'ignore',
        maxExpand: 1000,
        throwOnError: true,
        macros,
      });
      results[item.key] = { ok: true, html };
    } catch (err) {
      results[item.key] = {
        ok: false,
        error: err && err.message ? err.message : String(err),
      };
    }
  }
  return results;
}

async function main() {
  const raw = await readStdinUtf8();
  const req = JSON.parse(raw);
  if (!req || req.schema_version !== 1 || !Array.isArray(req.items)) {
    throw new Error('Invalid math worker request payload');
  }
  const renderer = req.renderer === 'katex' ? 'katex' : 'mathjax';
  const results =
    renderer === 'katex'
      ? renderKatexBatch(req.items, req.strict !== false, req.macros || {})
      : await renderMathJaxBatch(req.items, req.macros || {}, req.font);

  process.stdout.write(JSON.stringify({ schema_version: 1, results }));
}

main().catch((err) => {
  process.stderr.write((err && err.stack ? err.stack : String(err)) + '\n');
  process.exit(1);
});
