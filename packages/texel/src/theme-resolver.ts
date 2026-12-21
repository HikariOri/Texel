import { binding, collection, data, plain, type Manifest, type Selection, type ThemeSet } from './theme-binding.js';
import { themePresets, type TexelUserConfig, type ResolvedReaderConfig, type ThemeConfig, type ThemePreset } from './types.js';
import { normalizeColors, resolveGitHub } from './themes/github/options.js';
import type { ResolvedGitHubOptions } from './themes/github.js';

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

const readerKeys = ['exampleBook','previewSource','previewIds','showRelations','colorScheme','table','code'];

export function resolveReader(input:TexelUserConfig['reader'], legacy:ThemeConfig, fail:Fail):ResolvedReaderConfig {
  strict(input,'reader',readerKeys,fail);
  for (const key of Object.keys(input ?? {})) {
    if (Object.hasOwn(legacy,key)) fail('reader.'+key+' (also in theme.'+key+')');
  }
  const reader = {...legacy,...input};
  const field = (key:string) => (Object.hasOwn(legacy,key.split('.')[0]) ? 'theme.' : 'reader.')+key;
  strict(reader.table,field('table'),['style'],fail);
  strict(reader.code,field('code'),['theme','lineNumbers'],fail);
  strict(reader.code?.theme,field('code.theme'),['light','dark'],fail);
  const {exampleBook,previewSource='auto',colorScheme='system',previewIds=false,showRelations=false} = reader;
  const {style='three-line'} = reader.table ?? {};
  const {theme={},lineNumbers=false} = reader.code ?? {};
  if (exampleBook !== undefined && (typeof exampleBook !== 'string' || !/^[a-zA-Z0-9_-]+$/.test(exampleBook))) fail(field('exampleBook'));
  if (!['auto','always','never'].includes(previewSource)) fail(field('previewSource'));
  if (!['system','light','dark'].includes(colorScheme)) fail(field('colorScheme'));
  if (!['three-line','normal'].includes(style)) fail(field('table.style'));
  if (typeof previewIds !== 'boolean') fail(field('previewIds'));
  if (typeof showRelations !== 'boolean') fail(field('showRelations'));
  if (typeof lineNumbers !== 'boolean') fail(field('code.lineNumbers'));
  for (const [key,value] of Object.entries(theme)) {
    if (typeof value !== 'string' || !value.trim()) fail(field('code.theme.'+key));
  }
  return {
    exampleBook, previewSource, colorScheme, previewIds, showRelations, table:{style},
    code:{lineNumbers, theme:{light:theme.light ?? 'github-light',dark:theme.dark ?? 'github-dark'}},
  };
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
  const set = object && collection in value ? input.theme as ThemeSet : undefined;
  const legacy:ThemeConfig = object && !set && !(binding in value) ? value as ThemeConfig : {};
  strict(legacy,'theme',['preset','switcher','apiVersion','id','tokens','darkTokens','css','presetCss','slots','components',
    'categoryColors','fontFamily',...readerKeys],fail);
  const initial = legacy.preset === undefined ? 'github' : legacy.preset;
  const switcher = set ? true : legacy.switcher ?? false;
  if (typeof switcher !== 'boolean' || legacy.switcher === null) fail('theme.switcher');
  const all = Object.keys(themePresets) as ThemePreset[];
  if (set && (!Array.isArray(set.alternatives) || !set.alternatives.length)) fail('theme.alternatives');
  if (typeof initial !== 'string' || !Object.hasOwn(themePresets,initial)) fail('theme.preset');
  const entries = set ? [set.initial,...set.alternatives] :
    !object || binding in value ? [value as ThemePreset | Selection<string>] : switcher ? all : [initial];
  const choices = new Map<string,string>();
  const extensions:ActiveTheme[] = [];
  const colors = normalizeColors(legacy.categoryColors,key=>fail('theme.'+key));
  let github:ResolvedGitHubOptions | undefined;
  for (const item of entries) {
    const id = typeof item === 'string' ? item : item?.id;
    if (typeof id !== 'string' || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(id) || choices.has(id)) fail('theme.id');
    const invalid = (field:string) => fail(id+'.'+field);
    const bound = typeof item === 'string' ? undefined : item[binding];
    if (typeof item !== 'string' && !bound) fail('theme.selection');
    if (!bound || bound.definition === 'github') {
      if (!Object.hasOwn(themePresets,id) || (bound && id !== 'github')) fail('theme.preset');
      choices.set(id,themePresets[id as ThemePreset]);
      if (id === 'github') github = resolveGitHub(bound ? data(bound.input,()=>invalid('options')) : {categoryColors:colors},invalid);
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
  return {
    legacy,
    preset:legacy.switcher ? initial : [...choices.keys()][0],
    switcher, choices:Object.fromEntries(choices), github, extensions,
    categoryColors:github?.categoryColors ?? colors,
  };
}
