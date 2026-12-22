import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import * as Dialog from '@radix-ui/react-dialog';
import Fuse from 'fuse.js';
import clsx from 'clsx';
import { BookOpen, FileText, Hash, Search, X } from 'lucide-react';
import { populateRichPreview, renderMathInContainer, resolveHrefFromRoot } from '../lib/math';
import { detectLang, kindLabel, t } from '../lib/i18n';
import type { SearchItem } from '../types';

interface Props {
  items: SearchItem[];
  previewsById: Record<string, string>;
}

function RichPreview({
  richHtml,
  fallbackText,
  stripLinks,
}: {
  richHtml?: string;
  fallbackText?: string;
  stripLinks: boolean;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!ref.current) return;
    populateRichPreview(ref.current, richHtml, fallbackText, stripLinks);
  }, [richHtml, fallbackText, stripLinks]);
  return <div ref={ref} className="tx-search-item-preview" />;
}

const KIND_ORDER = ['blog', 'book', 'chapter', 'section', 'theorem', 'definition', 'lemma', 'proposition', 'corollary', 'example', 'remark', 'proof', 'figure', 'table', 'equation', 'video', 'bibliography'];

function kindRank(k: string): number {
  const idx = KIND_ORDER.indexOf(k);
  return idx === -1 ? KIND_ORDER.length : idx;
}

function KindIcon({ kind }: { kind: string }) {
  if (kind === 'book' || kind === 'chapter') return <BookOpen size={15} />;
  if (kind === 'blog' || kind === 'section') return <FileText size={15} />;
  return <Hash size={15} />;
}

