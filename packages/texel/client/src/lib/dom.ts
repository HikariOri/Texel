import { t } from './i18n';

let activeHighlightEl: HTMLElement | null = null;
let activeHighlightTimer: ReturnType<typeof setTimeout> | null = null;

export function decodeHashId(hash: string | null | undefined): string {
  if (!hash || hash.length <= 1) return '';
  const raw = hash.charAt(0) === '#' ? hash.slice(1) : hash;
  try {
    return decodeURIComponent(raw);
  } catch {
    return raw;
  }
}

export function revealAnchorTab(el: HTMLElement | null): void {
  let cur: HTMLElement | null = el;
  while (cur) {
    const panel = cur.closest<HTMLElement>('.tx-tab-panel');
    if (!panel) break;
    const container = panel.parentElement?.closest<HTMLElement>('[data-tx-tabs]');
    if (!container) break;
    const idx = Number.parseInt(panel.dataset.tabIndex ?? '', 10);
    if (Number.isFinite(idx)) {
      activateTabInContainer(container, idx, false);
    }
    cur = container.parentElement;
  }
}

export function highlightAnchorTarget(id: string, shouldScroll: boolean): boolean {
  if (!id) return false;
  const el = document.getElementById(id);
  if (!el) return false;
  revealAnchorTab(el);
  for (let ancestor: HTMLElement | null = el; ancestor; ancestor = ancestor.parentElement) {
    if (ancestor instanceof HTMLDetailsElement) ancestor.open = true;
  }
  if (activeHighlightTimer) {
    clearTimeout(activeHighlightTimer);
    activeHighlightTimer = null;
  }
  if (activeHighlightEl) {
    activeHighlightEl.classList.remove('tx-jump-highlight');
    delete activeHighlightEl.dataset.jumpHighlighted;
  }
  void el.offsetWidth;
  el.classList.add('tx-jump-highlight');
  el.dataset.jumpHighlighted = 'true';
  activeHighlightEl = el;
  if (shouldScroll && typeof el.scrollIntoView === 'function') {
    const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    el.scrollIntoView({ behavior: reduced ? 'auto' : 'smooth', block: 'center' });
  }
  activeHighlightTimer = setTimeout(() => {
    if (activeHighlightEl === el) {
      el.classList.remove('tx-jump-highlight');
      delete el.dataset.jumpHighlighted;
      activeHighlightEl = null;
    }
    activeHighlightTimer = null;
  }, 2300);
  return true;
}

export function initAnchorHighlight(): void {
  let collapsed: HTMLDetailsElement[] = [];
  window.addEventListener('beforeprint', () => {
    if (collapsed.length) return;
    collapsed = Array.from(document.querySelectorAll<HTMLDetailsElement>('main details:not([open])'));
    collapsed.forEach(el=>{ el.open = true; });
  });
  window.addEventListener('afterprint', () => {
    collapsed.forEach(el=>{ el.open = false; });
    collapsed = [];
  });
  window.addEventListener('hashchange', () => {
    const id = decodeHashId(window.location.hash);
    if (id) highlightAnchorTarget(id, false);
  });
  document.addEventListener('click', (ev) => {
    const target = ev.target as Element | null;
    const a = target?.closest?.('a[href]') as HTMLAnchorElement | null;
    if (!a || ev.defaultPrevented || ev.button !== 0 || ev.metaKey || ev.ctrlKey || ev.shiftKey || ev.altKey) {
      return;
    }
    const href = a.getAttribute('href') || '';
    if (!href.includes('#')) return;
    try {
      const resolved = new URL(a.href, window.location.href);
      const samePage =
        resolved.origin === window.location.origin &&
        resolved.pathname === window.location.pathname &&
        resolved.search === window.location.search &&
        resolved.hash.length > 1;
      if (samePage) {
        const targetId = decodeHashId(resolved.hash);
        if (targetId && document.getElementById(targetId)) {
          if (window.location.hash !== resolved.hash) {
            window.history.pushState(null, '', resolved.hash);
          }
          ev.preventDefault();
          highlightAnchorTarget(targetId, true);
        }
      }
    } catch {
      /* ignore */
    }
  });
}

function octiconSvg(paths: string[], cls: string): SVGSVGElement {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('aria-hidden', 'true');
  svg.setAttribute('focusable', 'false');
  svg.setAttribute('viewBox', '0 0 16 16');
  svg.setAttribute('width', '16');
  svg.setAttribute('height', '16');
  svg.setAttribute('fill', 'currentColor');
  svg.setAttribute('class', 'octicon ' + cls);
  for (const d of paths) {
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', d);
    svg.append(path);
  }
  return svg;
}

const COPY_PATHS = [
  'M0 6.75C0 5.784.784 5 1.75 5h1.5a.75.75 0 0 1 0 1.5h-1.5a.25.25 0 0 0-.25.25v7.5c0 .138.112.25.25.25h7.5a.25.25 0 0 0 .25-.25v-1.5a.75.75 0 0 1 1.5 0v1.5A1.75 1.75 0 0 1 9.25 16h-7.5A1.75 1.75 0 0 1 0 14.25Z',
  'M5 1.75C5 .784 5.784 0 6.75 0h7.5C15.216 0 16 .784 16 1.75v7.5A1.75 1.75 0 0 1 14.25 11h-7.5A1.75 1.75 0 0 1 5 9.25Zm1.75-.25a.25.25 0 0 0-.25.25v7.5c0 .138.112.25.25.25h7.5a.25.25 0 0 0 .25-.25v-7.5a.25.25 0 0 0-.25-.25Z',
];
const CHECK_PATHS = [
  'M13.78 4.22a.75.75 0 0 1 0 1.06l-7.25 7.25a.75.75 0 0 1-1.06 0L2.22 9.28a.751.751 0 0 1 .018-1.042.751.751 0 0 1 1.042-.018L6 10.94l6.72-6.72a.75.75 0 0 1 1.06 0Z',
];

