import katexBundled from 'katex';
import '../types';

export function resolveHrefFromRoot(rootHref: string): string {
  const prefix = document.body.dataset.rootPrefix || '.';
  if (!rootHref) return '#';
  if (prefix === '.') return rootHref;
  return `${prefix}/${rootHref}`;
}

export function populateRichPreview(
  container: HTMLElement,
  richHtml: string | undefined,
  fallbackText: string | undefined,
  stripLinks: boolean,
): boolean {
  container.textContent = '';
  if (richHtml) {
    const parsed = new DOMParser().parseFromString(richHtml, 'text/html');
    parsed.body.querySelectorAll('script').forEach((s) => s.remove());
    parsed.body.querySelectorAll<HTMLImageElement>('img[data-tx-asset]').forEach((img) => {
      img.setAttribute('src', resolveHrefFromRoot(img.dataset.txAsset || ''));
    });
    parsed.body.querySelectorAll<HTMLVideoElement>('video[data-tx-asset]').forEach((vid) => {
      vid.setAttribute('src', resolveHrefFromRoot(vid.dataset.txAsset || ''));
      if (vid.dataset.txPoster) {
        vid.setAttribute('poster', resolveHrefFromRoot(vid.dataset.txPoster));
      }
    });
    if (stripLinks) {
      parsed.body.querySelectorAll('a').forEach((a) => {
        const span = parsed.createElement('span');
        span.className = 'tx-ref-plain';
        while (a.firstChild) span.appendChild(a.firstChild);
        a.parentNode?.replaceChild(span, a);
      });
    }
    while (parsed.body.firstChild) {
      container.appendChild(parsed.body.firstChild);
    }
    return container.childNodes.length > 0;
  }
  if (fallbackText) {
    container.textContent = fallbackText;
    return true;
  }
  return false;
}

function showMathError(el: HTMLElement, message: string, tex: string): void {
  el.textContent = '';
  el.classList.add('tx-math-error');
  const msg = document.createElement('span');
  msg.className = 'tx-math-error-msg';
  msg.textContent = `TeX render error: ${message}`;
  const src = document.createElement('code');
  src.className = 'tx-math-error-src';
  src.textContent = tex;
  const loc = document.createElement('span');
  loc.className = 'tx-math-error-loc';
  loc.textContent = `${el.dataset.source || ''} [${el.dataset.span || ''}]`;
  el.appendChild(msg);
  el.appendChild(src);
  el.appendChild(loc);
}

function loadScript(src: string): Promise<void> {
  return new Promise((resolve, reject) => {
    const s = document.createElement('script');
    s.src = src;
    s.onload = () => resolve();
    s.onerror = () => reject(new Error(`Failed to load ${src}`));
    document.head.appendChild(s);
  });
}

function renderKatex(nodes: HTMLElement[], strict: boolean, rawMacros: Record<string, string>): number {
  const baseMacros: Record<string, string> = Object.create(null);
  Object.keys(rawMacros).forEach((key) => {
    baseMacros[`\\${key}`] = rawMacros[key];
  });
  const katexApi = window.katex ?? katexBundled;
  let errorCount = 0;
  nodes.forEach((el) => {
    const tex = el.dataset.tex || '';
    const displayMode = el.dataset.display === 'true';
    try {
      katexApi.render(tex, el, {
        displayMode,
        trust: false,
        strict: strict ? 'error' : 'ignore',
        maxExpand: 1000,
        throwOnError: true,
        macros: { ...baseMacros },
      });
    } catch (err) {
      errorCount += 1;
      showMathError(el, err instanceof Error ? err.message : String(err), tex);
    }
  });
  return errorCount;
}

let mathJaxReadyPromise: Promise<void> | null = null;

