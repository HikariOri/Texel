export function initGitHubList(signal: AbortSignal) {
  const head = document.querySelector<HTMLElement>('.tx-gh-list-head');
  const list = document.querySelector<HTMLElement>('.tx-gh-works-col .tx-work-list');
  if (!head || !list) return;

  const kind = head.dataset.ghListKind === 'books' ? 'books' : 'posts';
  const search = head.querySelector<HTMLInputElement>('.tx-gh-list-search');
  const filters = Array.from(head.querySelectorAll<HTMLSelectElement>('select[data-gh-filter]'));
  const sort = head.querySelector<HTMLSelectElement>('select[data-gh-sort]');
  const status = head.querySelector<HTMLElement>('.tx-gh-list-status');
  const summary = head.querySelector<HTMLElement>('.tx-gh-list-summary');
  const clear = head.querySelector<HTMLButtonElement>('.tx-gh-list-clear');
  const empty = head.querySelector<HTMLElement>('.tx-gh-list-empty');
  const items = Array.from(list.querySelectorAll<HTMLElement>(':scope > .tx-work-item'));

  const resetToDefault = () => {
    if (search) search.value = '';
    for (const select of filters) select.value = '';
    if (sort) sort.value = 'default';
    const ordered = [...items].sort((a, b) => Number(a.dataset.ghOrder ?? 0) - Number(b.dataset.ghOrder ?? 0));
    for (const item of ordered) {
      item.hidden = false;
      list.append(item);
    }
    if (status) status.hidden = true;
    if (empty) empty.hidden = true;
  };

  const apply = () => {
    if (document.documentElement.dataset.preset !== 'github') return;
    const query = (search?.value ?? '').trim().toLowerCase();
    const activeFilters = filters
      .map((el) => ({ name: el.dataset.ghFilter ?? '', value: el.value }))
      .filter((entry) => entry.value.length > 0);
    const sortMode = sort?.value ?? 'default';

    const ordered = [...items].sort((a, b) => {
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
    });

    let visible = 0;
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
        } else if (f.name === 'tag') {
          const tags = item.dataset.ghTags ?? '';
          if (!tags.includes(`|${f.value}|`)) match = false;
        }
      }
      item.hidden = !match;
      if (match) visible++;
      list.append(item);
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
          summary.append(f.name === 'category' ? ' in ' : ' tagged ', fEl);
        }
      }
    }
    if (empty) empty.hidden = visible > 0;
  };

  search?.addEventListener('input', apply, { signal });
  for (const select of filters) select.addEventListener('change', apply, { signal });
  sort?.addEventListener('change', apply, { signal });
  clear?.addEventListener('click', () => {
    resetToDefault();
    search?.focus();
  }, { signal });
  document.addEventListener('tx-theme-change', () => {
    if (document.documentElement.dataset.preset !== 'github') resetToDefault();
  }, { signal });
}