export function initCodeCopy(signal: AbortSignal): void {
  const labels = () => [
    t('复制', 'Copy', 'コピー'),
    t('已复制', 'Copied', 'コピー済み'),
    t('复制失败', 'Copy failed', 'コピー失敗'),
  ];
  const setButtonLabel = (button: HTMLButtonElement, text: string) => {
    const label = button.querySelector<HTMLElement>('.tx-code-copy-label');
    if (label) label.textContent = text;
    else button.textContent = text;
    button.setAttribute('aria-label', text);
    button.title = text;
  };
  document.addEventListener('tx-ui-language', () => {
    const text = labels()[0];
    document.querySelectorAll<HTMLButtonElement>('.tx-code-copy').forEach(button => {
      delete button.dataset.copied;
      setButtonLabel(button, text);
    });
  }, {signal});
  document.querySelectorAll<HTMLElement>('article pre:not(.tx-output) > code, main pre:not(.tx-output) > code').forEach((code) => {
    const pre = code.parentElement;
    if (!pre || pre.parentElement?.classList.contains('tx-code-block')) return;
    const block = document.createElement('div');
    block.className = 'tx-code-block';
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'tx-code-copy';
    button.setAttribute('aria-live', 'polite');
    const copyIcon = document.createElement('span');
    copyIcon.className = 'tx-gh-only tx-code-copy-icon';
    copyIcon.setAttribute('aria-hidden', 'true');
    copyIcon.append(octiconSvg(COPY_PATHS, 'octicon-copy'));
    const checkIcon = document.createElement('span');
    checkIcon.className = 'tx-gh-only tx-code-copy-check';
    checkIcon.setAttribute('aria-hidden', 'true');
    checkIcon.append(octiconSvg(CHECK_PATHS, 'octicon-check'));
    const label = document.createElement('span');
    label.className = 'tx-code-copy-label';
    button.append(copyIcon, checkIcon, label);
    setButtonLabel(button, labels()[0]);
    let timer: ReturnType<typeof setTimeout> | undefined;
    let pending = false;
    button.addEventListener('click', async () => {
      if (pending) return;
      pending = true;
      clearTimeout(timer);
      delete button.dataset.copied;
      setButtonLabel(button, labels()[0]);
      try {
        await navigator.clipboard.writeText(code.textContent || '');
        button.dataset.copied = 'true';
        setButtonLabel(button, labels()[1]);
      } catch {
        setButtonLabel(button, labels()[2]);
      }
      pending = false;
      timer = setTimeout(() => {
        delete button.dataset.copied;
        setButtonLabel(button, labels()[0]);
      }, 2000);
    });
    pre.replaceWith(block);
    if (block.closest('.tx-source')) {
      block.append(pre, button);
      return;
    }
    const bar = document.createElement('div');
    bar.className = 'tx-code-bar';
    const language = document.createElement('span');
    language.className = 'tx-code-language';
    language.textContent = pre.dataset.lang || block.closest<HTMLElement>('[data-lang]')?.dataset.lang || 'text';
    bar.append(language,button);
    block.append(bar,pre);
    if (document.body.dataset.lineNumbers === 'true') {
      if (!code.childElementCount) {
        const lines = (code.textContent ?? '').split('\n');
        code.replaceChildren();
        lines.forEach((value,i)=>{
          if (i) code.append('\n');
          const line = document.createElement('span');
          line.className = 'line';
          line.textContent = value;
          code.append(line);
        });
      }
      code.classList.add('tx-numbered');
    }
  });
}

