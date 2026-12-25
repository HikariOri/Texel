import { useCallback, useLayoutEffect, useRef, useState } from 'react';
import { autoUpdate, computePosition, flip, offset, shift } from '@floating-ui/dom';
import { populateRichPreview, renderMathInContainer } from '../lib/math';
import type { SearchItem } from '../types';

interface Props {
  searchById: Record<string, SearchItem>;
  previewsById: Record<string, string>;
}

interface ActivePreview {
  anchor: HTMLElement;
  item: SearchItem;
}

export function HoverPreview({ searchById, previewsById }: Props) {
  const [active, setActive] = useState<ActivePreview | null>(null);
  const [mathReady, setMathReady] = useState(false);
  const cardRef = useRef<HTMLDivElement>(null);
  const bodyRef = useRef<HTMLDivElement>(null);
  const showTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const hideTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const clearTimers = useCallback(() => {
    if (showTimerRef.current) {
      clearTimeout(showTimerRef.current);
      showTimerRef.current = null;
    }
    if (hideTimerRef.current) {
      clearTimeout(hideTimerRef.current);
      hideTimerRef.current = null;
    }
  }, []);

  const hideCard = useCallback(() => {
    clearTimers();
    setActive(null);
  }, [clearTimers]);

  const scheduleHide = useCallback(() => {
    if (showTimerRef.current) {
      clearTimeout(showTimerRef.current);
      showTimerRef.current = null;
    }
    if (hideTimerRef.current) clearTimeout(hideTimerRef.current);
    hideTimerRef.current = setTimeout(() => setActive(null), 180);
  }, []);

  useLayoutEffect(() => {
    const links = Array.from(document.querySelectorAll<HTMLElement>('.tx-ref[data-target], a.tx-cite, a[data-note]'));
    if (links.length === 0) return;

    const cleanups: (() => void)[] = [];
    for (const el of links) {
      const targetId = el.classList.contains('tx-cite')
        ? `bib:${el.dataset.bibKey || ''}`
        : el.dataset.target || '';
      const item: SearchItem | undefined = el.dataset.note
        ? {id:el.dataset.note,kind:'footnote',kind_label:el.dataset.label,number:el.textContent ?? '',href:'#'+el.dataset.note}
        : searchById[targetId] || window.TEXEL_EXTERNAL?.[targetId];
      if (!item) continue;

      const scheduleShow = () => {
        clearTimers();
        showTimerRef.current = setTimeout(() => {
          setMathReady(false);
          setActive({ anchor: el, item });
        }, 240);
      };
      const onUnavailableClick = () => {
        clearTimers();
        setMathReady(false);
        setActive({ anchor: el, item });
      };

      el.addEventListener('mouseenter', scheduleShow);
      el.addEventListener('focusin', scheduleShow);
      el.addEventListener('mouseleave', scheduleHide);
      el.addEventListener('focusout', scheduleHide);
      if (el.classList.contains('tx-unavailable')) {
        el.addEventListener('click', onUnavailableClick);
      }
      cleanups.push(() => {
        el.removeEventListener('mouseenter', scheduleShow);
        el.removeEventListener('focusin', scheduleShow);
        el.removeEventListener('mouseleave', scheduleHide);
        el.removeEventListener('focusout', scheduleHide);
        if (el.classList.contains('tx-unavailable')) {
          el.removeEventListener('click', onUnavailableClick);
        }
      });
    }

    const onScroll = () => setActive(null);
    const onKeyDown = (ev: KeyboardEvent) => {
      if (ev.key === 'Escape') hideCard();
    };
    window.addEventListener('scroll', onScroll, { passive: true });
    document.addEventListener('keydown', onKeyDown);

    return () => {
      cleanups.forEach((fn) => fn());
      window.removeEventListener('scroll', onScroll);
      document.removeEventListener('keydown', onKeyDown);
      clearTimers();
    };
  }, [searchById, clearTimers, hideCard, scheduleHide]);

  useLayoutEffect(() => {
    const card = cardRef.current;
    const body = bodyRef.current;
    if (!active || !card || !body) return;
    let cancelled = false;

    const updatePos = () => {
      void computePosition(active.anchor, card, {
        strategy: 'fixed',
        placement: 'bottom-start',
        middleware: [offset(8), flip({ padding: 12 }), shift({ padding: 12 })],
      }).then(({ x, y }) => {
        if (!cancelled && cardRef.current) {
          cardRef.current.style.left = `${Math.round(x)}px`;
          cardRef.current.style.top = `${Math.round(y)}px`;
        }
      });
    };

    const stopAuto = autoUpdate(active.anchor, card, updatePos);
    const { note, citations } = active.anchor.dataset;
    body.replaceChildren();
    if (note) {
      const content = document.getElementById(note)?.querySelector('.tx-note-content');
      if (content) body.append(content.cloneNode(true));
    } else if (citations) {
      const entries: {key:string;label:string}[] = JSON.parse(citations);
      for (const {key,label} of entries) {
        const entry = document.createElement('div');
        const id = 'bib:'+key;
        populateRichPreview(entry,previewsById[id],searchById[id]?.preview ?? key,true);
        if (label) {
          const location = document.createElement('strong');
          location.textContent = label;
          entry.prepend(location);
        }
        body.append(entry);
      }
    } else {
      populateRichPreview(body,previewsById[active.item.id],active.item.preview,true);
    }
    body.querySelectorAll('[id]').forEach(el=>el.removeAttribute('id'));
    const hasContent = body.hasChildNodes();
    updatePos();

    if (hasContent) {
      void renderMathInContainer(body).then(() => {
        if (!cancelled) {
          setMathReady(true);
          updatePos();
        }
      });
    } else {
      setMathReady(true);
    }
    return () => {
      cancelled = true;
      stopAuto();
    };
  }, [active, previewsById]);

  if (!active) return null;

  const { item } = active;
  const source = active.anchor.dataset.source ?? '';
  const titleParts: string[] = [];
  if (item.kind_label) titleParts.push(item.kind_label);
  if (item.number) titleParts.push(item.number);
  if (item.title) titleParts.push(item.title);

  return (
    <div
      ref={cardRef}
      className="tx-hover-card"
      role="tooltip"
      data-preview-id={item.id}
      data-preview-math-ready={mathReady ? 'true' : undefined}
      onMouseEnter={() => {
        if (hideTimerRef.current) {
          clearTimeout(hideTimerRef.current);
          hideTimerRef.current = null;
        }
      }}
      onMouseLeave={scheduleHide}
    >
      <div className="tx-hover-card-header">
        {titleParts.join(' ') || item.id}
        {document.body.dataset.previewIds === 'true' && <span className="tx-hover-card-id">#{item.id}</span>}
      </div>
      {source && <div className="tx-hover-card-context">{source}</div>}
      <div ref={bodyRef} className="tx-hover-card-body tx-prose" />
    </div>
  );
}
