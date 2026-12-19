import path from 'node:path';
import type { EngineDiagnosticV3, Severity, SourceLocationV3 } from './types.js';
import type { I18nContext } from './i18n.js';
import { inspectProject, projectTree } from './overview.js';
import { Text, useInput } from 'ink';
import { useState } from 'react';
import { display, List, Progress } from './terminal.js';
export { closeScreen } from './terminal.js';
type Key = { name?: string; ctrl?: boolean };
import pc from 'picocolors';

const actions = ['check', 'dev', 'build', 'preview', 'init', 'book', 'chapter', 'part', 'blog', 'tree'] as const;
const messages = {
  'zh-CN': {
    status: ['书籍', '博客', '选择书籍或分卷', '手动输入', '停止服务并返回'],
    labels: ['检查项目', '启动热更新开发服务器', '生成静态站点', '预览已有构建', '初始化项目', '新建书籍', '新建章节或 Notebook', '新建分卷', '新建博客', '项目文件树'],
    ui: ['项目', '创作', '没有匹配项', '搜索', '帮助'],
    help: '↑ ↓ 选择 · 1–9 定位 · Enter 运行 · q 退出',
    error: '需要交互式终端，请直接使用 texel check 等命令。',
  },
  en: {
    status: ['Books', 'Blogs', 'Book or part', 'Enter manually', 'Stop server and return'],
    labels: ['Check project', 'Start live dev server', 'Build static site', 'Preview existing build', 'Initialize project', 'New book', 'New chapter or Notebook', 'New part', 'New blog post', 'Project tree'],
    ui: ['Project', 'Write', 'No matches', 'Search', 'Help'],
    help: '↑ ↓ Move · 1–9 Select · Enter Run · q Quit',
    error: 'Interactive terminal required. Use a command such as texel check.',
  },
  ja: {
    status: ['書籍', 'ブログ', '書籍または部', '手入力', 'サーバー停止・戻る'],
    labels: ['プロジェクトを検査', '開発サーバーを起動', '静的サイトを生成', 'ビルド済みサイトを確認', 'プロジェクトを初期化', '書籍を作成', '章または Notebook を作成', '部を作成', 'ブログを作成', 'プロジェクトツリー'],
    ui: ['プロジェクト', '執筆', '該当なし', '検索', 'ヘルプ'],
    help: '↑ ↓ 移動 · 1–9 選択 · Enter 実行 · q 終了',
    error: '対話型端末が必要です。texel check などを直接実行してください。',
  },
}

export function menuKey(index: number, key: Key, count: number = actions.length) {
  if (key.ctrl && key.name === 'c') return 'interrupt';
  if (key.name === 'escape' || key.name === 'q' || (key.ctrl && key.name === 'd')) return 'quit';
  if (key.name === 'return' || key.name === 'enter') return 'select';
  if (key.name === 'up' || key.name === 'k') return (index + count - 1) % count;
  if (key.name === 'down' || key.name === 'j') return (index + 1) % count;
  if (/^[1-9]$/.test(key.name ?? '') && Number(key.name) <= count) return Number(key.name) - 1;
  return index;
}

function language(locale: string) {
  return messages[locale === 'zh-CN' || locale === 'ja' ? locale : 'en'];
}

export async function chooseCommand(locale: string, root: string) {
  const msg = language(locale);
  if (!process.stdin.isTTY || !process.stderr.isTTY) {
    console.error(msg.error);
    process.exitCode = 2;
    return;
  }
  const info = inspectProject(root);
  const name = path.basename(path.resolve(root)).replace(/[\x00-\x1f\x7f-\x9f]/g, '');
  const title = 'Texel  /  ' + name;
  const summary = (info.config ? '✓' : '–') + ' texel.config.ts   ·   ' + msg.status[0] + ' ' + info.books + '   ' + msg.status[1] + ' ' + info.blogs;
  const index = await select(actions.map((action, i) => action.padEnd(9) + msg.labels[i]), { msg, title, summary, ready: info.config });
  if (index !== undefined) return { action: actions[index], parents: info.parents, partBooks: info.partBooks };
}

export async function chooseParent(locale: string, parents: string[], bookOnly = false) {
  const { status } = language(locale);
  console.error(status[bookOnly ? 0 : 2] + '   ↑ ↓  Enter  Esc');
  const index = await select([...parents, status[3]]);
  return index === undefined ? undefined : parents[index] ?? '';
}