export function initBookSidebar(): void {
  const sidebar = document.getElementById('tx-book-sidebar');
  if (!sidebar) return;
  const root = document.documentElement;
  const body = document.body;
  const toggles = Array.from(
    document.querySelectorAll<HTMLButtonElement>('.tx-sidebar-toggle, .tx-gh-files-toggle, .tx-gh-files-expand'),
  );
  const backdrop = document.querySelector<HTMLElement>('.tx-sidebar-backdrop');
  const resizer = sidebar.querySelector<HTMLElement>('.tx-sidebar-resizer');
  const COLLAPSE_KEY = 'texel-sidebar-collapsed';
  const WIDTH_KEY = 'texel-sidebar-width';
  const mqMobile = window.matchMedia?.('(max-width: 960px)') ?? null;
  const isMobile = () => Boolean(mqMobile?.matches);

  function syncAria(): void {
    const expanded = isMobile()
      ? body.classList.contains('tx-sidebar-mobile-open')
      : root.getAttribute('data-sidebar') !== 'collapsed';
    toggles.forEach((btn) => btn.setAttribute('aria-expanded', expanded ? 'true' : 'false'));
    if (backdrop) {
      backdrop.hidden = !(isMobile() && body.classList.contains('tx-sidebar-mobile-open'));
    }
  }

  function setMobileOpen(open: boolean): void {
    body.classList.toggle('tx-sidebar-mobile-open', open);
    syncAria();
  }

  toggles.forEach((btn) => {
    btn.addEventListener('click', () => {
      if (isMobile()) {
        setMobileOpen(!body.classList.contains('tx-sidebar-mobile-open'));
        return;
      }
      const nextCollapsed = root.getAttribute('data-sidebar') !== 'collapsed';
      root.setAttribute('data-sidebar', nextCollapsed ? 'collapsed' : 'open');
      try {
        window.localStorage.setItem(COLLAPSE_KEY, nextCollapsed ? 'true' : 'false');
      } catch {
        /* ignore */
      }
      syncAria();
    });
  });

  backdrop?.addEventListener('click', () => setMobileOpen(false));
  sidebar.addEventListener('click', (ev) => {
    if (isMobile() && (ev.target as Element | null)?.closest?.('a[href]')) {
      setMobileOpen(false);
    }
  });
  document.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape' && body.classList.contains('tx-sidebar-mobile-open')) {
      setMobileOpen(false);
    }
  });
  mqMobile?.addEventListener?.('change', () => {
    if (!isMobile()) setMobileOpen(false);
    syncAria();
  });

  const treeEl = sidebar.querySelector<HTMLElement>('.tx-sidebar-tree');
  const bookTitleLink = sidebar.querySelector<HTMLAnchorElement>('.tx-sidebar-title[href]');
  const bookStateKey = (() => {
    try {
      const url = bookTitleLink ? new URL(bookTitleLink.href, window.location.href) : window.location;
      return `texel-sidebar-state:${url.pathname}`;
    } catch {
      return `texel-sidebar-state:${window.location.pathname}`;
    }
  })();

  interface SidebarTreeState {
    scrollTop: number;
    collapsed: string[];
  }

  const readTreeState = (): SidebarTreeState | null => {
    try {
      const raw = window.sessionStorage.getItem(bookStateKey);
      if (!raw) return null;
      const parsed = JSON.parse(raw) as Partial<SidebarTreeState>;
      return {
        scrollTop: typeof parsed.scrollTop === 'number' && Number.isFinite(parsed.scrollTop) ? parsed.scrollTop : 0,
        collapsed: Array.isArray(parsed.collapsed) ? parsed.collapsed.filter((v): v is string => typeof v === 'string') : [],
      };
    } catch {
      return null;
    }
  };

  const partKeyOf = (partItem: HTMLElement): string => {
    const link = partItem.querySelector<HTMLAnchorElement>('.tx-sidebar-part-link[href]');
    if (!link) return (partItem.querySelector('.tx-sidebar-part-link')?.textContent ?? '').trim();
    try {
      return new URL(link.href, window.location.href).pathname;
    } catch {
      return link.getAttribute('href') ?? '';
    }
  };

  const writeTreeState = (): void => {
    if (!treeEl) return;
    const collapsed: string[] = [];
    sidebar.querySelectorAll<HTMLElement>('.tx-sidebar-part').forEach((partItem) => {
      const toggle = partItem.querySelector<HTMLButtonElement>(':scope > .tx-gh-part-row > .tx-gh-tree-toggle');
      if (toggle?.getAttribute('aria-expanded') === 'false') {
        const key = partKeyOf(partItem);
        if (key) collapsed.push(key);
      }
    });
    try {
      window.sessionStorage.setItem(
        bookStateKey,
        JSON.stringify({ scrollTop: Math.round(treeEl.scrollTop), collapsed }),
      );
    } catch {
      /* ignore */
    }
  };

  const savedTreeState = readTreeState();
  const collapsedSet = new Set(savedTreeState?.collapsed ?? []);

  sidebar.querySelectorAll<HTMLButtonElement>('.tx-gh-tree-toggle').forEach((btn) => {
    const partItem = btn.closest<HTMLElement>('.tx-sidebar-part');
    const childList = partItem?.querySelector<HTMLElement>(':scope > ul');
    if (!partItem || !childList) return;
    const containsActive = Boolean(partItem.querySelector('.is-active'));
    if (!containsActive && collapsedSet.has(partKeyOf(partItem))) {
      btn.setAttribute('aria-expanded', 'false');
      childList.hidden = true;
    }
    btn.addEventListener('click', () => {
      const nextExpanded = btn.getAttribute('aria-expanded') === 'false';
      btn.setAttribute('aria-expanded', nextExpanded ? 'true' : 'false');
      childList.hidden = !nextExpanded;
      writeTreeState();
    });
  });

  if (treeEl) {
    if (savedTreeState && savedTreeState.scrollTop > 0) {
      treeEl.scrollTop = savedTreeState.scrollTop;
    }
    const activeItem =
      treeEl.querySelector<HTMLElement>('.tx-gh-part-row.is-active, a.is-active');
    if (activeItem) {
      const treeRect = treeEl.getBoundingClientRect();
      const itemRect = activeItem.getBoundingClientRect();
      if (treeRect.height > 0 && (itemRect.top < treeRect.top + 8 || itemRect.bottom > treeRect.bottom - 8)) {
        const delta = itemRect.top - treeRect.top - (treeRect.height - itemRect.height) / 2;
        treeEl.scrollTop = Math.max(0, treeEl.scrollTop + delta);
      }
    }
    let treeScrollTimer: number | undefined;
    treeEl.addEventListener('scroll', () => {
      if (treeScrollTimer) window.clearTimeout(treeScrollTimer);
      treeScrollTimer = window.setTimeout(writeTreeState, 120);
    }, { passive: true });
    sidebar.addEventListener('click', (ev) => {
      if ((ev.target as Element | null)?.closest?.('a[href]')) {
        writeTreeState();
      }
    });
    window.addEventListener('pagehide', writeTreeState);
  }

  const fileSearch = sidebar.querySelector<HTMLInputElement>('.tx-gh-file-search');
  if (fileSearch) {
    const treeItems = Array.from(sidebar.querySelectorAll<HTMLElement>('.tx-sidebar-tree > li'));
    const applyFilter = (): void => {
      const query = fileSearch.value.trim().toLowerCase();
      treeItems.forEach((item) => {
        if (item.classList.contains('tx-sidebar-part')) {
          const partLink = item.querySelector<HTMLElement>('.tx-sidebar-part-link');
          const toggle = item.querySelector<HTMLButtonElement>('.tx-gh-tree-toggle');
          const childList = item.querySelector<HTMLElement>(':scope > ul');
          const childItems = childList ? Array.from(childList.querySelectorAll<HTMLElement>(':scope > li')) : [];
          if (!query) {
            item.hidden = false;
            childItems.forEach((child) => { child.hidden = false; });
            if (childList) childList.hidden = toggle?.getAttribute('aria-expanded') === 'false';
            return;
          }
          const partMatch = (partLink?.textContent ?? '').toLowerCase().includes(query);
          let anyChildMatch = false;
          childItems.forEach((child) => {
            const match = partMatch || (child.textContent ?? '').toLowerCase().includes(query);
            child.hidden = !match;
            if (match) anyChildMatch = true;
          });
          item.hidden = !(partMatch || anyChildMatch);
          if (childList) childList.hidden = !anyChildMatch;
        } else {
          item.hidden = query ? !(item.textContent ?? '').toLowerCase().includes(query) : false;
        }
      });
    };
    fileSearch.addEventListener('input', applyFilter);
    fileSearch.addEventListener('search', applyFilter);
    if (fileSearch.value) applyFilter();
  }

  function sidebarMaxWidth(): number {
    if (root.dataset.preset === 'github') {
      return Math.max(420, Math.min(Math.round(window.innerWidth * 0.6), window.innerWidth - 360));
    }
    return 420;
  }

  function setWidth(px: number, persist = true): void {
    const minW = root.dataset.preset === 'github' ? 220 : 210;
    const clamped = Math.max(minW, Math.min(sidebarMaxWidth(), Math.round(px)));
    root.style.setProperty('--tx-sidebar-w', `${clamped}px`);
    if (persist) {
      try {
        window.localStorage.setItem(WIDTH_KEY, String(clamped));
      } catch {
        /* ignore */
      }
    }
  }

  if (resizer) {
    let dragging: { id: number; startX: number; startW: number } | null = null;
    resizer.addEventListener('pointerdown', (ev) => {
      if (isMobile() || ev.button !== 0) return;
      dragging = { id: ev.pointerId, startX: ev.clientX, startW: sidebar.getBoundingClientRect().width };
      body.classList.add('tx-sidebar-resizing');
      resizer.setPointerCapture?.(ev.pointerId);
      ev.preventDefault();
    });
    resizer.addEventListener('pointermove', (ev) => {
      if (!dragging || dragging.id !== ev.pointerId) return;
      setWidth(dragging.startW + (ev.clientX - dragging.startX));
    });
    const endDrag = (ev: PointerEvent) => {
      if (!dragging || dragging.id !== ev.pointerId) return;
      dragging = null;
      body.classList.remove('tx-sidebar-resizing');
    };
    resizer.addEventListener('pointerup', endDrag);
    resizer.addEventListener('pointercancel', endDrag);
    resizer.addEventListener('lostpointercapture', endDrag);
    resizer.addEventListener('dblclick', () => {
      if (isMobile()) return;
      root.style.removeProperty('--tx-sidebar-w');
      try {
        window.localStorage.removeItem(WIDTH_KEY);
      } catch {
        /* ignore */
      }
    });
    resizer.addEventListener('keydown', (ev) => {
      if (isMobile()) return;
      const cur = sidebar.getBoundingClientRect().width;
      if (ev.key === 'ArrowRight') {
        setWidth(cur + 16);
        ev.preventDefault();
      } else if (ev.key === 'ArrowLeft') {
        setWidth(cur - 16);
        ev.preventDefault();
      }
    });
  }

  // Keep GitHub split-pane sidebar/outline fitted cleanly between the scrolling topbar and viewport bottom,
  // and mark the book doc header as stuck once scrolled so the Top button and sticky box header align cleanly.
  const shell = sidebar.closest<HTMLElement>('.tx-book-shell:not(.tx-examples)');
  const topbar = document.querySelector<HTMLElement>('.tx-topbar');
  const footer = document.querySelector<HTMLElement>('.tx-footer');
  const docHeader = shell?.querySelector<HTMLElement>('.tx-gh-doc-header') ?? null;
  const backTopBtn = docHeader?.querySelector<HTMLButtonElement>('.tx-gh-back-top') ?? null;
  if (backTopBtn) {
    backTopBtn.addEventListener('click', () => {
      const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
      window.scrollTo({ top: 0, behavior: reduced ? 'auto' : 'smooth' });
    });
  }

  let paneFrame = 0;
  const syncGitHubPaneMetrics = (): void => {
    paneFrame = 0;
    if (!shell) return;
    const visibleTop = topbar ? Math.max(0, Math.round(topbar.getBoundingClientRect().bottom)) : 0;
    const visibleBottom = footer
      ? Math.max(0, Math.round(window.innerHeight - footer.getBoundingClientRect().top))
      : 0;
    root.style.setProperty('--tx-gh-pane-top', `${visibleTop}px`);
    root.style.setProperty('--tx-gh-pane-bottom', `${visibleBottom}px`);
    if (docHeader) {
      const headerRect = docHeader.getBoundingClientRect();
      root.style.setProperty('--tx-gh-sticky-header-h', `${Math.round(headerRect.height)}px`);
      const stuck = root.dataset.preset === 'github' && visibleTop === 0 && window.scrollY > 12;
      if (stuck) docHeader.dataset.stuck = 'true';
      else delete docHeader.dataset.stuck;
    }
    const inlineW = parseFloat(root.style.getPropertyValue('--tx-sidebar-w'));
    if (Number.isFinite(inlineW) && inlineW > sidebarMaxWidth()) {
      setWidth(inlineW, false);
    }
  };
  const schedulePaneMetrics = (): void => {
    if (!paneFrame) paneFrame = window.requestAnimationFrame(syncGitHubPaneMetrics);
  };
  if (shell) {
    syncGitHubPaneMetrics();
    window.addEventListener('scroll', schedulePaneMetrics, { passive: true });
    window.addEventListener('resize', schedulePaneMetrics, { passive: true });
    window.addEventListener('load', syncGitHubPaneMetrics);
    window.addEventListener('pageshow', syncGitHubPaneMetrics);
    document.addEventListener('tx-theme-change', syncGitHubPaneMetrics);
    if (typeof ResizeObserver !== 'undefined') {
      const ro = new ResizeObserver(schedulePaneMetrics);
      if (topbar) ro.observe(topbar);
      if (footer) ro.observe(footer);
      if (docHeader) ro.observe(docHeader);
    }
  }

  // GitHub collapsible right-hand Outline drawer for book chapters
  const outlineAside = document.getElementById('tx-book-outline');
  if (outlineAside) {
    const OUTLINE_KEY = 'texel-gh-outline';
    const outlineToggles = Array.from(document.querySelectorAll<HTMLButtonElement>('.tx-gh-outline-toggle'));
    const outlineClose = outlineAside.querySelector<HTMLButtonElement>('.tx-gh-outline-close');
    const outlineBackdrop = document.querySelector<HTMLElement>('.tx-gh-outline-backdrop');
    const outlineSearch = outlineAside.querySelector<HTMLInputElement>('.tx-gh-outline-search');
    const outlineEmpty = outlineAside.querySelector<HTMLElement>('.tx-gh-outline-empty');
    const mqOutlineOverlay = window.matchMedia?.('(max-width: 1012px)') ?? null;
    const isOutlineOverlay = () => Boolean(mqOutlineOverlay?.matches);

    const syncOutlineAria = (): void => {
      const open = isOutlineOverlay()
        ? body.classList.contains('tx-gh-outline-mobile-open')
        : root.getAttribute('data-gh-outline') === 'open';
      outlineToggles.forEach((btn) => {
        btn.setAttribute('aria-expanded', open ? 'true' : 'false');
        btn.setAttribute('aria-pressed', open ? 'true' : 'false');
      });
      if (outlineBackdrop) {
        outlineBackdrop.hidden = !(isOutlineOverlay() && body.classList.contains('tx-gh-outline-mobile-open'));
      }
    };

    const setOutlineOpen = (open: boolean, persist = true): void => {
      if (isOutlineOverlay()) {
        body.classList.toggle('tx-gh-outline-mobile-open', open);
        syncOutlineAria();
        return;
      }
      if (open) root.setAttribute('data-gh-outline', 'open');
      else root.removeAttribute('data-gh-outline');
      if (persist) {
        try {
          window.localStorage.setItem(OUTLINE_KEY, open ? 'open' : 'closed');
        } catch {
          /* ignore */
        }
      }
      syncOutlineAria();
    };

    outlineToggles.forEach((btn) => {
      btn.addEventListener('click', () => {
        const currentlyOpen = isOutlineOverlay()
          ? body.classList.contains('tx-gh-outline-mobile-open')
          : root.getAttribute('data-gh-outline') === 'open';
        setOutlineOpen(!currentlyOpen);
      });
    });
    outlineClose?.addEventListener('click', () => setOutlineOpen(false));
    outlineBackdrop?.addEventListener('click', () => setOutlineOpen(false, false));
    outlineAside.addEventListener('click', (ev) => {
      if (isOutlineOverlay() && (ev.target as Element | null)?.closest?.('a[href]')) {
        setOutlineOpen(false, false);
      }
    });
    document.addEventListener('keydown', (ev) => {
      if (ev.key === 'Escape' && body.classList.contains('tx-gh-outline-mobile-open')) {
        setOutlineOpen(false, false);
      }
    });
    mqOutlineOverlay?.addEventListener?.('change', () => {
      if (!isOutlineOverlay()) body.classList.remove('tx-gh-outline-mobile-open');
      syncOutlineAria();
    });

    if (outlineSearch) {
      const headingItems = Array.from(outlineAside.querySelectorAll<HTMLElement>('.tx-outline-list > li'));
      const filterHeadings = (): void => {
        const query = outlineSearch.value.trim().toLowerCase();
        let visible = 0;
        headingItems.forEach((li) => {
          const match = !query || (li.textContent ?? '').toLowerCase().includes(query);
          li.hidden = !match;
          if (match) visible += 1;
        });
        if (outlineEmpty) outlineEmpty.hidden = visible > 0 || !query;
      };
      outlineSearch.addEventListener('input', filterHeadings);
      outlineSearch.addEventListener('search', filterHeadings);
    }

    syncOutlineAria();
  }

  syncAria();
}

