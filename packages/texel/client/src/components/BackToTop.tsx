import { useLayoutEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { ArrowUp } from 'lucide-react';
import { t } from '../lib/i18n';

export function BackToTop() {
  const [visible, setVisible] = useState(false);
  const [pct, setPct] = useState(0);
  const stateRef = useRef({ visible: false, pct: 0 });

  useLayoutEffect(() => {
    const progressBar = document.querySelector<HTMLElement>('.tx-reading-progress');
    const update = (syncState: boolean) => {
      const doc = document.documentElement;
      const maxScroll = Math.max(0, doc.scrollHeight - window.innerHeight);
      const y = window.scrollY || doc.scrollTop || 0;
      const ratio = maxScroll > 0 ? Math.max(0, Math.min(1, y / maxScroll)) : 0;
      if (progressBar) {
        progressBar.style.transform = `scaleX(${ratio.toFixed(4)})`;
        progressBar.style.opacity = maxScroll >= 160 && y > 8 ? '1' : '0';
      }
      const nextVisible = !(maxScroll < 200 || y < 140);
      const nextPct = nextVisible ? Math.round(ratio * 100) : stateRef.current.pct;
      if (nextVisible !== stateRef.current.visible || nextPct !== stateRef.current.pct) {
        stateRef.current = { visible: nextVisible, pct: nextPct };
        const commit = () => {
          setVisible(nextVisible);
          setPct(nextPct);
        };
        if (syncState) flushSync(commit);
        else commit();
      }
    };
    const onScroll = () => update(true);
    const onResize = () => update(false);
    window.addEventListener('scroll', onScroll, { passive: true });
    window.addEventListener('resize', onResize, { passive: true });
    update(false);
    return () => {
      window.removeEventListener('scroll', onScroll);
      window.removeEventListener('resize', onResize);
    };
  }, []);

  const label = t('回到顶部', 'Back to top', 'トップへ戻る');

  return (
    <button
      type="button"
      className="tx-back-to-top"
      hidden={!visible}
      aria-label={label}
      title={label}
      onClick={(ev) => {
        ev.currentTarget.blur();
        const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
        window.scrollTo({ top: 0, behavior: reduced ? 'auto' : 'smooth' });
      }}
    >
      <ArrowUp size={14} aria-hidden="true" />
      <span className="tx-btt-pct">{pct}%</span>
    </button>
  );
}
