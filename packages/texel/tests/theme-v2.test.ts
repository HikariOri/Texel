import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildSite, defineConfig, ConfigError, extractEngineConfig, validateAndNormalizeConfig as resolve } from '../dist/index.js';
import { defineTheme, defineThemeSet } from '../dist/theme-api.js';
import github from '../dist/themes/github.js';

test('reader defaults and GitHub overrides are isolated and never reach Rust', () => {
  const theme = github.configure({cards:{count:2}, activity:{showCalendar:false}});
  const reader = {code:{lineNumbers:true}, showRelations:true, exampleBook:'syntax'};
  const config = resolve({theme,reader});
  assert.equal(config.reader.code.lineNumbers,true);
  assert.equal(config.reader.table.style,'three-line');
  assert.equal(config.theme.github?.cards.count,2);
  assert.equal(config.theme.github?.cards.showCategory,true);
  assert.equal(config.theme.github?.activity.showCalendar,false);
  assert.equal(resolve({theme:github}).theme.github?.cards.count,6);
  assert.deepEqual(extractEngineConfig(config),extractEngineConfig(resolve({})));
  assert.deepEqual(config.reader,resolve({theme:reader}).reader);
  assert.deepEqual(resolve({theme:{categoryColors:{数学:'#123456'}}}).theme.github?.categoryColors,{数学:'#123456'});
  const pair=defineThemeSet({initial:'folio',alternatives:[theme]});
  assert.deepEqual(Object.keys(resolve({theme:pair}).theme.choices),['folio','github']);
  assert.equal(resolve({theme:'folio'}).theme.github,undefined);
});

test('GitHub profile accepts public details and rejects invalid fields',()=>{
  const profile = {username:'test-user',pronouns:'they/them',company:'Texel',timeZone:'Asia/Shanghai',
    website:'https://example.org',socialAccounts:['https://x.com/example'],followers:0,following:14};
  const config = resolve({theme:github.configure({profile})});
  assert.deepEqual(config.theme.github?.profile,{showStats:true,showStatus:true,...profile});
  assert.deepEqual(extractEngineConfig(config),extractEngineConfig(resolve({})));
  for (const bad of [{username:'../user'},{company:0},{pronouns:' '},{followers:-1},{following:1.5},
    {timeZone:'Bad/Zone'},{timeZone:'+25:00'},{website:'javascript:alert(1)'},
    {socialAccounts:['https://abc:xyz@example.org/']},{socialAccounts:['data:text/plain,example']},
    {socialAccounts:Array(5).fill('https://example.org')},{socialAccounts:'not an array'},{unknown:'value'}]) {
    assert.throws(()=>resolve({theme:github.configure({profile:bad as never})}),ConfigError);
  }
});

test('GitHub status validates presets, graphemes, time and visibility',()=>{
  const check = (status:unknown)=>resolve({theme:github.configure({profile:{status} as never})});
  for (const status of [{},{emoji:'👩🏽‍💻'},{emoji:':woman_technologist:'},{emoji:':octocat:'},{emoji:'ab'},
    {message:'🌴'.repeat(80)},{preset:'home',busy:true},{expiresAt:'2027-01-01T14:00:00Z'},
    {visibleTo:{organization:'example'}}]) {
    assert.deepEqual(extractEngineConfig(check(status)),extractEngineConfig(resolve({})));
  }
  for (const status of [null,'text',{emoji:'not_an_emoji'},{emoji:'🌴🎯'},{emoji:':constructor:'},{message:'a'.repeat(81)},
    {busy:1},{preset:'missing'},{expiresAt:'tomorrow'},{expiresAt:'2027-02-30T12:00:00Z'},
    {visibleTo:'all'},{visibleTo:{organization:''}},{unknown:true}]) {
    assert.throws(()=>check(status),ConfigError);
  }
});

test('strict reader, GitHub and set validation', () => {
  for (const reader of [null,[],{foo:1},{exampleBook:'../bad'},{code:{lineNumbers:1}},
    {table:{style:'grid'}},{code:{theme:{other:'x'}}},{showRelations:'yes'},{fontFamily:'sans'}]) {
    assert.throws(()=>resolve({reader}),ConfigError);
  }
  assert.throws(()=>resolve({theme:{previewIds:true},reader:{previewIds:false}}),ConfigError);
  for (const options of [{cards:{count:0}},{cards:{count:13}},{cards:{count:1.2}},
    {cards:{extra:true}},{profile:null},{activity:{showCalendar:'true'}},{dropCap:true},
    {categoryColors:{a:'red'}},{categoryColors:{a:'#114477',' a':'#224466'}}]) {
    assert.throws(()=>resolve({theme:github.configure(options as never)}),ConfigError);
  }
  assert.throws(()=>resolve({theme:defineThemeSet({initial:github,alternatives:['github']})}),ConfigError);
  assert.throws(()=>resolve({theme:{apiVersion:2,id:'unbound'}}),ConfigError);
});

test('synchronous schema output is typed and validated once per selection', () => {
  let calls=0;
  const paper=defineTheme({
    apiVersion:2, id:'studio-paper',displayName:'Paper',kind:'layout',
    stylesheet:new URL('./paper.css',import.meta.url),
    schema:{'~standard':{version:1,vendor:'test',
      types: undefined as {input:{size?:number};output:{size:number}}|undefined,
      validate(value:unknown) {
        calls++;
        return {value:{size:(value as {size?:number}).size ?? 48}};
      }}},
    render:({options})=>({tokens:{measure:options.size.toFixed()+'rem'}}),
  });
  if(false) {
    // @ts-expect-error Paper does not offer GitHub cards.
    paper.configure({cards:{}});
    // @ts-expect-error GitHub count must be numeric.
    github.configure({cards:{count:'6'}});
  }
  resolve({theme:paper.configure({size:55})});
  assert.equal(calls,1);
  assert.throws(()=>resolve({theme:defineThemeSet({initial:paper,alternatives:['github']})}),ConfigError);
});

