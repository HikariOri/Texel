import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import postcss from 'postcss';
import { ConfigError } from '../config.js';
import { plain, type Manifest } from '../theme-binding.js';
import { validatePlan } from '../theme.js';
import type { LayoutPlan, ThemeContent } from '../theme-api.js';
import type { ActiveTheme } from '../theme-resolver.js';
import type { PageRenderEnv } from './pages.js';

function invalid(id:string, field:string):never {
  throw new ConfigError({code:'E0002',severity:'error',key:'invalid_config_value',
    params:{field:id+'.'+field},fallback_message:'Invalid theme '+id+'.'+field});
}

function resource(root:string, url:URL, id:string) {
  const file = fileURLToPath(url);
  const rel = path.relative(root,file);
  if (path.isAbsolute(rel) || !rel || rel.includes(':')) invalid(id,'resource');
  let current = root;
  for (const part of rel.split(path.sep)) {
    current = path.join(current,part);
    if (part === '..' || fs.lstatSync(current).isSymbolicLink()) invalid(id,'resource');
  }
  if (!fs.statSync(current).isFile()) invalid(id,'resource');
  return fs.readFileSync(current);
}

function validMedia(ext:string, b:Buffer) {
  switch (ext) {
    case '.jpg': case '.jpeg': return b.subarray(0,3).toString('hex') === 'ffd8ff';
    case '.png': return b.subarray(0,8).toString('hex') === '89504e470d0a1a0a';
    case '.webp': return b.toString('ascii',0,4)==='RIFF' && b.toString('ascii',8,12)==='WEBP';
    case '.gif': return /^GIF8[79]a/.test(b.toString('ascii',0,6));
    case '.woff': return b.toString('ascii',0,4)==='wOFF';
    case '.woff2': return b.toString('ascii',0,4)==='wOF2';
    default: return false;
  }
}

