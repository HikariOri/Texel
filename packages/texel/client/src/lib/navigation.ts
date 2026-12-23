import { swapUiLabels } from './i18n';

function progressBar() {
  document.querySelector('.tx-tab-progress')?.remove();
  const bar = document.createElement('div');
  bar.className = 'tx-tab-progress';
  bar.setAttribute('aria-hidden', 'true');
  document.body.append(bar);
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const motion = reduce ? null : bar.animate(
    [{transform:'scaleX(.08)'}, {transform:'scaleX(.94)'}],
    {duration:4000, easing:'cubic-bezier(.1,.8,.2,1)', fill:'forwards'},
  );
  return (complete: boolean) => {
    if (!motion || !complete) return bar.remove();
    const transform = getComputedStyle(bar).transform;
    motion.cancel();
    const finish = bar.animate([
      {transform}, {transform:'scaleX(1)', offset:.62}, {transform:'scaleX(1)', opacity:0},
    ], 240);
    finish.finished.then(() => bar.remove(), () => bar.remove());
  };
}

const metadata = 'title, link[rel=canonical], meta[property^="og:"], meta[name=description]';

export function initTabNavigation(mountPage: () => Promise<void>) {
  const {body, documentElement: root} = document;
  const nav = document.querySelector<HTMLElement>('.tx-topbar .tx-nav-links');
  if (!nav || !body.dataset.tabPage || !/^https?:$/.test(location.protocol)) return;

  const site = new URL((body.dataset.rootPrefix || '.') + '/', location.href);
  const enabled = () => root.dataset.preset === 'github';
  const links = Array.from(nav.querySelectorAll<HTMLAnchorElement>('a[data-tab-path]'));
  const pagePath = (url: URL) => url.pathname.endsWith('/') ? url.pathname+'index.html' : url.pathname;
  const current = () => new URL(body.dataset.tabPage!, site).pathname;
  let pending: AbortController | undefined;

  // Pin persistent URLs before the first pushState changes the document base.
  let pinned = false;
  const pinUrls = () => {
    if (pinned) return;
    pinned = true;
    for (const el of document.querySelectorAll('head link[href], .tx-topbar a[href], .tx-topbar img[src], .tx-gh-drawer a[href], .tx-gh-drawer img[src]')) {
      const attr = el.hasAttribute('src') ? 'src' : 'href';
      const path = el.getAttribute(attr)!;
      el.setAttribute(attr, new URL(path === '#' ? location.pathname : path, location.href).href);
    }
  };

  const cancel = () => {
    pending?.abort();
    pending = undefined;
    nav.removeAttribute('aria-busy');
  };

  const navigate = async (url: URL, push: boolean) => {
    cancel();
    pending = new AbortController();
    const {signal} = pending;
    const finish = progressBar();
    nav.setAttribute('aria-busy','true');
    try {
      const response = await fetch(url, {signal, mode:'same-origin', redirect:'error'});
      if (!response.ok || !response.headers.get('content-type')?.startsWith('text/html')) {
        throw new Error('Expected a static HTML page');
      }
      const next = new DOMParser().parseFromString(await response.text(),'text/html');
      signal.throwIfAborted();
      const target = next.body.dataset.tabPage;
      const main = next.querySelector('body > main');
      const tabs = next.querySelectorAll<HTMLAnchorElement>('.tx-topbar .tx-nav-links a[data-tab-path]');
      if (!target || new URL(target,site).pathname !== pagePath(url) ||
          next.documentElement.dataset.texelTheme !== root.dataset.texelTheme ||
          !main || main.querySelector('script,base') || tabs.length !== links.length ||
          links.some((link,i) => link.dataset.tabPath !== tabs[i].dataset.tabPath)) {
        throw new Error('Incompatible tab layout');
      }
      if (next.documentElement.dataset.preset !== 'github') swapUiLabels(next);

      if (push) {
        pinUrls();
        history.replaceState({...history.state, txScroll:scrollY}, '');
        history.pushState({txScroll:0}, '', url);
      }
      root.lang = next.documentElement.lang;
      document.head.querySelectorAll(metadata).forEach(el => el.remove());
      document.head.append(...next.head.querySelectorAll(metadata));
      body.className = next.body.className;
      body.dataset.tabPage = target;
      body.dataset.rootPrefix = next.body.dataset.rootPrefix;
      if (next.body.dataset.mathjaxSrc) body.dataset.mathjaxSrc = next.body.dataset.mathjaxSrc;
      links.forEach(link => {
        const active = link.dataset.tabPath === target;
        link.classList.toggle('is-active',active);
        if (active) link.setAttribute('aria-current','page');
        else link.removeAttribute('aria-current');
      });
      document.querySelectorAll<HTMLAnchorElement>('.tx-gh-drawer a[data-drawer-path]').forEach(link => {
        const active = link.dataset.drawerPath === target;
        link.classList.toggle('is-active',active);
        if (active) link.setAttribute('aria-current','page');
        else link.removeAttribute('aria-current');
      });
      document.querySelector('body > main')!.replaceWith(main);
      document.dispatchEvent(new Event('tx-tab-change'));
      window.scrollTo({top:history.state?.txScroll ?? 0, behavior:'instant'});
      await mountPage();
    } catch {
      if (!signal.aborted) {
        if (push && location.href !== url.href) location.assign(url);
        else location.reload();
      }
    } finally {
      finish(!signal.aborted);
      if (!signal.aborted) {
        nav.removeAttribute('aria-busy');
        pending = undefined;
      }
    }
  };

  const handleClick = (event: MouseEvent) => {
    const link = (event.target as Element).closest<HTMLAnchorElement>('a[data-tab-path]');
    if (!enabled() || !link || event.defaultPrevented || event.button !== 0 ||
        event.altKey || event.ctrlKey || event.metaKey || event.shiftKey ||
        link.target || link.hasAttribute('download')) return;
    const url = new URL(link.href);
    if (url.origin !== site.origin || pagePath(url) !== new URL(link.dataset.tabPath!,site).pathname ||
        url.hash || url.search) return;
    event.preventDefault();
    if (pagePath(url) === current() && current() === pagePath(new URL(location.href))) return cancel();
    void navigate(url,true);
  };
  nav.addEventListener('click', handleClick);
  document.querySelector<HTMLElement>('.tx-gh-drawer')?.addEventListener('click', handleClick);
  window.addEventListener('popstate', () => {
    cancel();
    const url = new URL(location.href);
    if (pagePath(url) === current()) return;
    if (!enabled()) return location.reload();
    void navigate(url,false);
  });
  document.addEventListener('tx-theme-change', () => {
    if (enabled() || !pending) return;
    cancel();
    if (pagePath(new URL(location.href)) !== current()) location.reload();
  });
}
