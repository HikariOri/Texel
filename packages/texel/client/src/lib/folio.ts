/**
 * Client-side progressive enhancement for the Folio Swiss Editorial theme:
 * - Home essay category filter pills
 * - Books / Posts offline search, filter, and sort toolbar
 * - Blog post sticky right-rail outline scrollspy
 */
export function initFolio(signal: AbortSignal): void {
  // 1. Home essay category chips
  const homeEssays = document.querySelector<HTMLElement>('[data-fl-home-essays]');
  if (homeEssays) {
    const chips = Array.from(homeEssays.querySelectorAll<HTMLButtonElement>('[data-fl-cat]'));
    const cards = Array.from(homeEssays.querySelectorAll<HTMLElement>('[data-fl-category]'));
    for (const chip of chips) {
      chip.addEventListener(
        'click',
        () => {
          const selected = chip.dataset.flCat ?? '';
          for (const c of chips) c.setAttribute('aria-pressed', String(c === chip));
          for (const card of cards) {
            card.hidden = Boolean(selected && card.dataset.flCategory !== selected);
          }
        },
        { signal },
      );
    }
  }

  // 2. Books & Posts offline toolbar
  const toolbar = document.querySelector<HTMLElement>('[data-fl-toolbar]');
  if (toolbar) {
    const kind = toolbar.dataset.flToolbar ?? '';
    const list = document.querySelector<HTMLElement>(`[data-fl-list="${kind}"]`);
    if (list) {
      const items = Array.from(list.querySelectorAll<HTMLElement>('[data-fl-order]'));
      const searchInput = toolbar.querySelector<HTMLInputElement>('[data-fl-search-input]');
      const selects = Array.from(toolbar.querySelectorAll<HTMLSelectElement>('[data-fl-filter]'));
      const sortSelect = toolbar.querySelector<HTMLSelectElement>('[data-fl-sort]');
      const countEl = toolbar.querySelector<HTMLElement>('[data-fl-count]');
      const clearBtn = toolbar.querySelector<HTMLButtonElement>('[data-fl-clear]');

      const apply = () => {
        const q = (searchInput?.value ?? '').trim().toLowerCase();
        const activeFilters = selects
          .map((s) => ({ name: s.dataset.flFilter ?? '', value: s.value }))
          .filter((f) => f.value !== '');
        const sort = sortSelect?.value ?? 'default';

        let visible = 0;
        for (const item of items) {
          let ok = true;
          if (q && !(item.dataset.flSearch ?? '').includes(q)) ok = false;
          for (const f of activeFilters) {
            if (f.name === 'tag') {
              if (!(item.dataset.flTags ?? '').includes(`|${f.value}|`)) ok = false;
            } else if (f.name === 'category') {
              if ((item.dataset.flCategory ?? '') !== f.value) ok = false;
            }
          }
          item.hidden = !ok;
          if (ok) visible += 1;
        }

        const ordered = [...items].sort((a, b) => {
          if (sort === 'title') {
            return (a.dataset.flTitleSort ?? '').localeCompare(b.dataset.flTitleSort ?? '');
          }
          if (sort === 'metric') {
            return Number(b.dataset.flMetric ?? 0) - Number(a.dataset.flMetric ?? 0);
          }
          return Number(a.dataset.flOrder ?? 0) - Number(b.dataset.flOrder ?? 0);
        });
        for (const item of ordered) list.appendChild(item);

        if (countEl) countEl.textContent = String(visible).padStart(2, '0');
        if (clearBtn) clearBtn.hidden = !q && activeFilters.length === 0 && sort === 'default';
      };

      searchInput?.addEventListener('input', apply, { signal });
      for (const s of selects) s.addEventListener('change', apply, { signal });
      sortSelect?.addEventListener('change', apply, { signal });
      clearBtn?.addEventListener(
        'click',
        () => {
          if (searchInput) searchInput.value = '';
          for (const s of selects) s.value = '';
          if (sortSelect) sortSelect.value = 'default';
          apply();
        },
        { signal },
      );
    }
  }

  // 3. Blog post sticky right-rail scrollspy
  const spyNav = document.querySelector<HTMLElement>('[data-fl-scrollspy]');
  if (spyNav) {
    const links = Array.from(spyNav.querySelectorAll<HTMLAnchorElement>('a[href^="#"]'));
    const targets = links
      .map((a) => ({ link: a, el: document.getElementById(a.getAttribute('href')!.slice(1)) }))
      .filter((t): t is { link: HTMLAnchorElement; el: HTMLElement } => t.el !== null);
    if (targets.length > 0) {
      const update = () => {
        const cutoff = 110;
        let active = targets[0];
        for (const t of targets) {
          if (t.el.getBoundingClientRect().top <= cutoff) active = t;
          else break;
        }
        for (const t of targets) {
          t.link.classList.toggle('is-active', t === active);
        }
      };
      update();
      window.addEventListener('scroll', update, { passive: true, signal });
      window.addEventListener('hashchange', update, { signal });
    }
  }
}
