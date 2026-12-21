import { plain } from '../../theme-binding.js';
import type { GitHubOptions, ResolvedGitHubOptions } from '../github.js';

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

export function resolveGitHub(input: GitHubOptions, fail:Fail): ResolvedGitHubOptions {
  function fields(value:unknown, path:string, keys:string[]) {
    if (value === undefined) return;
    if (!plain(value)) return fail(path);
    for (const [k,v] of Object.entries(value)) {
      if (!keys.includes(k) || (path && k !== 'count' && typeof v !== 'boolean')) fail(path+k);
    }
  }
  fields(input,'',['categoryColors','cards','profile','activity']);
  fields(input.cards,'cards.',['count','showCategory','showReadingTime']);
  fields(input.profile,'profile.',['showStatus','showStats']);
  fields(input.activity,'activity.',['enabled','showCalendar']);
  const count = input.cards?.count ?? 6;
  if (input.cards?.count === null || !Number.isInteger(count) || count < 1 || count > 12) fail('cards.count (1–12)');
  return {
    categoryColors:normalizeColors(input.categoryColors,fail),
    cards:{showCategory:true,showReadingTime:true,...input.cards,count},
    profile:{showStats:true,showStatus:true,...input.profile},
    activity:{enabled:true,showCalendar:true,...input.activity},
  };
}