export function initBookAsideSpy(): void {
  const toc = document.querySelector<HTMLElement>('.tx-article-toc');
  const postSlot = document.querySelector<HTMLElement>('.tx-gh-aside-outline');
  const postHeader = document.querySelector<HTMLElement>('.tx-post-header');
  const mqDesktop = window.matchMedia?.('(min-width: 1012px)') ?? null;

  const syncPostTocPlacement = () => {
    if (!toc || !postSlot || !postHeader) return;
    const useAside =
      document.documentElement.dataset.preset === 'github' && (mqDesktop ? mqDesktop.matches : window.innerWidth >= 1012);
    if (useAside) {
      if (toc.parentElement !== postSlot) postSlot.append(toc);
    } else if (toc.parentElement === postSlot) {
      postHeader.after(toc);
    }
  };
  syncPostTocPlacement();
  mqDesktop?.addEventListener?.('change', syncPostTocPlacement);
  document.addEventListener('tx-theme-change', syncPostTocPlacement);

  const outlines = Array.from(
    document.querySelectorAll<HTMLElement>('.tx-book-aside .tx-outline, .tx-article-toc'),
  );
  if (outlines.length === 0) return;
  const groups = outlines
    .map((outline) => {
      const targets = Array.from(outline.querySelectorAll<HTMLAnchorElement>('a[href^="#"]'))
        .map((link) => {
          const id = decodeHashId(link.getAttribute('href'));
          return { link, el: id ? document.getElementById(id) : null };
        })
        .filter((pair): pair is { link: HTMLAnchorElement; el: HTMLElement } => Boolean(pair.el));
      return { outline, targets };
    })
    .filter((group) => group.targets.length > 0);
  if (groups.length === 0) return;

  const updateSpy = () => {
    const topbar = document.querySelector<HTMLElement>('.tx-topbar');
    const stickyTopbarBottom =
      topbar && getComputedStyle(topbar).position === 'sticky'
        ? Math.ceil(topbar.getBoundingClientRect().bottom)
        : 0;
    const bookBoxHead = document.querySelector<HTMLElement>('.tx-book-shell:not(.tx-examples) .tx-gh-doc-box > .tx-gh-box-head');
    const stickyBookBottom =
      document.documentElement.dataset.preset === 'github' &&
      bookBoxHead &&
      getComputedStyle(bookBoxHead).position === 'sticky'
        ? Math.ceil(bookBoxHead.getBoundingClientRect().bottom)
        : 0;
    const cutoff = Math.max(115, stickyTopbarBottom + 24, stickyBookBottom + 24);
    for (const { targets } of groups) {
      let active = targets[0];
      for (const pair of targets) {
        if (pair.el.getBoundingClientRect().top <= cutoff) active = pair;
        else break;
      }
      targets.forEach((pair) => pair.link.classList.toggle('is-active', pair === active));
    }
  };
  window.addEventListener('scroll', updateSpy, { passive: true });
  document.addEventListener('tx-theme-change', updateSpy);
  updateSpy();
}

