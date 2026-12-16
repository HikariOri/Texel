export type UiLang = 'zh' | 'ja' | 'en';

export function detectLang(): UiLang {
  const raw = (document.documentElement.lang || '').toLowerCase().split(/[-_]/)[0];
  if (raw === 'zh') return 'zh';
  if (raw === 'ja') return 'ja';
  return 'en';
}

export function t(zh: string, en: string, ja?: string): string {
  const lang = detectLang();
  if (lang === 'zh') return zh;
  if (lang === 'ja') return ja ?? en;
  return en;
}
