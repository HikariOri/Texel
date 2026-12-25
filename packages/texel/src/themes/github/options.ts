import { plain } from '../../theme-binding.js';
import type { GitHubOptions, ResolvedGitHubOptions } from '../github.js';
import { resolveStatus } from './status.js';

type Fail = (field:string) => never;
export function normalizeColors(colors:unknown, fail:Fail): Record<string,string> {
  if (colors === undefined) return {};
  if (!plain(colors)) return fail('categoryColors');
  const entries = new Map<string,string>();
  for (const [name,color] of Object.entries(colors)) {
    const key = name.normalize('NFC').trim();
    if (!key || entries.has(key) || typeof color !== 'string' || !/^#[0-9a-f]{6}$/i.test(color)) fail('categoryColors');
    entries.set(key,color);
  }
  return Object.fromEntries(entries);
}

function publicLink(value:unknown) {
  if (typeof value!=='string' || !/^https?:\/\//i.test(value) || /[\s\\]/.test(value)) return false;
  const url = URL.parse(value);
  return !!url && !url.username && !url.password;
}

function profileOptions(profile:GitHubOptions['profile'] = {}, fail:Fail) {
  if (!plain(profile)) return fail('profile');
  const resolved = {showStats:true,showStatus:true,...profile};
  for (const [key,value] of Object.entries(profile)) {
    const invalid = () => fail('profile.'+key);
    switch (key) {
      case 'status':
        resolved.status = resolveStatus(profile.status!,fail);
        break;
      case 'showStatus': case 'showStats':
        if (typeof value!=='boolean') invalid();
        break;
      case 'username':
        if (typeof value!=='string' || !/^[a-z0-9](?:[a-z0-9-]{0,37}[a-z0-9])?$/i.test(value)) invalid();
        break;
      case 'pronouns': case 'company':
        if (typeof value!=='string' || !value.trim()) invalid();
        break;
      case 'timeZone':
        if (typeof value!=='string') return invalid();
        try { new Intl.DateTimeFormat('en',{timeZone:value}); } catch { invalid(); }
        break;
      case 'website':
        if (!publicLink(value)) invalid();
        break;
      case 'socialAccounts':
        if (!Array.isArray(value) || value.length>4 || !value.every(publicLink)) invalid();
        break;
      default: invalid();
    }
  }
  return resolved;
}

function paginationOptions(pagination:GitHubOptions['pagination'], fail:Fail) {
  if (pagination === undefined) return {enabled:true, pageSize:30};
  if (typeof pagination === 'boolean') return {enabled:pagination, pageSize:30};
  if (!plain(pagination)) return fail('pagination');
  for (const key of Object.keys(pagination)) {
    if (!['enabled','pageSize'].includes(key)) fail('pagination.'+key);
  }
  const enabled = pagination.enabled ?? true;
  if (typeof enabled !== 'boolean') fail('pagination.enabled');
  const pageSize = pagination.pageSize ?? 30;
  if (typeof pageSize !== 'number' || !Number.isInteger(pageSize) || pageSize < 1 || pageSize > 100) {
    fail('pagination.pageSize (1–100)');
  }
  return {enabled, pageSize};
}

export function resolveGitHub(input: GitHubOptions, fail:Fail): ResolvedGitHubOptions {
  function fields(value:unknown, path:string, keys:string[]) {
    if (value === undefined) return;
    if (!plain(value)) return fail(path);
    for (const [k,v] of Object.entries(value)) {
      if (!keys.includes(k) || (path && k !== 'count' && typeof v !== 'boolean')) fail(path+k);
    }
  }
  fields(input,'',['colorScheme','lineNumbers','categoryColors','cards','profile','activity','pagination','posts','books']);
  fields(input.cards,'cards.',['count','showCategory','showReadingTime']);
  fields(input.activity,'activity.',['enabled','showCalendar']);
  fields(input.posts,'posts.',['showReadingTime','showWordCount']);
  fields(input.books,'books.',['showReadingTime','showWordCount']);
  const colorScheme = input.colorScheme ?? 'system';
  if (!['system','light','dark'].includes(colorScheme)) fail('colorScheme');
  const lineNumbers = input.lineNumbers ?? false;
  if (typeof lineNumbers !== 'boolean') fail('lineNumbers');
  const count = input.cards?.count ?? 6;
  if (input.cards?.count === null || !Number.isInteger(count) || count < 1 || count > 12) fail('cards.count (1–12)');
  return {
    colorScheme,
    lineNumbers,
    categoryColors:normalizeColors(input.categoryColors,fail),
    cards:{showCategory:true,showReadingTime:true,...input.cards,count},
    profile:profileOptions(input.profile,fail),
    activity:{enabled:true,showCalendar:true,...input.activity},
    pagination:paginationOptions(input.pagination,fail),
    posts:{showReadingTime:true,showWordCount:true,...input.posts},
    books:{showReadingTime:true,showWordCount:true,...input.books},
  };
}
