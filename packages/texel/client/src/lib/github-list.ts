export function initGitHubList(signal: AbortSignal) {
  const head = document.querySelector<HTMLElement>('.tx-gh-list-head');
  const col = document.querySelector<HTMLElement>('.tx-gh-works-col');
  if (!head || !col) return;

  const kind = head.dataset.ghListKind || 'posts';
  const workList = col.querySelector<HTMLElement>('.tx-work-list');
  const archiveGroups = Array.from(col.querySelectorAll<HTMLElement>('.tx-archive-group'));
  const tagSections = Array.from(col.querySelectorAll<HTMLElement>('.tx-tag-section'));
  const tagCloud = col.querySelector<HTMLElement>('.tx-tag-cloud');
  const tagPills = tagCloud ? Array.from(tagCloud.querySelectorAll<HTMLElement>('.tx-tag-pill')) : [];
  const dirBox = col.querySelector<HTMLElement>('.tx-gh-box');
  const dirList = col.querySelector<HTMLElement>('.tx-directory');

  const items = workList
    ? Array.from(workList.querySelectorAll<HTMLElement>(':scope > .tx-work-item'))
    : archiveGroups.length > 0
      ? archiveGroups.flatMap((g) => Array.from(g.querySelectorAll<HTMLElement>('.tx-archive-list > li')))
      : tagSections.length > 0
        ? tagSections
        : dirList
          ? Array.from(dirList.querySelectorAll<HTMLElement>(':scope > li'))
          : [];
  if (items.length === 0) return;

  const search = head.querySelector<HTMLInputElement>('.tx-gh-list-search');
  const filterMenus = Array.from(head.querySelectorAll<HTMLDetailsElement>('details.tx-gh-select-menu[data-gh-filter]'));
  const sortMenu = head.querySelector<HTMLDetailsElement>('details.tx-gh-select-menu[data-gh-sort]');
  const allMenus = [...filterMenus, ...(sortMenu ? [sortMenu] : [])];
  const status = head.querySelector<HTMLElement>('.tx-gh-list-status');
  const summary = head.querySelector<HTMLElement>('.tx-gh-list-summary');
  const clear = head.querySelector<HTMLButtonElement>('.tx-gh-list-clear');
  const empty = head.querySelector<HTMLElement>('.tx-gh-list-empty');
  const pager = workList ? col.querySelector<HTMLElement>('.tx-gh-paginate-container') : null;
  const pageSize = pager ? Number(pager.dataset.ghPageSize ?? 0) : 0;
  const paginate = Boolean(workList && pager && Number.isInteger(pageSize) && pageSize > 0);
  const prevBtn = pager?.querySelector<HTMLButtonElement>('.tx-gh-page-prev') ?? null;
  const nextBtn = pager?.querySelector<HTMLButtonElement>('.tx-gh-page-next') ?? null;

  const setMenuValue = (menu: HTMLDetailsElement, value: string) => {
    menu.dataset.ghValue = value;
    menu.querySelectorAll<HTMLButtonElement>('.tx-gh-select-item').forEach((btn) => {
      btn.setAttribute('aria-checked', (btn.dataset.ghOption ?? '') === value ? 'true' : 'false');
    });
  };

  const closeMenu = (menu: HTMLDetailsElement, restoreFocus = false) => {
    if (!menu.open) return;
    menu.open = false;
    if (restoreFocus) menu.querySelector<HTMLElement>(':scope > summary')?.focus();
  };

  const readPageFromUrl = (): number => {
    try {
      const raw = new URLSearchParams(window.location.search).get('page');
      if (!raw || !/^\d+$/.test(raw)) return 1;
      const parsed = Number(raw);
      return Number.isSafeInteger(parsed) && parsed >= 1 ? parsed : 1;
    } catch {
      return 1;
    }
  };

  const syncPageUrl = (page: number, mode: 'push' | 'replace') => {
    try {
      const url = new URL(window.location.href);
      const prevParam = url.searchParams.get('page');
      const nextParam = page > 1 ? String(page) : null;
      if (prevParam === nextParam) return;
      if (nextParam) url.searchParams.set('page', nextParam);
      else url.searchParams.delete('page');
      if (mode === 'push') window.history.pushState(window.history.state, '', url);
      else window.history.replaceState(window.history.state, '', url);
    } catch {
      // Offline file:// origins may restrict history URL rewriting.
    }
  };

  let currentPage = paginate ? readPageFromUrl() : 1;

  const resetToDefault = (reapplyForGitHub = false) => {
    if (search) search.value = '';
    for (const menu of allMenus) {
      setMenuValue(menu, menu.dataset.ghDefault ?? '');
      closeMenu(menu);
    }
    currentPage = 1;
    if (workList) {
      const ordered = [...items].sort((a, b) => Number(a.dataset.ghOrder ?? 0) - Number(b.dataset.ghOrder ?? 0));
      for (const item of ordered) {
        item.hidden = false;
        workList.append(item);
      }
    } else {
      for (const item of items) item.hidden = false;
      for (const group of archiveGroups) group.hidden = false;
      for (const pill of tagPills) pill.hidden = false;
      if (tagCloud) tagCloud.hidden = false;
      if (dirBox) dirBox.hidden = false;
    }
    if (pager) pager.hidden = true;
    if (status) status.hidden = true;
    if (empty) empty.hidden = true;
    if (reapplyForGitHub && document.documentElement.dataset.preset === 'github') {
      apply({ resetPage: true, syncUrl: 'replace' });
    }
  };

  const apply = (opts?: { resetPage?: boolean; syncUrl?: 'push' | 'replace' | 'none' }) => {
    if (document.documentElement.dataset.preset !== 'github') return;
    if (opts?.resetPage) currentPage = 1;
    const query = (search?.value ?? '').trim().toLowerCase();
    const activeFilters = filterMenus
      .map((el) => ({ name: el.dataset.ghFilter ?? '', value: el.dataset.ghValue ?? '' }))
      .filter((entry) => entry.value.length > 0);
    const sortMode = sortMenu?.dataset.ghValue ?? 'default';

    const ordered = workList
      ? [...items].sort((a, b) => {
          if (sortMode === 'name') {
            const at = a.dataset.ghTitleSort ?? '';
            const bt = b.dataset.ghTitleSort ?? '';
            return at.localeCompare(bt) || Number(a.dataset.ghOrder ?? 0) - Number(b.dataset.ghOrder ?? 0);
          }
          if (sortMode === 'updated') {
            const ad = a.dataset.ghDate ?? '';
            const bd = b.dataset.ghDate ?? '';
            return (bd > ad ? 1 : bd < ad ? -1 : 0) || Number(a.dataset.ghOrder ?? 0) - Number(b.dataset.ghOrder ?? 0);
          }
          if (sortMode === 'metric') {
            const am = Number(a.dataset.ghMetric ?? 0);
            const bm = Number(b.dataset.ghMetric ?? 0);
            return bm - am || Number(a.dataset.ghOrder ?? 0) - Number(b.dataset.ghOrder ?? 0);
          }
          return Number(a.dataset.ghOrder ?? 0) - Number(b.dataset.ghOrder ?? 0);
        })
      : items;

    const matched: HTMLElement[] = [];
    const visibleTagSlugs = tagSections.length > 0 ? new Set<string>() : null;
    for (const item of ordered) {
      let match = true;
      if (query) {
        const haystack = (item.dataset.ghSearch ?? item.textContent ?? '').toLowerCase();
        if (!haystack.includes(query)) match = false;
      }
      for (const f of activeFilters) {
        if (!match) break;
        if (f.name === 'category') {
          if ((item.dataset.ghCategory ?? '') !== f.value) match = false;
        } else if (f.name === 'year') {
          if ((item.dataset.ghYear ?? '') !== f.value) match = false;
        } else if (f.name === 'tag') {
          const tags = item.dataset.ghTags ?? '';
          if (!tags.includes(`|${f.value}|`)) match = false;
        }
      }
      item.hidden = !match;
      if (match) {
        matched.push(item);
        if (visibleTagSlugs && item.id) visibleTagSlugs.add(item.id);
      }
      if (workList) workList.append(item);
    }

    const visible = matched.length;
    if (paginate && pager) {
      const totalPages = Math.max(1, Math.ceil(visible / pageSize));
      if (currentPage > totalPages) currentPage = totalPages;
      if (currentPage < 1) currentPage = 1;
      const start = (currentPage - 1) * pageSize;
      const end = start + pageSize;
      for (let i = 0; i < matched.length; i++) {
        matched[i].hidden = i < start || i >= end;
      }
      pager.hidden = totalPages <= 1;
      if (prevBtn) {
        const atFirst = currentPage <= 1;
        prevBtn.disabled = atFirst;
        prevBtn.setAttribute('aria-disabled', String(atFirst));
      }
      if (nextBtn) {
        const atLast = currentPage >= totalPages;
        nextBtn.disabled = atLast;
        nextBtn.setAttribute('aria-disabled', String(atLast));
      }
      const syncMode = opts?.syncUrl ?? 'none';
      if (syncMode !== 'none') syncPageUrl(currentPage, syncMode);
    } else if (pager) {
      pager.hidden = true;
    }

    for (const group of archiveGroups) {
      const hasVisible = Array.from(group.querySelectorAll<HTMLElement>('.tx-archive-list > li')).some((li) => !li.hidden);
      group.hidden = !hasVisible;
    }
    if (visibleTagSlugs) {
      for (const pill of tagPills) {
        const slug = pill.dataset.ghTagSlug || (pill.getAttribute('href') || '').replace(/^#/, '');
        pill.hidden = !visibleTagSlugs.has(slug);
      }
      if (tagCloud) tagCloud.hidden = visible === 0;
    }
    if (dirBox && !workList && archiveGroups.length === 0 && tagSections.length === 0) {
      dirBox.hidden = visible === 0;
    }

    const filtered = query.length > 0 || activeFilters.length > 0 || sortMode !== 'default';
    if (status && summary) {
      status.hidden = !filtered;
      if (filtered) {
        summary.replaceChildren();
        const countEl = document.createElement('strong');
        countEl.textContent = String(visible);
        summary.append(countEl, ` ${visible === 1 ? 'result' : 'results'} for ${kind}`);
        if (query) {
          const qEl = document.createElement('strong');
          qEl.textContent = query;
          summary.append(' matching ', qEl);
        }
        for (const f of activeFilters) {
          const fEl = document.createElement('strong');
          fEl.textContent = f.value;
          summary.append(f.name === 'tag' ? ' tagged ' : ' in ', fEl);
        }
      }
    }
    if (empty) empty.hidden = visible > 0;
  };

  const navigatePage = (delta: number) => {
    if (!paginate) return;
    currentPage += delta;
    apply({ syncUrl: 'push' });
    const top = head.getBoundingClientRect().top;
    if (top < 0) {
      window.scrollTo({ top: Math.max(0, window.scrollY + top - 16), behavior: 'instant' });
    }
  };

  search?.addEventListener('input', () => apply({ resetPage: true, syncUrl: 'replace' }), { signal });
  for (const menu of allMenus) {
    const panel = menu.querySelector<HTMLElement>('.tx-gh-select-panel');
    const closeBtn = menu.querySelector<HTMLButtonElement>('.tx-gh-select-close');
    const options = Array.from(menu.querySelectorAll<HTMLButtonElement>('.tx-gh-select-item'));

    menu.addEventListener('toggle', () => {
      if (!menu.open) {
        panel?.classList.remove('is-align-left');
        return;
      }
      for (const other of allMenus) {
        if (other !== menu) closeMenu(other);
      }
      if (panel) {
        panel.classList.remove('is-align-left');
        const rect = panel.getBoundingClientRect();
        if (rect.left < 8) panel.classList.add('is-align-left');
      }
    }, { signal });

    closeBtn?.addEventListener('click', () => closeMenu(menu, true), { signal });
    panel?.addEventListener('click', (ev) => {
      if (ev.target === panel) closeMenu(menu, true);
    }, { signal });

    for (const option of options) {
      option.addEventListener('click', () => {
        setMenuValue(menu, option.dataset.ghOption ?? '');
        closeMenu(menu, true);
        apply({ resetPage: true, syncUrl: 'replace' });
      }, { signal });
    }

    menu.addEventListener('keydown', (ev) => {
      if (!menu.open) return;
      if (ev.key === 'Escape') {
        ev.preventDefault();
        closeMenu(menu, true);
        return;
      }
      if (!options.length) return;
      const idx = options.indexOf(document.activeElement as HTMLButtonElement);
      if (ev.key === 'ArrowDown') {
        ev.preventDefault();
        options[(idx + 1) % options.length].focus();
      } else if (ev.key === 'ArrowUp') {
        ev.preventDefault();
        options[(idx - 1 + options.length) % options.length].focus();
      } else if (ev.key === 'Home') {
        ev.preventDefault();
        options[0].focus();
      } else if (ev.key === 'End') {
        ev.preventDefault();
        options[options.length - 1].focus();
      }
    }, { signal });
  }
  document.addEventListener('click', (ev) => {
    const target = ev.target as Node | null;
    for (const menu of allMenus) {
      if (menu.open && (!target || !menu.contains(target))) closeMenu(menu);
    }
  }, { signal });
  prevBtn?.addEventListener('click', () => navigatePage(-1), { signal });
  nextBtn?.addEventListener('click', () => navigatePage(1), { signal });
  clear?.addEventListener('click', () => {
    resetToDefault(true);
    search?.focus();
  }, { signal });
  window.addEventListener('popstate', () => {
    if (!paginate || document.documentElement.dataset.preset !== 'github') return;
    currentPage = readPageFromUrl();
    apply({ syncUrl: 'none' });
  }, { signal });
  document.addEventListener('tx-theme-change', () => {
    if (document.documentElement.dataset.preset === 'github') apply({ syncUrl: 'none' });
    else resetToDefault(false);
  }, { signal });

  if (paginate && document.documentElement.dataset.preset === 'github') {
    apply({ syncUrl: 'replace' });
  }
}