function stylesheet(def:Manifest, css:string, urls:Map<string,string>) {
  const {id} = def;
  const scope = ':root[data-preset="'+id+'"]';
  // Only literal, declared relative URLs. Fail closed on escaped names and indirect image syntax.
  if (/\\|<\/style|(?:image(?:-set)?|src)\s*\(/i.test(css)) invalid(id,'stylesheet');
  const tree = postcss.parse(css);
  tree.walkAtRules(rule=>{
    if (!['media','supports','container','font-face'].includes(rule.name) || /url\s*\(/i.test(rule.params)) invalid(id,'stylesheet');
    if (rule.name === 'font-face') {
      const family = rule.nodes?.find(n=>n.type==='decl' && n.prop==='font-family');
      if (family?.type !== 'decl' || !family.value.replace(/^["']/,'').startsWith(id+'-')) invalid(id,'font-family');
    }
  });
  tree.walkRules(rule=>{
    if (def.kind === 'skin' && rule.selectors.some(s=>!s.trim().startsWith(scope))) invalid(id,'stylesheet.scope');
  });
  tree.walkDecls(decl=>{
    const rewritten = decl.value.replace(/url\(\s*(["']?)([a-zA-Z0-9_./-]+)\1\s*\)/gi,(_,quote,ref:string)=>{
      const name = urls.get(new URL(ref,def.stylesheet).href);
      if (ref.startsWith('/') || !name) return invalid(id,'assets');
      return 'url("'+name+'")';
    });
    if (/url\s*\(/i.test(rewritten.replace(/url\("[a-f0-9]{64}\.\w+"\)/g,''))) invalid(id,'assets');
    decl.value = rewritten;
  });
  tree.walkComments(c => {
    if (!c.text.startsWith('!')) c.remove();
  });
  tree.walk(node => {
    node.raws.before = '';
    if ('between' in node.raws) node.raws.between = node.type === 'decl' ? ':' : '';
    if ('after' in node.raws) node.raws.after = '';
    if ('afterName' in node.raws && node.type === 'atrule') node.raws.afterName = ' ';
    if (node.type === 'rule') {
      node.selector = node.selector.replace(/\s*\n\s*/g, ' ').replace(/\s*,\s*/g, ',');
      node.raws.semicolon = false;
    } else if (node.type === 'decl') {
      node.value = node.value.replace(/\s*\n\s*/g, ' ').replace(/\s{2,}/g, ' ').trim();
    }
  });
  return scope+'{--paper:#fff;--ink:#20232a;--dye:#155cc5;--light:#83bcff;--night:#12161e}'+tree.toString();
}

export function prepareThemes(root:string, out:string, extensions:ActiveTheme[]) {
  const resources = new Map<string,{css:string; assets:Map<string,string>}>();
  for (const {definition:def} of extensions) {
    const {id} = def;
    try {
      const urls = new Map<string,string>();
      const assets = new Map<string,string>();
      for (const key of Object.keys(def.assets ?? {}).sort()) {
        const url = def.assets![key];
        const ext = path.extname(url.pathname).toLowerCase();
        const bytes = resource(root,url,id);
        if (!validMedia(ext,bytes)) invalid(id,'assets.'+key);
        const name = createHash('sha256').update(bytes).digest('hex')+ext;
        fs.writeFileSync(path.join(out,'assets',name),bytes);
        urls.set(url.href,name);
        assets.set(key,'assets/'+name);
      }
      if (!def.stylesheet.pathname.endsWith('.css')) invalid(id,'stylesheet');
      const css = stylesheet(def,resource(root,def.stylesheet,id).toString('utf8'),urls);
      resources.set(id,{css,assets});
    } catch (error) {
      if (error instanceof ConfigError) throw error;
      invalid(id,'resources');
    }
  }
  return resources;
}

function contentFor({router,blog,siteIr,i18n}:PageRenderEnv, current:string):ThemeContent {
  let posts:ThemeContent['posts'] | undefined;
  let books:ThemeContent['books'] | undefined;
  const href = (route:string)=>router.relativeHref(current,route);
  return Object.freeze({
    get posts() {
      return posts ??= Object.freeze(blog.timeline.map(p=>Object.freeze({
        id:p.id, href:href(router.pagePath(p.id,'blog')), title:p.meta.title, lang:p.meta.lang || i18n.locale,
        date:p.meta.date ?? null, summary:p.meta.summary ?? null, readingMinutes:p.reading_minutes,
        categories:Object.freeze([...p.options.categories]), tags:Object.freeze([...p.meta.tags]),
      })));
    },
    get books() {
      return books ??= Object.freeze(siteIr.works.filter(w=>w.kind==='book' && !w.meta.draft)
        .map(w=>Object.freeze({id:w.id,title:w.meta.title,href:href(router.pagePath(w.id,'index'))})));
    },
    categoryHref(path:readonly string[]) {
      const group = blog.categories.get(JSON.stringify(path));
      return group?.posts.some(p=>!p.meta.draft) ? href(group.route) : null;
    },
  });
}

export function applyThemes(env:PageRenderEnv, current:string, resources:ReturnType<typeof prepareThemes>):PageRenderEnv {
  if (!resources.size) return env;
  const content = contentFor(env,current);
  const {locale} = env.i18n;
  const styles = new Map<string,LayoutPlan>();
  const theme = {...env.config.theme};
  for (const {definition:def,options} of theme.extensions) {
    const {id} = def;
    const assets = resources.get(id)!.assets;
    const t = (key:string)=>{
      for (const tag of [locale,locale.split('-')[0],def.fallbackLocale]) {
        const messages = tag && def.messages?.[tag];
        if (messages && Object.hasOwn(messages,key)) return messages[key];
      }
      return invalid(id,'messages.'+key);
    };
    const asset = (key:string)=>env.router.assetHref(current,assets.get(key) ?? invalid(id,'assets.'+key));
    const rendered = def.render(Object.freeze({options,content,locale,t,asset}));
    const allowed = ['tokens','darkTokens','colorScheme','code'];
    if (def.kind==='layout') allowed.push('slots','components');
    if (!plain(rendered) || Object.keys(rendered).some(k=>!allowed.includes(k))) invalid(id,'render');
    const plan:LayoutPlan = rendered;
    for (const tokens of [plan.tokens,plan.darkTokens]) {
      if (tokens && Object.values(tokens).some(value=>typeof value !== 'string' || /\\|(?:image(?:-set)?|src)\s*\(/i.test(value))) invalid(id,'tokens');
    }
    validatePlan(plan,key=>invalid(id,key));
    styles.set(id,plan);
    if (id === theme.preset) {
      if (plan.colorScheme !== undefined) theme.colorScheme = plan.colorScheme;
      if (plan.code) {
        theme.code = {
          lineNumbers: plan.code.lineNumbers ?? theme.code.lineNumbers,
          theme: {
            light: plan.code.theme?.light ?? theme.code.theme.light,
            dark: plan.code.theme?.dark ?? theme.code.theme.dark,
          },
        };
      }
    }
    if (def.kind==='layout') {
      theme.slots = plan.slots;
      theme.components = plan.components;
    }
  }
  return {...env, styles, config:{...env.config,theme}};
}
