import { useCallback, useEffect, useRef, useState } from 'react';
import { ChevronLeft, ChevronRight, Minus, Plus, X } from 'lucide-react';
import { t } from '../lib/i18n';

function isZoomableImg(el: EventTarget | null): el is HTMLImageElement {
  if (!(el instanceof HTMLImageElement)) return false;
  if (el.classList.contains('tx-inline-img') || el.classList.contains('tx-lightbox-img')) return false;
  if (el.closest('a[href]')) return false;
  return Boolean(
    el.closest('figure') ||
      el.classList.contains('tx-nb-img') ||
      el.closest('.tx-hover-card') ||
      el.closest('.tx-backlink-snippet'),
  );
}

function captionFor(img: HTMLImageElement): string {
  const fig = img.closest('figure');
  const fc = fig?.querySelector('figcaption');
  if (fc?.textContent?.trim()) return fc.textContent.trim();
  return img.getAttribute('alt') || '';
}

export function Lightbox() {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const stageRef = useRef<HTMLDivElement>(null);
  const imgRef = useRef<HTMLImageElement>(null);
  const closeBtnRef = useRef<HTMLButtonElement>(null);
  const prevBtnRef = useRef<HTMLButtonElement>(null);
  const zoomOutBtnRef = useRef<HTMLButtonElement>(null);

  const [open, setOpen] = useState(false);
  const [gallery, setGallery] = useState<HTMLImageElement[]>([]);
  const [currentIdx, setCurrentIdx] = useState(0);
  const [zoom, setZoom] = useState(1);

  const posRef = useRef({ x: 0, y: 0 });
  const dragRef = useRef<{ id: number; left: number; top: number; x: number; y: number } | null>(null);
  const movedRef = useRef(false);
  const lastFocusedRef = useRef<HTMLElement | null>(null);
  const prevOverflowRef = useRef('');

  const positionImage = useCallback(
    (z: number = zoom) => {
      const img = imgRef.current;
      const stage = stageRef.current;
      if (!img || !stage) return;
      const limitX = Math.max(0, (img.offsetWidth * z - stage.clientWidth) / 2);
      const limitY = Math.max(0, (img.offsetHeight * z - stage.clientHeight) / 2);
      posRef.current.x = Math.max(-limitX, Math.min(limitX, posRef.current.x));
      posRef.current.y = Math.max(-limitY, Math.min(limitY, posRef.current.y));
      img.style.transform = `translate(${posRef.current.x}px,${posRef.current.y}px) scale(${z})`;
    },
    [zoom],
  );

  const applyZoom = useCallback(
    (next: number) => {
      const clamped = Math.max(0.5, Math.min(4, Math.round(next * 100) / 100));
      dragRef.current = null;
      if (clamped <= 1) posRef.current = { x: 0, y: 0 };
      setZoom(clamped);
      positionImage(clamped);
    },
    [positionImage],
  );

  const showIndex = useCallback(
    (idx: number, items: HTMLImageElement[] = gallery) => {
      if (items.length === 0) return;
      const next = ((idx % items.length) + items.length) % items.length;
      setCurrentIdx(next);
      posRef.current = { x: 0, y: 0 };
      setZoom(1);
      requestAnimationFrame(() => positionImage(1));
    },
    [gallery, positionImage],
  );

  const openFor = useCallback((img: HTMLImageElement) => {
    const pageImgs = Array.from(
      document.querySelectorAll<HTMLImageElement>('article figure img, article img.tx-nb-img, main figure img'),
    ).filter(isZoomableImg);
    const unique = Array.from(new Set(pageImgs));
    const idx = unique.indexOf(img);
    const list = idx === -1 ? [img] : unique;
    const startIdx = idx === -1 ? 0 : idx;

    lastFocusedRef.current = img.tabIndex >= 0 ? img : (document.activeElement as HTMLElement | null);
    prevOverflowRef.current = document.body.style.overflow;
    setGallery(list);
    setCurrentIdx(startIdx);
    posRef.current = { x: 0, y: 0 };
    setZoom(1);
    setOpen(true);

    const dialog = dialogRef.current;
    if (dialog && !dialog.open) {
      dialog.hidden = false;
      dialog.showModal();
    }
    document.body.style.overflow = 'hidden';
    requestAnimationFrame(() => {
      closeBtnRef.current?.focus();
      positionImage(1);
    });
  }, [positionImage]);

  const closeLightbox = useCallback(() => {
    const dialog = dialogRef.current;
    if (!dialog || !open) return;
    dragRef.current = null;
    if (dialog.open) dialog.close();
    dialog.hidden = true;
    setOpen(false);
    document.body.style.overflow = prevOverflowRef.current;
    lastFocusedRef.current?.focus?.({ preventScroll: true });
  }, [open]);

  useEffect(() => {
    const viewLabel = t('查看图片', 'View image', '画像を表示');
    const imgs = Array.from(
      document.querySelectorAll<HTMLImageElement>('article figure img, article img.tx-nb-img, main figure img'),
    ).filter(isZoomableImg);

    const keyHandlers: [HTMLImageElement, (ev: KeyboardEvent) => void][] = [];
    for (const img of imgs) {
      img.tabIndex = 0;
      img.setAttribute('role', 'button');
      img.setAttribute('aria-haspopup', 'dialog');
      img.setAttribute('aria-label', `${viewLabel} ${captionFor(img)}`);
      const onKey = (ev: KeyboardEvent) => {
        if (ev.key !== 'Enter' && ev.key !== ' ') return;
        ev.preventDefault();
        openFor(img);
      };
      img.addEventListener('keydown', onKey);
      keyHandlers.push([img, onKey]);
    }

    const onDocClick = (ev: MouseEvent) => {
      if (isZoomableImg(ev.target)) {
        ev.preventDefault();
        openFor(ev.target);
      }
    };
    document.addEventListener('click', onDocClick);

    return () => {
      keyHandlers.forEach(([img, fn]) => img.removeEventListener('keydown', fn));
      document.removeEventListener('click', onDocClick);
    };
  }, [openFor]);

  useEffect(() => {
    const stage = stageRef.current;
    if (!stage || typeof ResizeObserver === 'undefined') return;
    const ro = new ResizeObserver(() => positionImage());
    ro.observe(stage);
    return () => ro.disconnect();
  }, [positionImage]);

  const currentImg = gallery[currentIdx];
  const src = currentImg ? currentImg.currentSrc || currentImg.getAttribute('src') || '' : '';
  const alt = currentImg?.getAttribute('alt') || '';
  const isSmallSvg =
    currentImg && /\.svg(?:$|[?#])/i.test(src) && currentImg.naturalWidth > 0 && currentImg.naturalWidth < 360;
  const cap = currentImg ? captionFor(currentImg) : '';
  const captionText = (gallery.length > 1 ? `${currentIdx + 1} / ${gallery.length}  ` : '') + cap;

  const prevTitle = t('上一张', 'Previous image', '前の画像');
  const nextTitle = t('下一张', 'Next image', '次の画像');
  const zoomOutTitle = t('缩小', 'Zoom out', '縮小');
  const resetTitle = t('重置缩放', 'Reset zoom', '倍率をリセット');
  const zoomInTitle = t('放大', 'Zoom in', '拡大');
  const closeTitle = t('关闭灯箱', 'Close lightbox', '閉じる');
  const pctText = `${Math.round(zoom * 100)}%`;

  return (
    <dialog
      ref={dialogRef}
      className="tx-lightbox-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t('图片灯箱预览', 'Image lightbox', '画像プレビュー')}
      data-zoom={String(zoom)}
      hidden={!open}
      onCancel={(ev) => {
        ev.preventDefault();
        closeLightbox();
      }}
      onClick={(ev) => {
        if (ev.target === dialogRef.current || ev.target === stageRef.current) {
          closeLightbox();
        }
      }}
      onKeyDown={(ev) => {
        if (ev.ctrlKey || ev.metaKey || ev.altKey) return;
        if (ev.key === 'Tab') {
          const first = gallery.length <= 1 ? zoomOutBtnRef.current : prevBtnRef.current;
          if (ev.shiftKey && ev.target === first) {
            ev.preventDefault();
            closeBtnRef.current?.focus();
          } else if (!ev.shiftKey && ev.target === closeBtnRef.current) {
            ev.preventDefault();
            first?.focus();
          }
          return;
        }
        if (ev.key === 'Escape') closeLightbox();
        else if (ev.key === 'ArrowLeft' && gallery.length > 1) showIndex(currentIdx - 1);
        else if (ev.key === 'ArrowRight' && gallery.length > 1) showIndex(currentIdx + 1);
        else if (ev.key === '+' || ev.key === '=') applyZoom(zoom + 0.25);
        else if (ev.key === '-') applyZoom(zoom - 0.25);
        else if (ev.key === '0') applyZoom(1);
        else return;
        ev.preventDefault();
      }}
    >
      <div className="tx-lightbox-toolbar">
        <button
          ref={prevBtnRef}
          type="button"
          className="tx-lightbox-prev"
          title={prevTitle}
          aria-label={prevTitle}
          disabled={gallery.length <= 1}
          onClick={() => showIndex(currentIdx - 1)}
        >
          <ChevronLeft size={18} />
        </button>
        <button
          type="button"
          className="tx-lightbox-next"
          title={nextTitle}
          aria-label={nextTitle}
          disabled={gallery.length <= 1}
          onClick={() => showIndex(currentIdx + 1)}
        >
          <ChevronRight size={18} />
        </button>
        <button
          ref={zoomOutBtnRef}
          type="button"
          className="tx-lightbox-zoom-out"
          title={zoomOutTitle}
          aria-label={zoomOutTitle}
          onClick={() => applyZoom(zoom - 0.25)}
        >
          <Minus size={18} />
        </button>
        <button
          type="button"
          className="tx-lightbox-reset"
          title={resetTitle}
          aria-label={`${resetTitle} (${pctText})`}
          onClick={() => applyZoom(1)}
        >
          {pctText}
        </button>
        <button
          type="button"
          className="tx-lightbox-zoom-in"
          title={zoomInTitle}
          aria-label={zoomInTitle}
          onClick={() => applyZoom(zoom + 0.25)}
        >
          <Plus size={18} />
        </button>
        <button
          ref={closeBtnRef}
          type="button"
          className="tx-lightbox-close"
          title={closeTitle}
          aria-label={closeTitle}
          onClick={closeLightbox}
        >
          <X size={18} />
        </button>
      </div>

      <div
        ref={stageRef}
        className="tx-lightbox-stage"
        onWheel={(ev) => {
          if (!open) return;
          ev.preventDefault();
          applyZoom(zoom + (ev.deltaY < 0 ? 0.25 : -0.25));
        }}
      >
        <img
          ref={imgRef}
          className="tx-lightbox-img"
          src={src || undefined}
          alt={alt}
          draggable={false}
          data-zoomed={zoom > 1 ? 'true' : 'false'}
          style={isSmallSvg ? { width: 'min(480px, 72vw)' } : undefined}
          onLoad={() => positionImage()}
          onPointerDown={(ev) => {
            if (!ev.isPrimary || ev.button !== 0) return;
            movedRef.current = false;
            if (zoom <= 1) return;
            dragRef.current = {
              id: ev.pointerId,
              left: ev.clientX,
              top: ev.clientY,
              x: posRef.current.x,
              y: posRef.current.y,
            };
            ev.currentTarget.setPointerCapture(ev.pointerId);
          }}
          onPointerMove={(ev) => {
            const drag = dragRef.current;
            if (!drag || drag.id !== ev.pointerId) return;
            const dx = ev.clientX - drag.left;
            const dy = ev.clientY - drag.top;
            if (!movedRef.current && Math.hypot(dx, dy) < 4) return;
            movedRef.current = true;
            posRef.current = { x: drag.x + dx, y: drag.y + dy };
            positionImage();
          }}
          onLostPointerCapture={(ev) => {
            if (dragRef.current?.id === ev.pointerId) dragRef.current = null;
          }}
          onClick={(ev) => {
            ev.stopPropagation();
            if (movedRef.current) return;
            applyZoom(zoom > 1 ? 1 : 2);
          }}
        />
      </div>

      <div className="tx-lightbox-caption" aria-live="polite" hidden={!captionText}>
        {captionText}
      </div>
    </dialog>
  );
}