test('required options, invalid output and incompatible selections', () => {
  const base = {
    apiVersion:2, displayName:'Ink', kind:'skin', id:'studio-ink',
    stylesheet:new URL('./ink.css',import.meta.url),
    render:()=>({tokens:{accent:'blue'}}),
  } as const;
  const ink = defineTheme({...base,schema:{'~standard':{
    version:1,vendor:'ink',types:undefined as {input:{color:string};output:{color:string}}|undefined,
    validate(value:unknown) {
      if (!(value as {color?:string}).color) return {issues:[{message:'Missing',path:[{key:'color'}]}]};
      return {value};
    },
  }}});
  if (false) {
    // @ts-expect-error The schema requires a color.
    defineConfig({theme:ink});
    // @ts-expect-error A GitHub option cannot be placed in reader.
    defineConfig({reader:{cards:{count:1}}});
  }
  assert.throws(()=>resolve({theme:ink}),/studio-ink.color/);
  const selected = ink.configure({color:'blue'});
  assert.throws(()=>resolve({theme:defineThemeSet({initial:selected,alternatives:['github']})}),ConfigError);
  for (const value of [new Date(),Infinity,()=>1,Promise.resolve(1)]) {
    const bad = defineTheme({...base,schema:{'~standard':{version:1,vendor:'ink',validate:()=>({value:{bad:value}})}}});
    assert.throws(()=>resolve({theme:bad}),ConfigError);
  }
  const asyncTheme = defineTheme({...base,schema:{'~standard':{version:1,vendor:'ink',validate:async()=>({value:{}})}}});
  assert.throws(()=>resolve({theme:asyncTheme}),/synchronous/);
  const options = {cards:{count:3}};
  const a = github.configure(options);
  options.cards.count = 5;
  assert.equal(resolve({theme:a}).theme.github?.cards.count,3);
  assert.equal(resolve({theme:github.configure(options)}).theme.github?.cards.count,5);
});

test('v2 layout renders real posts, localizes words and rewrites only declared local assets', async t=>{
  const root = fs.mkdtempSync(path.join(os.tmpdir(),'texel-layout-'));
  t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
  const write = (file:string,body:string)=>fs.writeFileSync(path.join(root,file),body);
  fs.mkdirSync(path.join(root,'blogs','one'),{recursive:true});
  write('blogs/one/index.md','---\ntitle: One\ndate: 2026-01-02\ncategories: [Math]\n---\n\n# One\n\nBody.\n');
  const photo = fileURLToPath(new URL('../../../examples/playground/assets/profile.jpg',import.meta.url));
  fs.copyFileSync(photo,path.join(root,'photo.jpg'));
  write('theme.css','.hero{background:url("./photo.jpg")}');
  write('texel.config.ts',`
    import {defineTheme} from 'texel/theme';
    import {h} from 'texel';
    export default {theme:defineTheme({
      apiVersion:2,id:'test-paper',displayName:'Test',kind:'layout',
      schema:{'~standard':{version:1,vendor:'paper',validate:value=>({value})}},
      stylesheet:new URL('./theme.css',import.meta.url),
      assets:{hero:new URL('./photo.jpg',import.meta.url)},
      messages:{zh:{hello:'你好'},en:{fallback:'Hi'}},fallbackLocale:'en',
      render({t,asset,content}) {
        if (!Object.isFrozen(content.posts[0].categories)) throw Error('mutable categories');
        return {slots:{
          home:({children})=>h('div',{'data-post':content.posts[0].href,
            'data-group':content.categoryHref(['Math'])},t('hello')+t('fallback'),children),
          post:({children})=>h('div',{'data-image':asset('hero')},children)
        },components:{paragraph:({children})=>h('div',{className:'paper-paragraph'},children)}};
      },
    })};
  `);
  const result = await buildSite(root);
  assert.ok(result.ok);
  const read = (file:string)=>fs.readFileSync(path.join(root,'dist',file),'utf8');
  const home = read('index.html');
  assert.match(home,/你好Hi/);
  assert.match(home,/data-post="blog\/one\/index.html"/);
  assert.match(home,/data-group="categories\//);
  const article = read('blog/one/index.html');
  assert.match(article,/paper-paragraph/);
  const name = article.match(/data-image="\.\.\/\.\.\/assets\/([a-f0-9]{64}\.jpg)"/)?.[1];
  assert.ok(name && fs.existsSync(path.join(root,'dist/assets',name)));
  assert.ok(read('assets/presets.css').includes('url("'+name+'")'));
  for (const css of ['@import "https://example.org/a";','b{background:url(./secret.png)}','b{background:url(https://example.org/a.png)}']) {
    write('theme.css',css);
    await assert.rejects(buildSite(root),ConfigError);
    assert.equal(read('index.html'),home);
  }
});

test('public counter configuration matches the engine input', () => {
  if (false) {
    // @ts-expect-error The compiler only accepts roman or arabic part numbers.
    defineConfig({numbering:{part:'none'}});
    // @ts-expect-error Chapter numbering is currently global.
    defineConfig({numbering:{chapter:'part'}});
    // @ts-expect-error A counter replaces the entire definition.
    defineConfig({numbering:{counters:{example:{scope:'chapter'}}}});
  }
  const numbering = {part:'roman',chapter:'global',counters:{
    example:{scope:'chapter',format:'{chapter}.{n}',members:['example','counterexample']},
  }} as const;
  assert.deepEqual(extractEngineConfig(resolve({numbering})).numbering,numbering);
});
