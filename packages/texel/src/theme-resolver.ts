import { binding, collection, data, plain, type Manifest, type Selection, type ThemeSet } from './theme-binding.js';
import { themePresets, type ColorScheme, type TexelUserConfig, type ThemePreset } from './types.js';
import { resolveGitHub } from './themes/github/options.js';
import type { ResolvedGitHubOptions } from './themes/github.js';
import { resolveFolio } from './themes/folio/options.js';
import type { ResolvedFolioOptions } from './themes/folio.js';

type Fail = (field:string) => never;
export interface ActiveTheme {
  definition: Manifest;
  options: object;
}

function strict(obj:unknown, path:string, keys:string[], fail:Fail) {
  if (obj === undefined) return;
  if (!plain(obj)) return fail(path);
  for (const key of Object.keys(obj)) if (!keys.includes(key)) fail(path+'.'+key);
}

function parse(def:Manifest, input:object, fail:Fail) {
  const schema = def.schema?.['~standard'];
  if (schema?.version !== 1 || typeof schema.vendor !== 'string' || typeof schema.validate !== 'function') return fail('schema');
  let result;
  try { result = schema.validate(input); }
  catch { return fail('schema.validate'); }
  if (!result || typeof result !== 'object') return fail('schema.result');
  if ('then' in result) {
    void Promise.resolve(result).catch(()=>{});
    return fail('schema (synchronous validation required)');
  }
  if (result.issues) {
    const path = result.issues[0]?.path?.map(k => String(typeof k === 'object' ? k.key : k)) ?? [];
    return fail(path.filter(k=>/^[\w-]+$/.test(k)).join('.') || 'options');
  }
  return data(result.value,()=>fail('schema.output'));
}

function validateManifest(def:Manifest, fail:Fail) {
  strict(def,'definition',['apiVersion','id','displayName','kind','schema','render','stylesheet','assets','messages','fallbackLocale'],fail);
  if (def.apiVersion !== 2) fail('apiVersion');
  if (!['skin','layout'].includes(def.kind)) fail('kind');
  if (typeof def.displayName !== 'string' || !def.displayName.trim()) fail('displayName');
  if (typeof def.render !== 'function') fail('render');
  const file = (v:unknown) => v instanceof URL && v.protocol === 'file:' && !v.host && !v.search && !v.hash;
  if (!file(def.stylesheet)) fail('stylesheet');
  if (def.assets !== undefined && (!plain(def.assets) ||
    Object.entries(def.assets).some(([k,v])=>!/^[-\w.]+$/.test(k) || !file(v)))) fail('assets');
  if (def.messages !== undefined && (!plain(def.messages) ||
    Object.values(def.messages).some(m=> !plain(m) || Object.values(m).some(v=>typeof v !== 'string')))) fail('messages');
  if (def.fallbackLocale !== undefined && typeof def.fallbackLocale !== 'string') fail('fallbackLocale');
}

export function resolveTheme(input:TexelUserConfig, fail:Fail) {
  const value = input.theme === undefined ? 'github' : input.theme;
  if (typeof value !== 'string' && !plain(value)) return fail('theme');
  const object = typeof value !== 'string';
  const set = object && collection in value ? value as ThemeSet : undefined;
  const boundRoot = object && !set && binding in value ? value as Selection<string> : undefined;
  if (object && !set && !boundRoot) return fail('theme');
  if (set && (!Array.isArray(set.alternatives) || !set.alternatives.length)) fail('theme.alternatives');

  const entries: readonly (ThemePreset | Selection<string>)[] = set
    ? [set.initial, ...set.alternatives]
    : [value as ThemePreset | Selection<string>];
  const choices = new Map<string,string>();
  const extensions:ActiveTheme[] = [];
  let github:ResolvedGitHubOptions | undefined;
  let folio:ResolvedFolioOptions | undefined;

  for (const item of entries) {
    const id = typeof item === 'string' ? item : item?.id;
    if (typeof id !== 'string' || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(id) || choices.has(id)) fail('theme.id');
    const invalid = (field:string) => fail(id+'.'+field);
    const bound = typeof item === 'string' ? undefined : item[binding];
    if (typeof item !== 'string' && !bound) fail('theme.selection');
    if (!bound || bound.definition === 'github' || bound.definition === 'folio' || bound.definition === 'preset') {
      if (
        !Object.hasOwn(themePresets,id) ||
        (bound?.definition === 'github' && id !== 'github') ||
        (bound?.definition === 'folio' && id !== 'folio')
      ) fail('theme.preset');
      choices.set(id,themePresets[id as ThemePreset]);
      if (id === 'github') github = resolveGitHub(bound ? data(bound.input,()=>invalid('options')) : {},invalid);
      if (id === 'folio') folio = resolveFolio(bound ? data(bound.input,()=>invalid('options')) : {},invalid);
    } else {
      const def = bound.definition;
      if (!def || def.id !== id || Object.hasOwn(themePresets,id)) invalid('id');
      validateManifest(def,invalid);
      if (set && def.kind !== 'skin') invalid('kind');
      choices.set(id,def.displayName);
      extensions.push({definition:def, options:parse(def,data(bound.input,()=>invalid('options')),invalid)});
    }
  }
  if (extensions.length && extensions.length !== choices.size) fail('theme.alternatives');

  const preset = [...choices.keys()][0];
  const colorScheme: ColorScheme =
    preset === 'github' && github ? github.colorScheme
      : preset === 'folio' && folio ? folio.colorScheme
      : 'system';
  const fontFamily: 'sans' | 'serif' = preset === 'folio' && folio ? folio.fontFamily : 'sans';
  const lineNumbers =
    preset === 'github' && github ? github.lineNumbers
      : preset === 'folio' && folio ? folio.lineNumbers
      : false;
  const codeTheme =
    preset === 'folio' && folio
      ? { light: folio.codeTheme.light, dark: folio.codeTheme.dark }
      : { light: 'github-light', dark: 'github-dark' };

  return {
    preset,
    switcher: !!set,
    choices: Object.fromEntries(choices),
    github,
    folio,
    extensions,
    colorScheme,
    fontFamily,
    code: {
      theme: codeTheme,
      lineNumbers,
    },
  };
}
