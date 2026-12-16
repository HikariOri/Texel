import './types';

(function () {
  const THEME_KEY = 'texel-theme';
  const FONT_KEY = 'texel-font';
  const SIDEBAR_COLLAPSE_KEY = 'texel-sidebar-collapsed';
  const SIDEBAR_WIDTH_KEY = 'texel-sidebar-width';
  const root = document.documentElement;

  function readStore(key: string): string | null {
    try {
      return window.localStorage.getItem(key);
    } catch {
      return null;
    }
  }

  function writeStore(key: string, val: string): void {
    try {
      window.localStorage.setItem(key, val);
    } catch {
      /* ignore */
    }
  }

  function storedTheme(): 'light' | 'dark' | null {
    const v = readStore(THEME_KEY);
    return v === 'light' || v === 'dark' ? v : null;
  }

  function storedFont(): 'sans' | 'serif' | null {
    const v = readStore(FONT_KEY);
    return v === 'sans' || v === 'serif' ? v : null;
  }

  const mq = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
  const systemTheme = (): 'light' | 'dark' => (mq && mq.matches ? 'dark' : 'light');
  const currentTheme = (): 'light' | 'dark' => (root.getAttribute('data-theme') === 'dark' ? 'dark' : 'light');
  const currentFont = (): 'sans' | 'serif' => (root.getAttribute('data-font') === 'serif' ? 'serif' : 'sans');

  const lang = (root.lang || '').toLowerCase();
  const zh = lang.startsWith('zh');
  const ja = lang.startsWith('ja');

  function syncTheme(): void {
    const dark = currentTheme() === 'dark';
    const label = dark ? (zh ? '浅色' : ja ? 'ライト' : 'Light') : (zh ? '深色' : ja ? 'ダーク' : 'Dark');
    const aria = dark
      ? (zh ? '切换到浅色主题' : ja ? 'ライトテーマへ切り替え' : 'Switch to light theme')
      : (zh ? '切换到深色主题' : ja ? 'ダークテーマへ切り替え' : 'Switch to dark theme');
    document.querySelectorAll<HTMLElement>('.tx-theme-toggle').forEach((btn) => {
      const lbl = btn.querySelector('.tx-btn-label');
      if (lbl) lbl.textContent = label;
      else btn.textContent = label;
      btn.setAttribute('aria-pressed', dark ? 'true' : 'false');
      btn.setAttribute('aria-label', aria);
      btn.setAttribute('title', aria);
    });
  }

  function syncFont(): void {
    const serif = currentFont() === 'serif';
    const label = serif ? (zh ? '无衬线' : ja ? 'ゴシック' : 'Sans') : (zh ? '衬线' : ja ? '明朝' : 'Serif');
    const aria = serif
      ? (zh ? '切换为无衬线正文' : ja ? 'ゴシック体へ切り替え' : 'Switch to sans-serif font')
      : (zh ? '切换为衬线正文' : ja ? '明朝体へ切り替え' : 'Switch to serif font');
    document.querySelectorAll<HTMLElement>('.tx-font-toggle').forEach((btn) => {
      const lbl = btn.querySelector('.tx-btn-label');
      if (lbl) lbl.textContent = label;
      else btn.textContent = label;
      btn.setAttribute('aria-pressed', serif ? 'true' : 'false');
      btn.setAttribute('aria-label', aria);
      btn.setAttribute('title', aria);
    });
  }

  function applyTheme(theme: 'light' | 'dark', persist: boolean): void {
    root.setAttribute('data-theme', theme);
    if (persist) writeStore(THEME_KEY, theme);
    syncTheme();
    document.dispatchEvent(new CustomEvent('tx-theme-change', { detail: { theme } }));
  }

  function applyFont(font: 'sans' | 'serif', persist: boolean): void {
    root.setAttribute('data-font', font);
    if (persist) writeStore(FONT_KEY, font);
    syncFont();
    document.dispatchEvent(new CustomEvent('tx-font-change', { detail: { font } }));
  }

  root.setAttribute('data-theme', storedTheme() || systemTheme());
  root.setAttribute('data-font', storedFont() || 'sans');
  if (readStore(SIDEBAR_COLLAPSE_KEY) === 'true') {
    root.setAttribute('data-sidebar', 'collapsed');
  }
  const savedW = Number(readStore(SIDEBAR_WIDTH_KEY));
  if (savedW >= 210 && savedW <= 420) {
    root.style.setProperty('--tx-sidebar-w', `${Math.round(savedW)}px`);
  }

  if (mq && mq.addEventListener) {
    mq.addEventListener('change', () => {
      if (!storedTheme()) applyTheme(systemTheme(), false);
    });
  }

  document.addEventListener('DOMContentLoaded', () => {
    syncTheme();
    syncFont();
    document.querySelectorAll('.tx-theme-toggle').forEach((btn) => {
      btn.addEventListener('click', () => {
        applyTheme(currentTheme() === 'dark' ? 'light' : 'dark', true);
      });
    });
    document.querySelectorAll('.tx-font-toggle').forEach((btn) => {
      btn.addEventListener('click', () => {
        applyFont(currentFont() === 'serif' ? 'sans' : 'serif', true);
      });
    });
  });

  window.texelTheme = {
    get: currentTheme,
    set: (t: string) => applyTheme(t === 'dark' ? 'dark' : 'light', true),
  };
  window.texelFont = {
    get: currentFont,
    set: (f: string) => applyFont(f === 'serif' ? 'serif' : 'sans', true),
  };
})();
