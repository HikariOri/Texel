import { plain } from '../../theme-binding.js';
import type { GitHubStatus } from '../github.js';
import data from './emoji.json' with {type:'json'};

const presets = {
  vacation: {emoji:'🌴',message:'On vacation'},
  sick: {emoji:'🤒',message:'Out sick'},
  home: {emoji:'🏠',message:'Working from home'},
  focusing: {emoji:'🎯',message:'Focusing'},
};

// GitHub-only image aliases have no Unicode equivalent. Keep builds offline.
const substitutes:Record<string,string> = {
  accessibility:'♿', atom:'⚛️', basecamp:'⛰️', basecampy:'🏕️', bowtie:'🤵',
  copilot:'🤖', dependabot:'🤖', electron:'⚛️', feelsgood:'😊', finnadie:'😵',
  fishsticks:'🐟', goberserk:'🤬', godmode:'😇', hurtrealbad:'🤕', neckbeard:'🧔',
  octocat:'🐙', rage1:'😠', rage2:'😡', rage3:'🤬', rage4:'👿', shipit:'🐿️',
  suspect:'🤨', trollface:'😏',
};
const aliases:Readonly<Record<string,string>> = data.aliases;
const emoji = new RegExp('^\\p{RGI_Emoji}$','v');

export function resolveEmoji(value:string) {
  if (emoji.test(value)) return value;
  if (emoji.test(value+'\uFE0F')) return value+'\uFE0F';
  const name = value.startsWith(':') && value.endsWith(':') ? value.slice(1,-1) : value;
  if (Object.hasOwn(aliases,name)) return aliases[name];
  if (Object.hasOwn(substitutes,name)) return substitutes[name];
}

export function resolveStatus(input:GitHubStatus, fail:(field:string)=>never):GitHubStatus|undefined {
  const invalid = (key:string)=>fail('profile.status.'+key);
  if (!plain(input)) return fail('profile.status');
  for (const key of Object.keys(input)) {
    if (!['preset','emoji','message','busy','expiresAt','visibleTo'].includes(key)) invalid(key);
  }
  const {preset,busy,expiresAt,visibleTo} = input;
  if (preset!==undefined && (typeof preset!=='string' || !Object.hasOwn(presets,preset))) invalid('preset');
  if (busy!==undefined && typeof busy!=='boolean') invalid('busy');
  if (expiresAt!==undefined) {
    // An absolute UTC instant keeps static output independent of build time.
    if (typeof expiresAt!=='string' || !/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/.test(expiresAt) ||
        !Number.isFinite(Date.parse(expiresAt)) || new Date(expiresAt).toISOString()!==expiresAt.replace('Z','.000Z')) {
      invalid('expiresAt');
    }
  }
  const defaults = preset && presets[preset];
  const text = input.message===undefined ? defaults?.message : input.message;
  if (text!==undefined && (typeof text!=='string' || Array.from(new Intl.Segmenter('en').segment(text)).length>80)) {
    invalid('message');
  }
  const raw = input.emoji===undefined ? defaults?.emoji : input.emoji;
  const glyph = typeof raw==='string' ? resolveEmoji(raw.trim()) : undefined;
  if (raw!==undefined && !glyph) invalid('emoji');
  if (visibleTo!==undefined && visibleTo!=='everyone') {
    if (!plain(visibleTo) || Object.keys(visibleTo).length!==1 ||
        typeof visibleTo.organization!=='string' || !visibleTo.organization.trim()) invalid('visibleTo');
    // No organization authentication exists on a public static site.
    return undefined;
  }
  return {emoji:glyph,message:text?.trim(),busy,expiresAt};
}
