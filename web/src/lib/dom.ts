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

export function highlightAnchorTarget(id: string, shouldScroll: boolean): boolean {
  if (!id) return false;
  const el = document.getElementById(id);
  if (!el) return false;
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

export function initCodeCopy(): void {
  const labels = [
    t('复制', 'Copy', 'コピー'),
    t('已复制', 'Copied', 'コピー済み'),
    t('复制失败', 'Copy failed', 'コピー失敗'),
  ];
  document.querySelectorAll<HTMLElement>('article pre:not(.tx-output) > code, main pre:not(.tx-output) > code').forEach((code) => {
    const pre = code.parentElement;
    if (!pre || pre.parentElement?.classList.contains('tx-code-block')) return;
    const block = document.createElement('div');
    block.className = 'tx-code-block';
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'tx-code-copy';
    button.textContent = labels[0];
    button.setAttribute('aria-live', 'polite');
    let timer: ReturnType<typeof setTimeout> | undefined;
    let pending = false;
    button.addEventListener('click', async () => {
      if (pending) return;
      pending = true;
      clearTimeout(timer);
      button.textContent = labels[0];
      try {
        await navigator.clipboard.writeText(code.textContent || '');
        button.textContent = labels[1];
      } catch {
        button.textContent = labels[2];
      }
      pending = false;
      timer = setTimeout(() => {
        button.textContent = labels[0];
      }, 2000);
    });
    pre.replaceWith(block);
    block.append(pre, button);
  });
}

export function initBookSidebar(): void {
  const sidebar = document.getElementById('tx-book-sidebar');
  if (!sidebar) return;
  const root = document.documentElement;
  const body = document.body;
  const toggles = Array.from(document.querySelectorAll<HTMLButtonElement>('.tx-sidebar-toggle'));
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

  function setWidth(px: number): void {
    const clamped = Math.max(210, Math.min(420, Math.round(px)));
    root.style.setProperty('--tx-sidebar-w', `${clamped}px`);
    try {
      window.localStorage.setItem(WIDTH_KEY, String(clamped));
    } catch {
      /* ignore */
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

  syncAria();
}

export function initBookAsideSpy(): void {
  const aside = document.querySelector('.tx-book-aside');
  if (!aside) return;
  const links = Array.from(aside.querySelectorAll<HTMLAnchorElement>('.tx-outline a[href^="#"]'));
  if (links.length === 0) return;
  const targets = links
    .map((link) => {
      const id = decodeHashId(link.getAttribute('href'));
      return { link, el: id ? document.getElementById(id) : null };
    })
    .filter((pair): pair is { link: HTMLAnchorElement; el: HTMLElement } => Boolean(pair.el));
  if (targets.length === 0) return;

  const updateSpy = () => {
    let active = targets[0];
    for (const pair of targets) {
      if (pair.el.getBoundingClientRect().top <= 115) active = pair;
      else break;
    }
    targets.forEach((pair) => pair.link.classList.toggle('is-active', pair === active));
  };
  window.addEventListener('scroll', updateSpy, { passive: true });
  updateSpy();
}

export function initMobileNav(): void {
  const toggle = document.querySelector<HTMLButtonElement>('.tx-nav-menu-toggle');
  const nav = document.querySelector<HTMLElement>('.tx-topbar .tx-nav-links');
  if (!toggle || !nav) return;
  const backdrop = document.querySelector<HTMLElement>('.tx-nav-backdrop');
  const body = document.body;
  const mq = window.matchMedia?.('(max-width: 768px)') ?? null;

  function setOpen(open: boolean): void {
    body.classList.toggle('tx-nav-mobile-open', open);
    toggle?.setAttribute('aria-expanded', open ? 'true' : 'false');
    if (backdrop) backdrop.hidden = !open;
  }

  toggle.addEventListener('click', () => setOpen(!body.classList.contains('tx-nav-mobile-open')));
  backdrop?.addEventListener('click', () => setOpen(false));
  nav.addEventListener('click', (ev) => {
    if ((ev.target as Element | null)?.closest?.('a[href]')) setOpen(false);
  });
  document.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape' && body.classList.contains('tx-nav-mobile-open')) {
      setOpen(false);
      toggle.focus();
    }
  });
  mq?.addEventListener?.('change', () => {
    if (!mq.matches) setOpen(false);
  });
}