export function SearchPalette({ items, previewsById }: Props) {
  const isGithub = typeof document !== 'undefined' && document.documentElement.dataset.preset === 'github';
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [kind, setKind] = useState('all');
  const [activeIndex, setActiveIndex] = useState(() => (isGithub ? -1 : 0));
  const [mathReady, setMathReady] = useState(false);

  const inputRef = useRef<HTMLInputElement>(null);
  const resultsRef = useRef<HTMLUListElement>(null);
  const renderSeqRef = useRef(0);

  const language = detectLang();
  const kinds = useMemo(() => {
    const map: Record<string, string> = Object.create(null);
    for (const it of items) {
      if (!map[it.kind]) map[it.kind] = kindLabel(it.kind, it.kind_label);
    }
    return Object.keys(map)
      .sort()
      .map((k) => ({ key: k, label: `${map[k]} (${k})` }));
  }, [items, language]);

  const kindFiltered = useMemo(
    () => (kind === 'all' ? items : items.filter((it) => it.kind === kind)),
    [items, kind],
  );

  const fuse = useMemo(
    () =>
      new Fuse(kindFiltered, {
        includeScore: true,
        ignoreLocation: true,
        threshold: 0.35,
        keys: [
          { name: 'id', weight: 3.0 },
          { name: 'number', weight: 2.5 },
          { name: 'title', weight: 2.2 },
          { name: 'context', weight: 1.4 },
          { name: 'kind_label', weight: 1.2 },
          { name: 'text', weight: 0.8 },
        ],
      }),
    [kindFiltered],
  );

  const matched = useMemo(() => {
    const q = query.trim();
    if (!q) {
      return [...kindFiltered].sort((a, b) => {
        const ra = kindRank(a.kind);
        const rb = kindRank(b.kind);
        if (ra !== rb) return ra - rb;
        if (a.kind !== b.kind) return a.kind < b.kind ? -1 : 1;
        return a.id < b.id ? -1 : a.id > b.id ? 1 : 0;
      });
    }
    const qLow = q.toLowerCase();
    // Exact / substring matches first, then Fuse.js fuzzy matches
    const exactOrSub: { rank: number; item: SearchItem }[] = [];
    const seen = new Set<string>();
    for (const it of kindFiltered) {
      const idLow = (it.id || '').toLowerCase();
      const numLow = (it.number || '').toLowerCase();
      const titleLow = (it.title || '').toLowerCase();
      let rank = 0;
      if (idLow === qLow || numLow === qLow) rank = 100;
      else if (idLow.includes(qLow)) rank = 80;
      else if (titleLow.includes(qLow)) rank = 70;
      if (rank > 0) {
        exactOrSub.push({ rank, item: it });
        seen.add(it.id);
      }
    }
    exactOrSub.sort((a, b) =>
      b.rank !== a.rank ? b.rank - a.rank : a.item.id < b.item.id ? -1 : a.item.id > b.item.id ? 1 : 0,
    );

    const fuzzyHits = fuse
      .search(q)
      .map((r) => r.item)
      .filter((it) => !seen.has(it.id));

    return [...exactOrSub.map((e) => e.item), ...fuzzyHits];
  }, [kindFiltered, fuse, query]);

  const visible = useMemo(() => {
    if (!query.trim() && kind === 'all') {
      const grouped: SearchItem[] = [];
      const perKind: Record<string, number> = Object.create(null);
      for (const it of matched) {
        const n = perKind[it.kind] ?? 0;
        if (n >= 5) continue;
        perKind[it.kind] = n + 1;
        grouped.push(it);
        if (grouped.length >= 40) break;
      }
      return grouped;
    }
    return matched.slice(0, 40);
  }, [matched, query, kind]);

  const [dialogBounds, setDialogBounds] = useState<{ left: number; right: number } | null>(null);

  const measureBounds = useCallback(() => {
    if (document.documentElement.dataset.preset !== 'github' || window.innerWidth < 1012) {
      setDialogBounds(null);
      return;
    }
    const anchorRight =
      document.querySelector<HTMLElement>('.tx-topbar .tx-gh-command') ??
      document.querySelector<HTMLElement>('.tx-topbar .tx-search-trigger');
    const anchorLeft =
      document.querySelector<HTMLElement>('.tx-topbar .tx-gh-mark') ??
      document.querySelector<HTMLElement>('.tx-topbar .tx-nav-menu-toggle');
    if (!anchorRight || !anchorLeft) {
      setDialogBounds(null);
      return;
    }
    const left = Math.max(8, Math.round(anchorLeft.getBoundingClientRect().right + 1));
    const right = Math.max(8, Math.round(window.innerWidth - anchorRight.getBoundingClientRect().right - 14));
    if (window.innerWidth - left - right < 360) {
      setDialogBounds(null);
      return;
    }
    setDialogBounds({ left, right });
  }, []);

  const openSearch = useCallback(() => {
    measureBounds();
    setOpen(true);
    setActiveIndex(document.documentElement.dataset.preset === 'github' ? -1 : 0);
  }, [measureBounds]);

  const closeSearch = useCallback(() => {
    setOpen(false);
  }, []);

  useEffect(() => {
    const triggers = Array.from(document.querySelectorAll<HTMLElement>('.tx-search-trigger, .tx-gh-command'));
    if (triggers.length === 0) return;
    triggers.forEach((btn) => btn.addEventListener('click', openSearch));

    const onKeyDown = (ev: KeyboardEvent) => {
      if (document.querySelector('dialog[open]')) return;
      const tag = (document.activeElement?.tagName || '').toLowerCase();
      const inField = tag === 'input' || tag === 'textarea' || tag === 'select';
      if ((ev.key === 'k' || ev.key === 'K') && (ev.ctrlKey || ev.metaKey)) {
        ev.preventDefault();
        if (!open) {
          measureBounds();
          setActiveIndex(document.documentElement.dataset.preset === 'github' ? -1 : 0);
        }
        setOpen((prev) => !prev);
      } else if (ev.key === '/' && !inField && !open) {
        ev.preventDefault();
        openSearch();
      }
    };
    const onResize = () => {
      if (open) measureBounds();
    };
    document.addEventListener('keydown', onKeyDown);
    window.addEventListener('resize', onResize);
    return () => {
      triggers.forEach((btn) => btn.removeEventListener('click', openSearch));
      document.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('resize', onResize);
    };
  }, [open, openSearch, measureBounds]);

  useEffect(() => {
    if (!open || !resultsRef.current) return;
    setMathReady(false);
    renderSeqRef.current += 1;
    const seq = renderSeqRef.current;
    void renderMathInContainer(resultsRef.current).then(() => {
      if (seq === renderSeqRef.current) {
        setMathReady(true);
      }
    });
  }, [open, visible]);

  useEffect(() => {
    setActiveIndex(document.documentElement.dataset.preset === 'github' ? -1 : 0);
  }, [query, kind]);

  const handleKeyDown = (ev: React.KeyboardEvent) => {
    if (visible.length === 0) return;
    if (ev.key === 'ArrowDown') {
      ev.preventDefault();
      setActiveIndex((i) => Math.min(visible.length - 1, i + 1));
    } else if (ev.key === 'ArrowUp') {
      ev.preventDefault();
      setActiveIndex((i) => (isGithub ? Math.max(-1, i - 1) : Math.max(0, i - 1)));
    } else if (ev.key === 'Enter' && document.activeElement === inputRef.current) {
      const chosen = visible[activeIndex >= 0 ? activeIndex : 0];
      if (chosen) {
        ev.preventDefault();
        closeSearch();
        window.location.href = resolveHrefFromRoot(chosen.href);
      }
    }
  };

  if (items.length === 0 && document.querySelectorAll('.tx-search-trigger, .tx-gh-command').length === 0) {
    return null;
  }

  const cap = 40;
  const statusText = t(
    `匹配 ${matched.length} 项${matched.length > cap ? `（显示前 ${cap} 项）` : ''}`,
    `${matched.length} matches${matched.length > cap ? ` (showing first ${cap})` : ''}`,
    `${matched.length} 件一致${matched.length > cap ? `（先頭 ${cap} 件を表示）` : ''}`,
  );

  const kindSelect = (
    <select
      className="tx-search-kind"
      aria-label={t('按类型筛选', 'Filter by kind', '種類で絞り込み')}
      value={kind}
      onChange={(ev) => setKind(ev.target.value)}
    >
      <option value="all">{t('全部类型', 'All kinds', 'すべての種類')}</option>
      {kinds.map((k) => (
        <option key={k.key} value={k.key}>
          {k.label}
        </option>
      ))}
    </select>
  );

  return (
    <Dialog.Root open={open} onOpenChange={setOpen}>
      <Dialog.Portal>
        <Dialog.Overlay className="tx-search-backdrop" />
        <Dialog.Content
          className="tx-search-dialog"
          style={
            dialogBounds
              ? ({ '--tx-gh-search-left': `${dialogBounds.left}px`, '--tx-gh-search-right': `${dialogBounds.right}px` } as React.CSSProperties)
              : undefined
          }
          aria-describedby={undefined}
          onOpenAutoFocus={(ev) => {
            ev.preventDefault();
            inputRef.current?.focus();
          }}
          onKeyDown={handleKeyDown}
        >
          <Dialog.Title className="sr-only">
            {t('对象搜索', 'Object Search', 'オブジェクト検索')}
          </Dialog.Title>

          <div className="tx-search-controls">
            <div className="tx-search-field">
              <Search size={16} aria-hidden="true" style={{ color: 'var(--tx-muted)', flexShrink: 0 }} />
              <input
                ref={inputRef}
                type="search"
                className="tx-search-input"
                value={query}
                onChange={(ev) => setQuery(ev.target.value)}
                placeholder={t(
                  '按 ID、标题、编号或正文模糊搜索…',
                  'Fuzzy search by ID, title, number, or text...',
                  'ID・タイトル・番号・本文で検索…',
                )}
              />
              <Dialog.Close asChild>
                <button
                  type="button"
                  className="tx-search-close"
                  aria-label={t('关闭', 'Close', '閉じる')}
                >
                  <X size={15} aria-hidden="true" />
                </button>
              </Dialog.Close>
            </div>
            {!isGithub && kindSelect}
          </div>

          {!isGithub && <div className="tx-search-status">{statusText}</div>}

          <ul
            ref={resultsRef}
            className="tx-search-results"
            data-search-math-ready={mathReady ? 'true' : 'false'}
          >
            {visible.map((item, idx) => {
              const parts = [item.kind_label || item.kind];
              if (item.number) parts.push(item.number);
              if (item.title) parts.push(item.title);
              const ghTitle = item.title
                ? item.number
                  ? `${item.number} ${item.title}`
                  : item.title
                : item.id;
              const richHtml = previewsById[item.id];
              const showGroup =
                !query.trim() && kind === 'all' && (idx === 0 || visible[idx - 1].kind !== item.kind);
              return (
                <li key={item.id}>
                  {showGroup && (
                    <div className="tx-gh-only tx-search-group">
                      {kindLabel(item.kind, item.kind_label)}
                    </div>
                  )}
                  <a
                    href={resolveHrefFromRoot(item.href)}
                    data-search-id={item.id}
                    className={clsx(idx === activeIndex && 'is-selected')}
                    onMouseEnter={isGithub ? undefined : () => setActiveIndex(idx)}
                    onClick={closeSearch}
                  >
                    <span className="tx-gh-only tx-search-item-icon" aria-hidden="true">
                      <KindIcon kind={item.kind} />
                    </span>
                    <span className="tx-search-item-main">
                      <div className="tx-search-item-head">
                        {isGithub ? ghTitle : `${parts.join(' ')} [${item.id}]`}
                      </div>
                      {item.context && <div className="tx-search-item-context">{item.context}</div>}
                      {(richHtml || item.preview) && (
                        <RichPreview richHtml={richHtml} fallbackText={item.preview} stripLinks />
                      )}
                    </span>
                    <span className="tx-gh-only tx-search-item-action" aria-hidden="true">
                      Jump to
                    </span>
                  </a>
                </li>
              );
            })}
          </ul>

          {isGithub && (
            <div className="tx-search-footer">
              <div className="tx-search-status">{statusText}</div>
              {kindSelect}
            </div>
          )}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