export function initMobileNav(): void {
  const toggle = document.querySelector<HTMLButtonElement>('.tx-nav-menu-toggle');
  const nav = document.querySelector<HTMLElement>('.tx-topbar .tx-nav-links');
  if (!toggle || !nav) return;
  const backdrop = document.querySelector<HTMLElement>('.tx-nav-backdrop');
  const drawer = document.querySelector<HTMLElement>('.tx-gh-drawer');
  const drawerClose = drawer?.querySelector<HTMLButtonElement>('.tx-gh-drawer-close');
  const drawerSearch = drawer?.querySelector<HTMLButtonElement>('.tx-gh-drawer-search');
  const drawerFilterWrap = drawer?.querySelector<HTMLElement>('.tx-gh-drawer-filter-wrap');
  const drawerFilter = drawer?.querySelector<HTMLInputElement>('.tx-gh-drawer-filter');
  const drawerMore = drawer?.querySelector<HTMLButtonElement>('.tx-gh-drawer-more');
  const drawerWorks = drawer?.querySelector<HTMLUListElement>('.tx-gh-drawer-works');
  const body = document.body;
  const mq = window.matchMedia?.('(max-width: 768px)') ?? null;
  const isGitHub = () => document.documentElement.dataset.preset === 'github' && Boolean(drawer);
  let hydratedWorks = false;
  let drawerVisibleWorks = 5;

  function hydrateDrawerWorks(): void {
    if (hydratedWorks || !drawerWorks) return;
    hydratedWorks = true;
    const search = (window as unknown as {
      TEXEL_SEARCH?: { items?: Array<{ kind?: string; title?: string; href?: string }> };
    }).TEXEL_SEARCH;
    const items = search?.items;
    if (!items?.length) return;
    const rootPrefix = body.dataset.rootPrefix || '.';
    const account = drawerWorks.dataset.drawerAccount || '';
    const avatar = drawerWorks.dataset.drawerAvatar || '';
    const existing = new Set(
      Array.from(drawerWorks.querySelectorAll<HTMLAnchorElement>('a')).map((a) => new URL(a.href, location.href).pathname),
    );
    for (const item of items) {
      if (!item.href) continue;
      const match = item.href.match(/^blog\/([^/]+)\/index\.html$/);
      if (!match) continue;
      const relHref = `${rootPrefix === '.' ? '' : rootPrefix + '/'}${item.href}`;
      const absPath = new URL(relHref, location.href).pathname;
      if (existing.has(absPath)) continue;
      existing.add(absPath);
      const index = drawerWorks.children.length;
      const li = document.createElement('li');
      if (index >= drawerVisibleWorks) {
        li.dataset.drawerExtra = '';
        li.hidden = true;
      }
      const a = document.createElement('a');
      a.href = relHref;
      if (item.title) a.title = item.title;
      if (avatar) {
        const img = document.createElement('img');
        img.className = 'tx-gh-drawer-avatar';
        img.src = avatar;
        img.alt = '';
        img.width = 16;
        img.height = 16;
        a.append(img);
      }
      const span = document.createElement('span');
      span.textContent = account ? `${account}/${match[1]}` : match[1];
      a.append(span);
      li.append(a);
      drawerWorks.append(li);
    }
    applyDrawerFilter();
  }

  // GitHub keeps the tab strip on small screens. Reveal the current page
  // horizontally without scrolling the reader away from an anchor.
  function revealActiveTab() {
    if (document.documentElement.dataset.preset !== 'github' || !nav) return;
    const active = nav.querySelector<HTMLElement>('[aria-current=page]');
    if (!active) return;
    const link = active.getBoundingClientRect();
    const strip = nav.getBoundingClientRect();
    if (link.right > strip.right) nav.scrollLeft += link.right - strip.right;
    else if (link.left < strip.left) nav.scrollLeft += link.left - strip.left;
  }

  revealActiveTab();
  new ResizeObserver(revealActiveTab).observe(nav);
  document.addEventListener('tx-tab-change', revealActiveTab);

  function isOpen(): boolean {
    return body.classList.contains('tx-gh-drawer-open') || body.classList.contains('tx-nav-mobile-open');
  }

  function setOpen(open: boolean): void {
    const useDrawer = open && isGitHub();
    const root = document.documentElement;
    if (useDrawer) {
      const sbw = Math.max(0, window.innerWidth - root.clientWidth);
      root.style.setProperty('--tx-gh-scrollbar', `${sbw}px`);
    } else {
      root.style.removeProperty('--tx-gh-scrollbar');
    }
    body.classList.toggle('tx-gh-drawer-open', useDrawer);
    body.classList.toggle('tx-nav-mobile-open', open && !useDrawer);
    if (drawer) drawer.hidden = !useDrawer;
    if (!open) revealActiveTab();
    toggle?.setAttribute('aria-expanded', open ? 'true' : 'false');
    if (backdrop) backdrop.hidden = !open;
    if (useDrawer) {
      hydrateDrawerWorks();
      drawerClose?.focus({ preventScroll: true });
    } else {
      setFilterOpen(false);
    }
  }

  document.addEventListener('tx-theme-change', () => {
    if (isOpen()) setOpen(false);
    revealActiveTab();
  });

  toggle.addEventListener('click', () => setOpen(!isOpen()));
  backdrop?.addEventListener('click', () => setOpen(false));
  drawerClose?.addEventListener('click', () => {
    setOpen(false);
    toggle.focus();
  });
  function applyDrawerFilter(): void {
    if (!drawerWorks) return;
    const query = drawerFilter?.value.trim().toLowerCase() ?? '';
    const filterOpen = Boolean(drawerFilterWrap && !drawerFilterWrap.hidden);
    const rows = Array.from(drawerWorks.children) as HTMLElement[];
    rows.forEach((li, index) => {
      if (query) {
        const link = li.querySelector<HTMLAnchorElement>('a');
        const haystack = `${link?.textContent ?? ''} ${link?.title ?? ''}`.toLowerCase();
        li.hidden = !haystack.includes(query);
      } else {
        li.hidden = index >= drawerVisibleWorks;
      }
    });
    if (drawerMore) {
      drawerMore.hidden = filterOpen || Boolean(query) || rows.length <= drawerVisibleWorks;
      drawerMore.textContent = drawerVisibleWorks > 5 ? 'Show even more' : 'Show more';
    }
  }

  function setFilterOpen(open: boolean): void {
    if (!drawerFilterWrap || !drawerFilter || !drawerSearch) return;
    drawerFilterWrap.hidden = !open;
    drawerSearch.setAttribute('aria-expanded', String(open));
    const label = open ? 'Close search' : 'Search for works';
    drawerSearch.setAttribute('aria-label', label);
    const tip = drawerSearch.querySelector<HTMLElement>('.tx-gh-drawer-tip');
    if (tip) tip.textContent = label;
    if (open) {
      hydrateDrawerWorks();
      applyDrawerFilter();
      drawerFilter.focus({ preventScroll: true });
    } else {
      if (drawerFilter.value) drawerFilter.value = '';
      applyDrawerFilter();
    }
  }

  drawerSearch?.addEventListener('click', () => {
    setFilterOpen(Boolean(drawerFilterWrap?.hidden));
  });
  drawerFilter?.addEventListener('input', applyDrawerFilter);
  drawerMore?.addEventListener('click', () => {
    if (!drawer) return;
    hydrateDrawerWorks();
    drawerVisibleWorks += 5;
    applyDrawerFilter();
  });
  nav.addEventListener('click', (ev) => {
    if ((ev.target as Element | null)?.closest?.('a[href]')) setOpen(false);
  });
  drawer?.addEventListener('click', (ev) => {
    if ((ev.target as Element | null)?.closest?.('a[href]')) setOpen(false);
  });
  document.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape' && isOpen()) {
      setOpen(false);
      toggle.focus();
    }
  });
  mq?.addEventListener?.('change', () => {
    if (!mq.matches && body.classList.contains('tx-nav-mobile-open')) setOpen(false);
  });
}

