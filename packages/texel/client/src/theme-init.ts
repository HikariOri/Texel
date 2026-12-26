import './types';
import { swapUiLabels } from './lib/i18n';

(function () {
  const THEME_KEY = 'texel-theme';
  const FONT_KEY = 'texel-font';
  const SIDEBAR_COLLAPSE_KEY = 'texel-sidebar-collapsed';
  const SIDEBAR_WIDTH_KEY = 'texel-sidebar-width';
  const GH_OUTLINE_KEY = 'texel-gh-outline';
  const root = document.documentElement;
  const PRESET_KEY = 'texel-preset';
  const presets = root.dataset.presets?.split(' ');
  const renderedGithub = root.dataset.preset === 'github';
  const savedPreset = readStore(PRESET_KEY);
  if (savedPreset && presets?.includes(savedPreset)) root.dataset.preset = savedPreset;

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

  function language() {
    const lang = root.dataset.preset === 'github' ? 'en' : root.lang.toLowerCase();
    return { zh: lang.startsWith('zh'), ja: lang.startsWith('ja') };
  }

  function syncTheme(): void {
    const {zh,ja} = language();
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
    const {zh,ja} = language();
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

  const configuredTheme = root.dataset.theme;
  root.setAttribute('data-theme', storedTheme() || configuredTheme || systemTheme());
  root.setAttribute('data-font', storedFont() || root.dataset.font || 'sans');
  if (readStore(SIDEBAR_COLLAPSE_KEY) === 'true') {
    root.setAttribute('data-sidebar', 'collapsed');
  }
  if (readStore(GH_OUTLINE_KEY) === 'open') {
    root.setAttribute('data-gh-outline', 'open');
  }
  const savedW = Number(readStore(SIDEBAR_WIDTH_KEY));
  const maxW = root.dataset.preset === 'github'
    ? Math.max(420, Math.min(Math.round(window.innerWidth * 0.6), window.innerWidth - 360))
    : 420;
  if (savedW >= 210 && savedW <= maxW) {
    root.style.setProperty('--tx-sidebar-w', `${Math.round(savedW)}px`);
  }

  if (mq && mq.addEventListener) {
    mq.addEventListener('change', () => {
      if (!configuredTheme && !storedTheme()) applyTheme(systemTheme(), false);
    });
  }

  // Only explicit user choices animate. Keep the visible passage still across reflow.
  let transition: ViewTransition | undefined;
  const reducedMotion = window.matchMedia?.('(prefers-reduced-motion: reduce)');
  reducedMotion?.addEventListener?.('change', event => {
    if (event.matches) transition?.skipTransition();
  });
  function changeAppearance(update: () => void) {
    transition?.skipTransition();
    const apply = () => {
      const topbar = document.querySelector<HTMLElement>('.tx-topbar');
      const cutoff = Math.max(
        90,
        topbar && getComputedStyle(topbar).position === 'sticky' ? Math.ceil(topbar.getBoundingClientRect().bottom) : 0,
      );
      const anchor = window.scrollY > 0 && Array.from(document.querySelectorAll<HTMLElement>(
        'main [data-section-id], .tx-post-main .tx-prose > *'
      )).find(el => {
        const {top,bottom} = el.getBoundingClientRect();
        return bottom > cutoff && top < innerHeight;
      });
      const before = anchor && anchor.getBoundingClientRect().top;
      update();
      if (anchor && typeof before === 'number') {
        const delta = anchor.getBoundingClientRect().top - before;
        if (Math.abs(delta) >= 1) window.scrollBy({top:delta, behavior:'instant'});
      }
    };
    // A root snapshot can detach the sticky toolbar while a dialog takes focus.
    // In a scrolled document animate surfaces in place instead.
    if (window.scrollY > 0 || !document.startViewTransition || document.hidden || reducedMotion?.matches) {
      apply();
      return;
    }
    const active = transition = document.startViewTransition(apply);
    active.finished.then(() => { if (transition === active) transition = undefined; });
  }

  document.addEventListener('DOMContentLoaded', () => {
    // Swap only the text/attributes emitted by the UI renderer. Leave author DOM intact.
    let showingGithub = renderedGithub;
    function syncLanguage() {
      const github = root.dataset.preset === 'github';
      if (github === showingGithub) return;
      showingGithub = github;
      swapUiLabels(document);
      document.dispatchEvent(new Event('tx-ui-language'));
    }
    syncLanguage();
    const trigger = document.querySelector<HTMLButtonElement>('.tx-preset-trigger');
    const picker = document.querySelector<HTMLDialogElement>('.tx-presets');
    if (trigger && picker && presets) {
      const choices = picker.querySelectorAll<HTMLButtonElement>('[data-choice]');
      const sync = () => {
        for (const button of choices) {
          const active = button.dataset.choice === root.dataset.preset;
          button.setAttribute('aria-pressed', String(active));
          if (active) trigger.querySelector('span')!.textContent = button.textContent;
        }
      };
      sync();
      trigger.addEventListener('click', () => {
        transition?.skipTransition();
        picker.showModal();
        const selected = picker.querySelector<HTMLButtonElement>('[aria-pressed=true]');
        selected?.focus({preventScroll:true});
        if (selected) picker.scrollTop = selected.offsetTop - picker.clientHeight / 2;
      });
      picker.addEventListener('click', event => {
        if (event.target === picker) {
          const rect = picker.getBoundingClientRect();
          if (event.clientX < rect.left || event.clientX > rect.right ||
              event.clientY < rect.top || event.clientY > rect.bottom) picker.close();
          return;
        }
        const choice = (event.target as Element).closest<HTMLElement>('[data-choice]')?.dataset.choice;
        if (!choice || !presets.includes(choice)) return;
        picker.close();
        if (choice === root.dataset.preset) return;
        // Persist synchronously before an async view transition so immediate reloads keep the choice.
        writeStore(PRESET_KEY, choice);
        changeAppearance(() => {
          root.dataset.preset = choice;
          syncLanguage();
          syncTheme();
          syncFont();
          sync();
          document.dispatchEvent(new CustomEvent('tx-theme-change', { detail: {theme: currentTheme(), preset: choice} }));
        });
      });
    }
    syncTheme();
    syncFont();
    document.querySelectorAll('.tx-theme-toggle').forEach((btn) => {
      btn.addEventListener('click', () => {
        const next = currentTheme() === 'dark' ? 'light' : 'dark';
        writeStore(THEME_KEY, next);
        changeAppearance(() => applyTheme(next, false));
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