export async function waitForServer(locale: string, server: { url: string; close(): Promise<void> }) {
  try {
    if (Number(process.exitCode) === 130) return;
    console.error(pc.cyan(server.url));
    await select(['Enter / Esc  ' + language(locale).status[4]]);
  } finally {
    await server.close();
  }
}

export function matchRows(labels: string[], query: string) {
  const needle = query.trim().toLowerCase();
  return labels.map((label, i) => ({ label, i }))
    .filter(row => (row.i + 1 + ' ' + row.label).toLowerCase().includes(needle));
}

type Home = { msg: ReturnType<typeof language>; title: string; summary: string; ready: boolean };

function Menu({ labels, home, done }: {
  labels: string[]; home?: Home; done: (choice?: number) => void;
}) {
  const [index, setIndex] = useState(0);
  const [query, setQuery] = useState<string>();
  const [help, setHelp] = useState(false);
  const rows = matchRows(labels, query ?? '');
  useInput((input, key) => {
    if (home && query === undefined && input === '?') return setHelp(!help);
    if (home && query === undefined && input.startsWith('/')) {
      setQuery(input.slice(1).replace(/[\x00-\x1f\x7f-\x9f]/g, ''));
      return setIndex(0);
    }
    if (query !== undefined && !key.ctrl && !key.upArrow && !key.downArrow && !key.return) {
      if (key.escape) setQuery(undefined);
      else if (key.backspace || key.delete) setQuery(Array.from(query).slice(0, -1).join(''));
      else if (!/[\x00-\x1f\x7f-\x9f]/.test(input)) setQuery(q => q + input);
      return setIndex(0);
    }
    const name = key.upArrow ? 'up' : key.downArrow ? 'down' : key.return ? 'return' : key.escape ? 'escape' : input;
    const next = menuKey(index, { name, ctrl: key.ctrl }, Math.max(1, rows.length));
    if (next === 'interrupt' || next === 'quit') return done();
    if (next === 'select') {
      if (rows[index]) done(rows[index].i);
    } else setIndex(next);
  });
  const ui = home?.msg.ui;
  const heading = home && <>
    <Text bold color="cyan" wrap="truncate-end">◆ {home.title}</Text>
    <Text color={home.ready ? 'green' : 'yellow'} wrap="truncate-end">{home.summary}</Text>
  </>;
  const footer = home && ui && <>
    {!rows.length && <Text color="yellow">{ui[2]}</Text>}
    {query !== undefined ? <Text wrap="truncate-start">/ {query} · Esc</Text> :
      <Text dimColor wrap="truncate-end">{help ? home.msg.help : '↑↓ j/k   / ' + ui[3] + '   ? ' + ui[4] + '   Enter   q'}</Text>}
  </>;
  return <List labels={rows.map(r => (r.i + 1) + '  ' + r.label)} index={index}
    heading={heading} footer={footer} wide={ui && query === undefined ? [ui[0], ui[1]] : undefined} />;
}

async function select(labels: string[], home?: Home) {
  const i = await new Promise<number | undefined>(done => display(<Menu labels={labels} home={home} done={done} />));
  display(null);
  if (i !== undefined) console.error(pc.cyan('› ' + labels[i]));
  return i;
}

export function buildPanel(locale: string) {
  const labels = locale === 'zh-CN' ? ['编译文档', '准备公式、高亮与资源', '渲染页面', '更新输出目录']
    : locale === 'ja' ? ['文書をコンパイル', '数式と素材を準備', 'ページを生成', '出力を更新']
    : ['Compile documents', 'Prepare math, highlighting and assets', 'Render pages', 'Publish output'];
  const stages = ['compile', 'prepare', 'render', 'publish'];
  const start = performance.now();
  const clock = stageClock();
  function stage(name: string) {
    if (Number(process.exitCode) === 130) throw new Error('Ctrl+C');
    const now = performance.now();
    clock.mark(name, now);
    const i = stages.indexOf(name);
    display(<Progress label={'[' + (i + 1) + '/4] ' + labels[i] + '  +' + ((now - start) / 1000).toFixed(1) + 's'} />);
  }
  function stop(result?: { ok: boolean; pageCount: number; assetCount: number }) {
    const durations = clock.finish(performance.now());
    display(null);
    const words = panelText(locale);
    for (const [name, ms] of durations) {
      console.error('  ' + labels[stages.indexOf(name)] + '  ' + ms.toFixed(1) + ' ms');
    }
    console.error(result?.ok ? '✓ ' + words.pages + ' ' + result.pageCount + ' · ' + words.assets + ' ' + result.assetCount : pc.red(words.failed));
  }
  return { stage, stop };
}

