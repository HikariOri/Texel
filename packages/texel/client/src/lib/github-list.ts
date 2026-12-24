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
  const filters = Array.from(head.querySelectorAll<HTMLSelectElement>('select[data-gh-filter]'));
  const sort = head.querySelector<HTMLSelectElement>('select[data-gh-sort]');
  const status = head.querySelector<HTMLElement>('.tx-gh-list-status');
  const summary = head.querySelector<HTMLElement>('.tx-gh-list-summary');
  const clear = head.querySelector<HTMLButtonElement>('.tx-gh-list-clear');
  const empty = head.querySelector<HTMLElement>('.tx-gh-list-empty');

  const resetToDefault = () => {
    if (search) search.value = '';
    for (const select of filters) select.value = '';
    if (sort) sort.value = 'default';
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

    let visible = 0;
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
        visible++;
        if (visibleTagSlugs && item.id) visibleTagSlugs.add(item.id);
      }
      if (workList) workList.append(item);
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
