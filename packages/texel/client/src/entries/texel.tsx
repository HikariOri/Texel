import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import '../types';
import { SearchPalette } from '../components/SearchPalette';
import { HoverPreview } from '../components/HoverPreview';
import { Lightbox } from '../components/Lightbox';
import { BackToTop } from '../components/BackToTop';
import { populateRichPreview, renderMathInContainer } from '../lib/math';
import {
  decodeHashId,
  highlightAnchorTarget,
  initAnchorHighlight,
  initBookAsideSpy,
  initBookSidebar,
  initCodeCopy,
  initMobileNav,
  initTabs,
} from '../lib/dom';
import type { SearchItem } from '../types';

window.texelRenderPreview = populateRichPreview;
window.texelRenderMath = renderMathInContainer;

function ReaderIslands({
  items,
  searchById,
  previewsById,
}: {
  items: SearchItem[];
  searchById: Record<string, SearchItem>;
  previewsById: Record<string, string>;
}) {
  return (
    <>
      <SearchPalette items={items} previewsById={previewsById} />
      <HoverPreview searchById={searchById} previewsById={previewsById} />
      <Lightbox />
      <BackToTop />
    </>
  );
}

function initArticleControls() {
  for (const button of document.querySelectorAll<HTMLButtonElement>('button[data-frame-src]')) {
    button.hidden = false;
    button.addEventListener('click', () => {
      const frame = document.createElement('iframe');
      frame.title = button.dataset.frameTitle!;
      frame.src = button.dataset.frameSrc!;
      frame.allowFullscreen = true;
      frame.referrerPolicy = 'strict-origin-when-cross-origin';
      button.parentElement!.replaceChildren(frame);
      frame.focus();
    }, { once: true });
  }
  for (const button of document.querySelectorAll<HTMLButtonElement>('.tx-copy-tex')) {
    const tex = button.parentElement?.querySelector<HTMLElement>('.tx-math')?.dataset.tex;
    if (!tex) continue;
    button.hidden = false;
    const original = button.textContent;
    button.parentElement?.addEventListener('pointerup', (event) => {
      if (event.pointerType === 'touch' && event.target !== button) button.focus({ preventScroll: true });
    });
    button.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(tex);
        button.textContent = button.dataset.copied!;
        setTimeout(() => { button.textContent = original; }, 1500);
      } catch {
        window.prompt('LaTeX', tex);
      }
    });
  }
}

async function boot(): Promise<void> {
  const body = document.body;
  const items: SearchItem[] = Array.isArray(window.TEXEL_SEARCH?.items) ? window.TEXEL_SEARCH!.items! : [];
  const searchById: Record<string, SearchItem> = Object.create(null);
  items.forEach((it) => {
    searchById[it.id] = it;
  });
  const previewsById: Record<string, string> = window.TEXEL_PREVIEWS || Object.create(null);

  // Remove any legacy static back-to-top button if present so React BackToTop owns it cleanly.
  document.querySelectorAll('.tx-back-to-top').forEach((el) => el.remove());

  initTabs();
  initAnchorHighlight();
  initCodeCopy();
  initBookSidebar();
  initBookAsideSpy();
  initMobileNav();

  const mountEl = document.createElement('div');
  mountEl.id = 'tx-react-islands';
  document.body.appendChild(mountEl);
  const root = createRoot(mountEl);
  flushSync(() => {
    root.render(
      <ReaderIslands items={items} searchById={searchById} previewsById={previewsById} />,
    );
  });

  const initialHashId = decodeHashId(window.location.hash);
  initArticleControls();
  const errorCount = await renderMathInContainer(document);
  body.dataset.mathErrors = String(errorCount);
  body.dataset.mathReady = 'true';

  if (initialHashId && initialHashId === decodeHashId(window.location.hash)) {
    highlightAnchorTarget(initialHashId, true);
  }
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', () => void boot(), { once: true });
} else {
  void boot();
}
