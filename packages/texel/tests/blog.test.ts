import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { buildSite } from '../dist/ssg/build.js';

test('blog options, deterministic series, draft exclusion and invalid metadata', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(),'texel-blog-'));
  t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
  const config = (profile = {}) => fs.writeFileSync(path.join(root,'texel.config.ts'),
    'export default '+JSON.stringify({site:{title:'Blog',base:'/notes/',url:'https://example.org',
      profile:{name:'Author',links:[{label:'Old',url:'https://example.org'}],...profile}}}));
  config();
  function post(slug: string, fields: string) {
    const dir = path.join(root,'blogs',slug);
    fs.mkdirSync(dir,{recursive:true});
    fs.writeFileSync(path.join(dir,'index.md'),['---','title: '+slug,fields,'---','# '+slug,'','Text'].join('\n'));
  }
  post('a','categories: 数学\nseries: Notes\nseriesOrder: 2\nsummary: Test\ndescription: Test');
  post('b','categories: [数学, 几何]\nseries: Notes\ndate: 2026-01-01');
  post('c','series: Notes\nseriesOrder: 1');
  post('hidden','draft: true\nseries: Notes\nseriesOrder: 1\ncover: assets/missing.png');
  const html = (p: string) => fs.readFileSync(path.join(root,'dist',p),'utf8');
  const first = await buildSite(root,{jobs:1});
  assert.equal(first.ok,true,JSON.stringify(first.diagnostics));
  const feed = html('blog/index.html');
  assert.ok(!feed.includes('hidden/index.html'));
  assert.ok(html('index.html').includes('Old'));
  assert.ok(feed.includes('https://example.org/notes/blog/index.html'));
  const group = fs.readdirSync(path.join(root,'dist/series')).find(p=>p!=='index.html');
  const series = html('series/'+group+'/index.html');
  assert.deepEqual([...series.matchAll(/blog\/([abc])\/index.html/g)].map(m=>m[1]),['c','a','b']);
  assert.equal((await buildSite(root,{jobs:3})).ok,true);
  assert.equal(html('blog/index.html'),feed);
  for (const bad of ['categories: []','categories: [数学, " "]','seriesOrder: 0','seriesOrder: 1',
    'summary: a\ndescription: b','cover: ../assets/file.png','toc: yes','comments: yes','pinned: yes',
    'series: Notes\nseriesOrder: 2']) {
    post('invalid',bad);
    const result = await buildSite(root);
    assert.equal(result.ok,false,bad);
    assert.equal(html('blog/index.html'),feed);
    if (bad.startsWith('series:')) assert.ok(result.diagnostics.diagnostics.some(d=>d.related?.length));
  }
  post('invalid','draft: true');
  for (const social of [{url:'javascript:alert(1)'},{qrcode:'assets/../bad.png'},{qrcode:'assets/missing.png'},
    {url:'https://example.org',qrcode:'assets/a.png'}]) {
    config({social:[{name:'Example',...social}]});
    await assert.rejects(buildSite(root));
    assert.equal(html('blog/index.html'),feed);
  }
});

test('publication uses dated public posts, escapes XML and preserves subpaths', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(),'texel-public-'));
  t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
  const configure = (site: object) => fs.writeFileSync(path.join(root,'texel.config.ts'),
    'export default '+JSON.stringify({site:{title:'A & B',...site}}));
  const read = (file: string) => fs.readFileSync(path.join(root,'dist',file),'utf8');
  for (const [slug, fields] of Object.entries({
    old:'date: 2025-01-01\npinned: true', recent:'date: 2026-01-01\nupdated: 2026-02-02',
    undated:'', private:'draft: true\ndate: 2027-01-01',
  })) {
    const dir = path.join(root,'blogs',slug);
    fs.mkdirSync(dir,{recursive:true});
    fs.writeFileSync(path.join(dir,'index.md'),
      ['---','title: '+slug,'tags: [shared]','summary: "A & <B>"',fields,'---','# '+slug,'','中文 English 日本語'].join('\n'));
  }
  configure({url:'https://example.org',base:'/notes/',license:'CC-BY-SA-4.0'});
  assert.ok((await buildSite(root,{includeDrafts:true,jobs:1})).ok);
  const feeds = ['rss.xml','atom.xml'].map(read);
  for (const xml of feeds) {
    assert.match(xml,/A &amp; &lt;B&gt;/);
    assert.ok(xml.includes('https://example.org/notes/blog/recent/index.html'));
    assert.ok(xml.indexOf('/recent/') < xml.indexOf('/old/'));
    assert.doesNotMatch(xml,/private|undated/);
  }
  assert.match(feeds[1],/2026-02-02T00:00:00Z/);
  const article = read('blog/recent/index.html');
  assert.match(article,/og:url/);
  assert.match(article,/creativecommons.org\/licenses\/by-sa\/4.0/);
  assert.doesNotMatch(article,/private\/index/);
  assert.match(read('blog/private/index.html'),/noindex/);
  assert.ok((await buildSite(root,{jobs:3})).ok);
  assert.deepEqual(['rss.xml','atom.xml'].map(read),feeds);
  configure({});
  assert.ok((await buildSite(root)).ok);
  assert.doesNotMatch(read('blog/recent/index.html'),/og:url|creativecommons|rss.xml/);
  assert.ok(!fs.existsSync(path.join(root,'dist','atom.xml')));
  configure({license:'unknown'});
  await assert.rejects(buildSite(root));
});