function ensureMathJax(rawMacros: Record<string, string>): Promise<void> {
  if (mathJaxReadyPromise) return mathJaxReadyPromise;
  const localSrc = document.body.dataset.mathjaxSrc?.trim() || '';
  const mjBase = 'https://cdn.jsdelivr.net/npm/mathjax@4.1.3';
  const fontName = document.body.dataset.mathFont === 'newcm' ? 'mathjax-newcm' : 'mathjax-tex';
  const mjFontBase =
    fontName === 'mathjax-newcm'
      ? 'https://cdn.jsdelivr.net/npm/@mathjax/mathjax-newcm-font@4.1.3'
      : 'https://cdn.jsdelivr.net/npm/@mathjax/mathjax-tex-font@4.1.3';
  const mjMacros: Record<string, string> = {};
  Object.keys(rawMacros).forEach((key) => {
    mjMacros[key] = rawMacros[key];
  });

  const localDir = localSrc ? localSrc.replace(/\/[^/]*$/, '') : '';
  window.MathJax = {
    ...(localSrc
      ? {
          loader: {
            paths: {
              mathjax: localDir,
              'mathjax-tex': localDir,
            },
          },
          output: { font: 'mathjax-tex' },
        }
      : {
          loader: {
            load: ['input/tex-base', '[tex]/ams', '[tex]/newcommand', '[tex]/configmacros', 'output/svg', 'ui/menu'],
            paths: {
              mathjax: mjBase,
              [fontName]: mjFontBase,
            },
          },
          output: { font: fontName },
        }),
    tex: {
      ...(localSrc ? {} : { packages: ['base', 'ams', 'newcommand', 'configmacros'] }),
      tags: 'none',
      macros: mjMacros,
      inlineMath: [['\\(', '\\)']],
      displayMath: [['\\[', '\\]']],
    },
    options: {
      enableMenu: !localSrc,
      ignoreHtmlClass: '.*',
      processHtmlClass: 'tx-math',
      menuOptions: {
        settings: {
          renderer: 'SVG',
          enrich: false,
          collapsible: false,
          speech: false,
          braille: false,
          assistiveMml: false,
        },
      },
    },
    startup: {
      typeset: false,
      ready() {
        try {
          const mj = window.MathJax as Record<string, any>;
          const svgMath = mj?._?.output?.svg?.Wrappers?.math?.SvgMath;
          if (svgMath?.styles) {
            delete svgMath.styles['@font-face /* zero */'];
          }
        } catch {
          /* ignore */
        }
        window.MathJax?.startup?.defaultReady?.();
      },
    },
  };

  mathJaxReadyPromise = loadScript(localSrc || `${mjBase}/startup.js`).then(() => window.MathJax?.startup?.promise);
  return mathJaxReadyPromise;
}

async function renderMathJax(nodes: HTMLElement[], rawMacros: Record<string, string>): Promise<number> {
  let errorCount = 0;
  try {
    await ensureMathJax(rawMacros);
  } catch (err) {
    nodes.forEach((el) => {
      errorCount += 1;
      showMathError(el, err instanceof Error ? err.message : String(err), el.dataset.tex || '');
    });
    return errorCount;
  }
  for (const el of nodes) {
    const tex = el.dataset.tex || '';
    const displayMode = el.dataset.display === 'true';
    try {
      window.MathJax?.texReset?.();
      el.textContent = displayMode ? `\\[${tex}\\]` : `\\(${tex}\\)`;
      await window.MathJax?.typesetPromise?.([el]);
      if (el.querySelector('[data-mml-node="merror"]') || !el.querySelector('mjx-container')) {
        errorCount += 1;
        showMathError(el, 'MathJax TeX error', tex);
      }
    } catch (err) {
      errorCount += 1;
      showMathError(el, err instanceof Error ? err.message : String(err), tex);
    }
  }
  return errorCount;
}

export async function renderMathInContainer(container: ParentNode | null): Promise<number> {
  const body = document.body;
  if (!body || !container) return 0;
  const subNodes = Array.from(container.querySelectorAll<HTMLElement>('.tx-math:not([data-prerendered="true"])'));
  if (subNodes.length === 0) return 0;
  const renderer = body.dataset.mathRenderer || 'mathjax';
  const strict = body.dataset.mathStrict !== 'false';
  let rawMacros: Record<string, string> = {};
  try {
    rawMacros = JSON.parse(body.dataset.mathMacros || '{}');
  } catch {
    rawMacros = {};
  }
  if (renderer === 'katex') {
    return renderKatex(subNodes, strict, rawMacros);
  }
  return renderMathJax(subNodes, rawMacros);
}