function getDirectTabElements(container: HTMLElement): {
  buttons: HTMLButtonElement[];
  panels: HTMLElement[];
} {
  const bar = container.querySelector<HTMLElement>(':scope > .tx-tabs-bar');
  const panelsWrap = container.querySelector<HTMLElement>(':scope > .tx-tabs-panels');
  const buttons = bar ? Array.from(bar.querySelectorAll<HTMLButtonElement>(':scope > .tx-tab-btn')) : [];
  const panels = panelsWrap ? Array.from(panelsWrap.querySelectorAll<HTMLElement>(':scope > .tx-tab-panel')) : [];
  return { buttons, panels };
}

function activateTabInContainer(container: HTMLElement, index: number, focusBtn: boolean): void {
  const { buttons, panels } = getDirectTabElements(container);
  if (buttons.length === 0) return;
  const targetIdx = Math.max(0, Math.min(buttons.length - 1, index));
  buttons.forEach((btn, i) => {
    const active = i === targetIdx;
    btn.classList.toggle('is-active', active);
    btn.setAttribute('aria-selected', active ? 'true' : 'false');
    btn.tabIndex = active ? 0 : -1;
  });
  panels.forEach((panel, i) => {
    const active = i === targetIdx;
    panel.classList.toggle('is-active', active);
    panel.setAttribute('aria-hidden', active ? 'false' : 'true');
    panel.tabIndex = active ? 0 : -1;
  });
  if (focusBtn) {
    buttons[targetIdx]?.focus();
  }
}

