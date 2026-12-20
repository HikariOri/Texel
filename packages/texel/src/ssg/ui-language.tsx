import React from 'react';
import { createI18n, type I18nContext } from '../i18n.js';

export const githubUi = createI18n('en', { en: { ui: { home: 'Overview', blog: 'Posts' } } });

// Content language, reference labels and numbering always come from the work.
export function pageLanguage(content: I18nContext, github: boolean, switcher: boolean): I18nContext {
  const active = github ? githubUi : content;
  return {
    ...content, tUi: active.tUi, formatReadingMeta: active.formatReadingMeta,
    alternateUi: switcher ? (github ? content : githubUi) : undefined,
  };
}

type Label = string | ((lang: I18nContext) => string);
function values(lang: I18nContext, label: Label) {
  const read = typeof label === 'string' ? (ctx: I18nContext) => ctx.tUi(label) : label;
  const text = read(lang);
  const other = lang.alternateUi && read(lang.alternateUi);
  return [text, other === text ? undefined : other] as const;
}

// React escapes both strings. Only explicitly bound UI nodes participate in switching.
export function ui(lang: I18nContext, label: Label) {
  const [text, other] = values(lang,label);
  return other === undefined ? text : <span data-ui-text={other}>{text}</span>;
}

export function uiAttr(lang: I18nContext, name: 'aria-label'|'placeholder'|'title'|'data-copied'|'text', label: Label) {
  const [text, other] = values(lang,label);
  return { [name === 'text' ? 'children' : name]: text, ['data-ui-'+name]: other };
}
