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
import { initExamples } from '../lib/examples';
import { initTabNavigation } from '../lib/navigation';
import { initGitHubActivity } from '../lib/github-calendar';
import { initGitHubList } from '../lib/github-list';
import { initFolio } from '../lib/folio';
import { initProfileClock } from '../lib/profile-clock';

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
  const browser = document.querySelector<HTMLElement>('.tx-browser');
  if (browser) {
    const input = browser.querySelector('input')!;
    const filters = browser.querySelectorAll<HTMLButtonElement>('[data-category]');
    const posts = browser.querySelectorAll<HTMLAnchorElement>('a[data-section]');
    let category = '';
    const filter = () => {
      const query = input.value.trim().toLowerCase();
      let count = 0;
      for (const post of posts) {
        const text = post.textContent + ' ' + post.dataset.keywords;
        post.hidden = !!(category && category !== post.dataset.section) || !text.toLowerCase().includes(query);
        if (!post.hidden) count++;
      }
      browser.querySelector<HTMLElement>('[role=status]')!.hidden = count > 0;
    };
    input.addEventListener('input',filter);
    for (const button of filters) button.addEventListener('click', () => {
      category = button.dataset.category!;
      for (const item of filters) item.setAttribute('aria-pressed', String(item === button));
      filter();
    });
  }
  for (const link of document.querySelectorAll<HTMLAnchorElement>('a[data-copy-link]')) {
    const label = link.textContent;
    let timer: number | undefined;
    link.addEventListener('click', async event => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      try {
        await navigator.clipboard.writeText(link.href);
        link.textContent = link.dataset.copied!;
        window.clearTimeout(timer);
        timer = window.setTimeout(() => { link.textContent = label; }, 1800);
      } catch {
        link.textContent = link.href;
        const range = document.createRange();
        range.selectNodeContents(link);
        window.getSelection()?.removeAllRanges();
        window.getSelection()?.addRange(range);
      }
    });
  }
  for (const button of document.querySelectorAll<HTMLButtonElement>('button[data-qr]')) {
    button.addEventListener('click', () => {
      const dialog = document.getElementById(button.dataset.qr!);
      if (dialog instanceof HTMLDialogElement) dialog.showModal();
    });
  }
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

  initAnchorHighlight();
  initBookSidebar();
  initBookAsideSpy();
  initMobileNav();

  const mountEl = document.createElement('div');
  mountEl.id = 'tx-react-islands';
  document.body.appendChild(mountEl);
  const root = createRoot(mountEl);
  let revision = 0;
  const renderIslands = () => root.render(
    <ReaderIslands key={revision} items={items} searchById={searchById} previewsById={previewsById} />,
  );
  document.addEventListener('tx-ui-language', renderIslands);

  let page: AbortController | undefined;
  async function mountPage() {
    page?.abort();
    page = new AbortController();
    const {signal} = page;
    revision++;
    delete body.dataset.mathReady;
    initTabs();
    initCodeCopy(signal);
    initArticleControls();
    initExamples(signal);
    initGitHubActivity(signal);
    initGitHubList(signal);
    initFolio(signal);
    initProfileClock(signal);
    flushSync(renderIslands);
    const hash = decodeHashId(location.hash);
    const errors = await renderMathInContainer(document);
    if (signal.aborted) return;
    body.dataset.mathErrors = String(errors);
    body.dataset.mathReady = 'true';
    if (hash && hash === decodeHashId(location.hash)) highlightAnchorTarget(hash, true);
  }
  initTabNavigation(mountPage);
  await mountPage();
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', () => void boot(), { once: true });
} else {
  void boot();
}
