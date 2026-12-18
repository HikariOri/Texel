import { PassThrough } from 'node:stream';
import fs from 'node:fs';
import path from 'node:path';
import { createInterface } from 'node:readline';
import { initProject } from './init.js';
import { createBook, createChapter, createBlog, createPart } from './new.js';

type Kind = 'init' | 'book' | 'chapter' | 'part' | 'blog';
const prompts = {
  'zh-CN': {
    part: '分卷标识，如 geometry', blog: '博客标识，如 proof',
    dir: '新目录名（留空使用项目目录）', title: '标题（可留空）', book: '书籍标识，如 algebra',
    parent: '书籍或分卷，如 algebra 或 algebra/part-1', chapter: '章节标识，如 groups',
    parts: '使用分卷？', notebook: '创建 Notebook？默认 Markdown', confirm: '确认写入？',
    cancel: '已取消', hint: '输入 /q 取消', invalid: '请输入有效标识，如 my-notes',
    unsafe: '请检查目标目录、符号链接及项目结构。', saved: '已写入',
  },
  en: {
    part: 'Part slug, e.g. geometry', blog: 'Blog slug, e.g. proof',
    dir: 'New folder (blank for project root)', title: 'Title (optional)', book: 'Book slug, e.g. algebra',
    parent: 'Book or part, e.g. algebra or algebra/part-1', chapter: 'Chapter slug, e.g. groups',
    parts: 'Use parts?', notebook: 'Notebook instead of Markdown?', confirm: 'Write files?',
    cancel: 'Cancelled', hint: 'Type /q to cancel', invalid: 'Enter a valid slug, e.g. my-notes',
    unsafe: 'Check destination, symbolic links and project structure.', saved: 'Saved',
  },
  ja: {
    part: '部 ID（例 geometry）', blog: 'ブログ ID（例 proof）',
    dir: '新規フォルダー名（空欄でプロジェクト直下）', title: 'タイトル（任意）', book: '書籍 ID（例 algebra）',
    parent: '書籍または部（例 algebra または algebra/part-1）', chapter: '章 ID（例 groups）',
    parts: '部を使いますか？', notebook: 'Markdown の代わりに Notebook を作成しますか？', confirm: '書き込みますか？',
    cancel: 'キャンセルしました', hint: '/q で中止', invalid: '有効な ID を入力してください（例 my-notes）',
    unsafe: '保存先、シンボリックリンク、構成を確認してください。', saved: '保存しました',
  },
};

export async function wizard(kind: Kind, root: string, locale: string, parent?: string) {
  const input = new PassThrough();
  const rl = createInterface({ input, output: process.stderr, terminal: true });
  rl.on('SIGINT', () => { process.exitCode = 130; rl.close(); });
  process.stdin.pipe(input);
  const lines = rl[Symbol.asyncIterator]();
  try {
    return await runWizard(kind, root, locale, async prompt => {
      process.stderr.write(prompt + ' › ');
      const line = await lines.next();
      return line.done ? undefined : line.value;
    }, line => console.error(line), parent);
  } finally {
    rl.close();
    process.stdin.unpipe(input);
    input.destroy();
    process.stdin.pause();

  }
}

export async function runWizard(
  kind: Kind, root: string, locale: string,
  ask: (prompt: string) => Promise<string | undefined>, print: (line: string) => void, selectedParent?: string,
) {
  const lang = locale === 'zh-CN' || locale === 'ja' ? locale : 'en';
  const msg = prompts[lang];
  const cancelled = Symbol();
  async function input(prompt: string) {
    const value = (await ask(prompt))?.trim();
    if (value === undefined || value === '/q') throw cancelled;
    return value;
  }
  async function yes(prompt: string) {
    for (;;) {
      const answer = (await input(prompt + ' [y/N]')).toLowerCase();
      if (answer === 'y') return true;
      if (!answer || answer === 'n') return false;
    }
  }
  async function slug(prompt: string, max = 1, optional = false) {
    for (;;) {
      const value = await input(prompt);
      if (!value && optional) return '';
      const parts = value.split('/');
      if (parts.length <= max && parts.every(s => /^[a-z][a-z0-9_-]*$/.test(s) && !s.startsWith('auto-'))) return value;
      print(msg.invalid);
    }
  }
  function guard(target: string) {
    for (let p = path.resolve(target); ; p = path.dirname(p)) {
      if (fs.lstatSync(p, { throwIfNoEntry: false })?.isSymbolicLink()) throw new Error(msg.unsafe);
      if (path.dirname(p) === p) break;
    }
  }
  print(msg.hint);
  try {
    const folder = kind === 'init' ? await slug(msg.dir, 1, true) : '';
    const base = path.resolve(root, folder);
    const parent = kind === 'part' ? selectedParent ?? await slug(msg.book) : kind === 'chapter' ? selectedParent ?? await slug(msg.parent, 2) : '';
    if (selectedParent && !/^[a-z][a-z0-9_-]*(\/[a-z][a-z0-9_-]*)?$/.test(selectedParent)) throw new Error(msg.unsafe);
    const id = kind === 'init' ? '' : await slug(msg[kind]);
    const title = (await input(msg.title)) || undefined;
    const option = kind === 'part' || kind === 'blog' ? false : await yes(kind === 'chapter' ? msg.notebook : msg.parts);
    function plan() {
      guard(base);
      if (kind === 'blog') guard(path.join(base, 'blogs', id));
      if (kind === 'part') guard(path.join(base, 'books', parent, id));
      if (kind === 'chapter' || kind === 'part') guard(path.join(base, 'books', parent, 'index.md'));
      if (kind === 'book') guard(path.join(base, 'books', id));
      const apply = (dryRun: boolean) => {
        const opts = { title, dryRun };
        if (kind === 'init') return initProject(base, { ...opts, parts: option, locale: lang });
        if (kind === 'blog') return createBlog(base, id, opts);
        if (kind === 'part') return createPart(base, parent, id, opts);
        if (kind === 'book') return createBook(base, id, { ...opts, parts: option });
        return createChapter(base, parent + '/' + id, { ...opts, notebook: option });
      };
      const { files } = apply(true);
      for (const file of files) {
        const target = path.join(base, file.relPath);
        guard(target);
        if (file.action === 'create' && fs.existsSync(target)) throw new Error(msg.unsafe);
      }
      return { files, apply };
    }
    const preview = plan();
    for (const file of preview.files) print(file.action + '  ' + path.join(folder, file.relPath));
    if (!(await yes(msg.confirm))) throw cancelled;
    const current = plan();
    if (JSON.stringify(current.files) !== JSON.stringify(preview.files)) throw new Error(msg.unsafe);
    current.apply(false);
    print(msg.saved);
    return base;
  } catch (error) {
    if (error === cancelled) { print(msg.cancel); return; }
    if (error instanceof Error && !error.message.includes(path.resolve(root))) throw error;
    throw new Error(msg.unsafe);
  }
}