export function stageClock() {
  const events: [string, number][] = [];
  return {
    mark(name: string, now: number) { events.push([name, now]); },
    finish(now: number): [string, number][] {
      return events.map(([name, start], i) => [name, (events[i + 1]?.[1] ?? now) - start]);
    },
  };
}

function panelText(locale: string) {
  if (locale === 'zh-CN') return {
    book:'书籍', part:'分卷', chapter:'章节', appendix:'附录', blog:'博客', missing:'缺失', empty:'没有条目',
    all:'全部', error:'错误', warning:'警告', pages:'页面', assets:'内容资源', failed:'构建失败', back:'返回',
  };
  if (locale === 'ja') return {
    book:'書籍', part:'部', chapter:'章', appendix:'付録', blog:'ブログ', missing:'欠落', empty:'項目なし',
    all:'すべて', error:'エラー', warning:'警告', pages:'ページ', assets:'素材', failed:'ビルド失敗', back:'戻る',
  };
  return {
    book:'Book', part:'Part', chapter:'Chapter', appendix:'Appendix', blog:'Blog', missing:'Missing', empty:'No entries',
    all:'All', error:'Errors', warning:'Warnings', pages:'Pages', assets:'Content assets', failed:'Build failed', back:'Back',
  };
}

export async function browseTree(root: string, locale: string) {
  const nodes = projectTree(root);
  const msg = panelText(locale);
  if (!nodes.length) return console.error(msg.empty);
  console.error(language(locale).labels[9] + ' · Esc ' + msg.back);
  const rows = nodes.map(n => '  '.repeat(n.depth) + (n.missing ? '! ' + msg.missing + ' ' : '') +
    msg[n.kind] + '  ' + clean(n.name, root) + (n.create ? '  + ' + msg[n.create] : ''));
  const i = await select(rows);
  if (i !== undefined) return nodes[i];
}

function clean(text: string, root: string) {
  return text.replaceAll(root, '.').replaceAll(root.replaceAll('\\', '/'), '.').replace(/[\x00-\x1f\x7f-\x9f]/g, ' ');
}

export function filterDiagnostics<T extends { severity: Severity }>(items: T[], level: Severity | 'all') {
  return items.filter(d => level === 'all' || d.severity === level);
}

export async function diagnosticPanel(root: string, i18n: I18nContext, locale: string, items: EngineDiagnosticV3[]) {
  const msg = panelText(locale);
  const levels = ['all', 'error', 'warning'] as const;
  if (!items.length) return console.error('✓ ' + msg.all + ' 0');
  function location(loc?: SourceLocationV3 | null) {
    if (!loc) return '';
    const pos = loc.position;
    const file = path.relative(root, path.resolve(root, loc.file));
    const safe = file.startsWith('..') || path.isAbsolute(file) ? '?' : clean(file, root);
    return safe + (loc.cell ? '#' + clean(loc.cell, root) : '') +
      (pos ? ':' + pos.line + ':' + pos.column : ' [' + loc.start + '..' + loc.end + ']');
  }
  const translate = (d: Pick<EngineDiagnosticV3, 'key' | 'params' | 'fallback_message'>) =>
    clean(i18n.tDiagnostic(d.key, d.params, d.fallback_message), root);
  let level: typeof levels[number] = 'all';
  for (;;) {
    const filtered = filterDiagnostics(items, level);
    const rows = levels.map(l => (l === level ? '● ' : '○ ') + msg[l] + ' ' + filterDiagnostics(items, l).length);
    rows.push(...filtered.map(d => msg[d.severity] + '[' + d.code + '] ' + location(d.primary) + ' ' + translate(d)));
    if (!filtered.length) rows.push(msg.empty);
    console.error('↑↓ Enter · Esc ' + msg.back);
    const choice = await select(rows);
    if (choice === undefined) return;
    if (choice < levels.length) level = levels[choice];
    else {
      const d = filtered[choice - levels.length];
      if (d) for (const rel of d.related ?? []) console.error('  → ' + location(rel.location) + ' ' + translate(rel));
    }
  }
}
