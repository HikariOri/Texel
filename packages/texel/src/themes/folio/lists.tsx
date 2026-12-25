import React from 'react';
import { Search, X } from 'lucide-react';
import type { PageRenderEnv } from '../../ssg/pages.js';
import { ui, uiAttr } from '../../ssg/ui-language.js';

export interface FolioFilterSpec {
  name: 'tag' | 'category' | 'year';
  label: string;
  options: string[];
}

export function FolioListToolbar({
  env,
  kind,
  filters,
  total,
}: {
  env: PageRenderEnv;
  kind: 'books' | 'posts' | 'archives' | 'tags';
  filters: FolioFilterSpec[];
  total: number;
}) {
  if (!env.config.theme.folio) return null;
  const sortOptions =
    kind === 'books'
      ? [
          { value: 'default', label: 'VOL. 01–99' },
          { value: 'title', label: 'A–Z' },
          { value: 'metric', label: 'Ch. ↓' },
        ]
      : kind === 'posts'
        ? [
            { value: 'default', label: ui(env.i18n, 'latest') },
            { value: 'title', label: 'A–Z' },
            { value: 'metric', label: 'Min ↓' },
          ]
        : [];

  return (
    <div className="tx-fl-only tx-fl-toolbar" data-fl-toolbar={kind}>
      <div className="tx-fl-search-box">
        <Search size={15} aria-hidden="true" />
        <input
          type="search"
          data-fl-search-input=""
          {...uiAttr(env.i18n, 'placeholder', 'findPost')}
          {...uiAttr(env.i18n, 'aria-label', 'findPost')}
        />
      </div>
      {filters
        .filter((f) => f.options.length > 0)
        .map((f) => (
          <select key={f.name} className="tx-fl-select" data-fl-filter={f.name} aria-label={f.label}>
            <option value="">{f.label}</option>
            {f.options.map((opt) => (
              <option key={opt} value={opt}>
                {opt}
              </option>
            ))}
          </select>
        ))}
      {sortOptions.length > 0 && (
        <select className="tx-fl-select" data-fl-sort="" aria-label="Sort">
          {sortOptions.map((o) => (
            <option key={o.value} value={o.value}>
              {o.label}
            </option>
          ))}
        </select>
      )}
      <span className="tx-fl-toolbar-count" data-fl-count="" data-fl-total={String(total)}>
        {String(total).padStart(2, '0')}
      </span>
      <button type="button" className="tx-fl-clear" data-fl-clear="" hidden>
        <X size={13} aria-hidden="true" />
      </button>
    </div>
  );
}