function activateTabByKey(container: HTMLElement, key: string): boolean {
  const { buttons } = getDirectTabElements(container);
  const idx = buttons.findIndex((btn) => btn.dataset.tabKey === key);
  if (idx < 0) return false;
  activateTabInContainer(container, idx, false);
  return true;
}

export function initTabs(): void {
  const containers = Array.from(document.querySelectorAll<HTMLElement>('[data-tx-tabs]'));
  if (containers.length === 0) return;

  // Restore persisted sync selections before wiring handlers.
  containers.forEach((container) => {
    const syncGroup = container.dataset.tabSync?.trim();
    if (!syncGroup) return;
    try {
      const savedKey = window.localStorage.getItem(`texel-tabs:${syncGroup}`);
      if (savedKey) {
        activateTabByKey(container, savedKey);
      }
    } catch {
      /* ignore storage errors */
    }
  });

  containers.forEach((container) => {
    const { buttons } = getDirectTabElements(container);
    if (buttons.length === 0) return;

    const selectTab = (idx: number, focusBtn: boolean) => {
      const targetIdx = Math.max(0, Math.min(buttons.length - 1, idx));
      const prevTop = container.getBoundingClientRect().top;
      activateTabInContainer(container, targetIdx, focusBtn);

      const syncGroup = container.dataset.tabSync?.trim();
      const key = buttons[targetIdx]?.dataset.tabKey;
      if (syncGroup && key) {
        try {
          window.localStorage.setItem(`texel-tabs:${syncGroup}`, key);
        } catch {
          /* ignore storage errors */
        }
        containers.forEach((other) => {
          if (other !== container && other.dataset.tabSync?.trim() === syncGroup) {
            activateTabByKey(other, key);
          }
        });
        const delta = container.getBoundingClientRect().top - prevTop;
        if (Math.abs(delta) > 1) {
          window.scrollBy(0, delta);
        }
      }
    };

    buttons.forEach((btn, idx) => {
      btn.addEventListener('click', () => {
        selectTab(idx, false);
      });
      btn.addEventListener('keydown', (ev) => {
        if (ev.key === 'ArrowRight') {
          ev.preventDefault();
          selectTab((idx + 1) % buttons.length, true);
        } else if (ev.key === 'ArrowLeft') {
          ev.preventDefault();
          selectTab((idx - 1 + buttons.length) % buttons.length, true);
        } else if (ev.key === 'Home') {
          ev.preventDefault();
          selectTab(0, true);
        } else if (ev.key === 'End') {
          ev.preventDefault();
          selectTab(buttons.length - 1, true);
        }
      });
    });
  });
}
