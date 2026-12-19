import type { PageRenderEnv } from './pages.js';

export function publicUrl(env: PageRenderEnv, file: string) {
  const { url, base } = env.config.site;
  if (!url) return undefined;
  const prefix = base.replace(/^\/+|\/+$/g, '');
  return new URL('/' + [prefix, file].filter(Boolean).join('/'), new URL(url).origin).href;
}

function xml(s: string) {
  return s.replace(/[^\u0009\u000a\u000d\u0020-\ud7ff\ue000-\ufffd\u{10000}-\u{10ffff}]/gu, '')
    .replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
}

export function publicationFeeds(env: PageRenderEnv): [string,string][] {
  const { site } = env.config;
  if (!site.url || !env.blog.dated.length) return [];
  const link = (file: string) => xml(publicUrl(env, file)!);
  const home = link('blog/index.html');
  const title = xml(site.title);
  const author = xml(site.profile?.name || site.title);
  const time = (day: string) => day + 'T00:00:00Z';
  const entries = env.blog.dated.map(({meta,slug}) => ({
    href: link('blog/' + slug + '/index.html'),
    title: xml(meta.title), summary: xml(meta.summary ?? ''),
    published: time(meta.date!), updated: time(meta.updated ?? meta.date!),
    author: xml(meta.author || site.profile?.name || site.title),
  }));
  const latest = entries.reduce((last,e) => e.updated > last ? e.updated : last, '');
  const header = '<?xml version="1.0" encoding="utf-8"?>\n';
  const rss = header + `<rss version="2.0"><channel>
<title>${title}</title><link>${home}</link><description>${xml(site.description || site.title)}</description>
${entries.map(e => `<item><title>${e.title}</title><link>${e.href}</link><guid>${e.href}</guid><pubDate>${new Date(e.published).toUTCString()}</pubDate><description>${e.summary}</description></item>`).join('\n')}
</channel></rss>\n`;
  const atom = header + `<feed xmlns="http://www.w3.org/2005/Atom">
<title>${title}</title><id>${home}</id><updated>${latest}</updated><author><name>${author}</name></author>
<link href="${home}"/><link rel="self" href="${link('atom.xml')}"/>
${entries.map(e => `<entry><title>${e.title}</title><id>${e.href}</id><link href="${e.href}"/><author><name>${e.author}</name></author><published>${e.published}</published><updated>${e.updated}</updated><summary>${e.summary}</summary></entry>`).join('\n')}
</feed>\n`;
  return [['rss.xml',rss],['atom.xml',atom]];
}
