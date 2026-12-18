import path from 'node:path';
import { inspectProject } from './overview.js';
import { emitKeypressEvents, type Key } from 'node:readline';
import pc from 'picocolors';

const actions = ['check', 'dev', 'build', 'preview', 'init', 'book', 'chapter', 'part', 'blog'] as const;
const messages = {
  'zh-CN': {
    status: ['书籍', '博客', '选择书籍或分卷', '手动输入', '停止服务并返回'],
    labels: ['检查项目', '启动热更新开发服务器', '生成静态站点', '预览已有构建', '初始化项目', '新建书籍', '新建章节或 Notebook', '新建分卷', '新建博客'],
    ui: ['项目', '创作', '没有匹配项', '搜索', '帮助'],
    help: '↑ ↓ 选择 · 1–9 定位 · Enter 运行 · q 退出',
    error: '需要交互式终端，请直接使用 texel check 等命令。',
  },
  en: {
    status: ['Books', 'Blogs', 'Book or part', 'Enter manually', 'Stop server and return'],
    labels: ['Check project', 'Start live dev server', 'Build static site', 'Preview existing build', 'Initialize project', 'New book', 'New chapter or Notebook', 'New part', 'New blog post'],
    ui: ['Project', 'Write', 'No matches', 'Search', 'Help'],
    help: '↑ ↓ Move · 1–9 Select · Enter Run · q Quit',
    error: 'Interactive terminal required. Use a command such as texel check.',
  },
  ja: {
    status: ['書籍', 'ブログ', '書籍または部', '手入力', 'サーバー停止・戻る'],
    labels: ['プロジェクトを検査', '開発サーバーを起動', '静的サイトを生成', 'ビルド済みサイトを確認', 'プロジェクトを初期化', '書籍を作成', '章または Notebook を作成', '部を作成', 'ブログを作成'],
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

// Reserve two cells for non-ASCII glyphs so long labels never wrap into the next row.
function fit(text: string, width: number, pad = false) {
  let out = '';
  for (const ch of text) {
    const cells = ch.charCodeAt(0) > 127 && !'›◆✓–·↑↓'.includes(ch) ? 2 : 1;
    if (cells > width) break;
    width -= cells;
    out += ch;
  }
  return pad ? out + ' '.repeat(Math.max(0, width)) : out;
}

type Home = { msg: ReturnType<typeof language>; title: string; summary: string; ready: boolean };

async function select(labels: string[], home?: Home) {
  const { stdin, stderr } = process;
  let index = 0;
  let query: string | undefined;
  let help = false;
  let previous = 0;
  let rows = matchRows(labels, '');
  function clear() {
    if (!previous) return;
    stderr.cursorTo(0);
    if (previous > 1) stderr.moveCursor(0, 1 - previous);
    stderr.clearScreenDown();
  }
  function show() {
    const width = Math.max(1, (stderr.columns || 80) - 1);
    const height = Math.max(1, (stderr.rows || 24) - 1);
    const lines: string[] = [];
    const wide = home && width >= 88 && query === undefined && height >= 10;
    if (home && height >= 6) {
      lines.push(pc.bold(pc.cyan(fit('◆ ' + home.title, width))));
      lines.push((home.ready ? pc.green : pc.yellow)(fit(home.summary, width)));
    }
    function item(n: number, size: number) {
      const row = rows[n];
      if (!row) return '';
      const prefix = (n === index ? '› ' : '  ') + (row.i + 1) + '  ';
      const text = fit(prefix + row.label, size, !!wide);
      return n === index ? pc.bold(pc.cyan(text)) : text;
    }
    if (wide) {
      const half = Math.floor(width / 2);
      lines.push(pc.dim(fit('  ' + home.msg.ui[0], half, true) + '  ' + home.msg.ui[1]));
      for (let i = 0; i < 5; i++) lines.push(item(i, half) + (i < 4 ? item(i + 5, half) : ''));
    } else {
      const limit = Math.max(1, height - lines.length - (home ? 2 : 0));
      const start = Math.max(0, Math.min(index - Math.floor(limit / 2), rows.length - limit));
      for (let i = start; i < Math.min(start + limit, rows.length); i++) lines.push(item(i, width));
      if (!rows.length && home) lines.push(pc.yellow(fit(home.msg.ui[2], width)));
    }
    if (home && height > 2) {
      const { ui } = home.msg;
      if (query !== undefined) lines.push(pc.cyan(fit('/ ' + query + '  ·  Esc', width)));
      else {
        if (help) lines.push(fit(home.msg.help, width));
        lines.push(pc.dim(fit('↑↓ j/k   / ' + ui[3] + '   ? ' + ui[4] + '   Enter   q', width)));
      }
    }
    clear();
    stderr.write(lines.join('\n'));
    previous = lines.length;
  }
  stdin.ref();
  emitKeypressEvents(stdin);
  if (!stdin.isRaw) stdin.setRawMode(true);
  return new Promise<number | undefined>(resolve => {
    function finish(action?: number) {
      stdin.off('keypress', press);
      stdin.off('end', end);
      stderr.off('resize', show);
      stdin.pause();
      if (labels.length > 1) clear();
      if (action !== undefined && labels.length > 1) stderr.write(pc.cyan('› ' + labels[action]));
      stderr.write('\n');
      resolve(action);
    }
    function end() { finish(); }
    function press(value: string | undefined, key: Key) {
      if (home && query === undefined && value === '?') {
        help = !help;
        return show();
      }
      if (home && query === undefined && value === '/') {
        query = '';
        index = 0;
        return show();
      }
      if (query !== undefined && !key.ctrl && !['up', 'down', 'enter', 'return'].includes(key.name ?? '')) {
        if (key.name === 'escape') query = undefined;
        else if (key.name === 'backspace') query = Array.from(query).slice(0, -1).join('');
        else if (value && !/[\x00-\x1f\x7f-\x9f]/.test(value)) query += value;
        rows = matchRows(labels, query ?? '');
        index = 0;
        return show();
      }
      const next = menuKey(index, key, Math.max(1, rows.length));
      if (next === 'interrupt') process.exitCode = 130;
      if (next === 'quit' || next === 'interrupt') return finish();
      if (next === 'select') {
        if (rows[index]) finish(rows[index].i);
        return;
      }
      index = next;
      show();
    }
    show();
    stderr.on('resize', show);
    stdin.once('end', end);
    stdin.on('keypress', press);
    stdin.resume();
  });
}

export function buildPanel(locale: string) {
  const labels = locale === 'zh-CN' ? ['编译文档', '准备公式、高亮与资源', '渲染页面', '更新输出目录']
    : locale === 'ja' ? ['文書をコンパイル', '数式と素材を準備', 'ページを生成', '出力を更新']
    : ['Compile documents', 'Prepare math, highlighting and assets', 'Render pages', 'Publish output'];
  const stages = ['compile', 'prepare', 'render', 'publish'];
  const start = Date.now();
  let timer: NodeJS.Timeout | undefined;
  function stop() {
    if (!timer) return;
    clearInterval(timer);
    timer = undefined;
    process.stderr.cursorTo(0);
    process.stderr.clearLine(0);
  }
  function stage(stage: string) {
    stop();
    const i = stages.indexOf(stage);
    const elapsed = ((Date.now() - start) / 1000).toFixed(1);
    console.error(pc.cyan('[' + (i + 1) + '/4] ') + labels[i] + pc.dim('  +' + elapsed + 's'));
    const frames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    let frame = 0;
    timer = setInterval(() => {
      process.stderr.cursorTo(0);
      process.stderr.write(pc.cyan(frames[frame++ % frames.length]));
    }, 100);
  }
  return { stage, stop };
}
