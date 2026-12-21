import { defineTheme } from 'texel/theme';
import { h } from 'texel';

export default defineTheme({
  apiVersion: 2, kind: 'layout', id: 'studio-paper', displayName: 'Paper',
  stylesheet: new URL('./theme.css', import.meta.url),
  messages: { en: { recent: 'Recent writing' }, zh: { recent: '近期文章' } },
  fallbackLocale: 'en',
  schema: {
    '~standard': {
      version: 1, vendor: 'studio-paper',
      validate(input) {
        const { measure = 68 } = input;
        if (Object.keys(input).some(k => k !== 'measure') ||
            !Number.isInteger(measure) || measure < 45 || measure > 90) {
          return { issues: [{ message: 'Expected 45–90', path: ['measure'] }] };
        }
        return { value: { measure } };
      },
    },
  },
  render({ options, content, t }) {
    return {
      tokens: { measure: options.measure + 'ch' },
      slots: {
        home: ({ children }) => h('div', { className: 'paper-home' },
          h('h1', null, t('recent')),
          ...content.posts.slice(0, 3).map(p => h('a', { key: p.id, href: p.href }, p.title)),
          children),
        post: ({ children }) => h('div', { className: 'paper-post' }, children),
      },
      components: {
        quote: ({ children }) => h('div', { className: 'paper-quote' }, children),
      },
    };
  },
});
