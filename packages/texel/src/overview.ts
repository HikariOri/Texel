import { parse } from 'yaml';
import fs from 'node:fs';
import path from 'node:path';


export interface TreeNode {
  name: string;
  kind: 'book' | 'part' | 'chapter' | 'appendix' | 'blog';
  depth: number;
  missing: boolean;
  create?: 'part' | 'chapter';
  parent?: string;
}

function manifest(dir: string): Record<string, unknown> {
  const lines = fs.readFileSync(path.join(dir, 'index.md'), 'utf8').split(/\r?\n/);
  const end = lines.findIndex((line, i) => i > 0 && /^(---|\.\.\.)$/.test(line));
  if (lines[0]?.trim() !== '---' || end < 1) return {};
  try {
    const data = parse(lines.slice(1, end).join('\n'), { maxAliasCount: 0, logLevel: 'silent' });
    return data && typeof data === 'object' ? data : {};
  } catch {
    return {}; // Keep malformed works visible for check.
  }
}

function scan(project: string, full: boolean) {
  const root = path.resolve(project);
  const stat = (file: string) => fs.lstatSync(file, { throwIfNoEntry: false });
  for (let dir = root; ; dir = path.dirname(dir)) {
    if (stat(dir)?.isSymbolicLink()) throw new Error('Texel: symbolic link / 符号链接 / シンボリックリンク');
    if (path.dirname(dir) === dir) break;
  }
  function entries(dir: string) {
    if (!stat(dir)?.isDirectory()) return [];
    return fs.readdirSync(dir, { withFileTypes: true })
      .filter(entry => entry.isDirectory() && stat(path.join(dir, entry.name, 'index.md'))?.isFile())
      .map(entry => entry.name).sort();
  }
  const booksDir = path.join(root, 'books');
  const books = entries(booksDir);
  const partBooks: string[] = [];
  const parents: string[] = [];

  const tree: TreeNode[] = [];
  const blogs = entries(path.join(root, 'blogs'));
  const slug = (s: unknown): s is string => typeof s === 'string' && /^[a-z][a-z0-9_-]*$/.test(s) && !s.startsWith('auto-');
  function leaves(dir: string, list: unknown, depth: number, kind: 'chapter' | 'appendix') {
    if (!full || !Array.isArray(list)) return;
    for (const name of list) {
      if (typeof name !== 'string' || !/^[^/\\:\x00-\x1f]+\.(md|ipynb)$/.test(name)) continue;
      tree.push({ name, kind, depth, missing: !stat(path.join(dir, name))?.isFile() });
    }
  }
  for (const book of books.filter(slug)) {
    const dir = path.join(booksDir, book);
    const { parts, chapters, appendices } = manifest(dir);
    const node: TreeNode = { kind: 'book', name: book, depth: 0, missing: false, parent: book };
    tree.push(node);
    if (Array.isArray(parts) && chapters === undefined) {
      node.create = 'part';
      partBooks.push(book);
      for (const part of parts.filter(slug)) {
        const sub = path.join(dir, part);
        const missing = !stat(sub)?.isDirectory() || !stat(path.join(sub, 'index.md'))?.isFile();
        const parent = book + '/' + part;
        const child: TreeNode = { kind: 'part', name: part, depth: 1, missing, parent };
        tree.push(child);
        if (missing) continue;
        const list = manifest(sub).chapters;
        if (Array.isArray(list)) {
          child.create = 'chapter';
          parents.push(parent);
          leaves(sub, list, 2, 'chapter');
        }
      }
    } else if (Array.isArray(chapters) && parts === undefined) {
      node.create = 'chapter';
      parents.push(book);
      leaves(dir, chapters, 1, 'chapter');
    }
    leaves(dir, appendices, 1, 'appendix');
  }
  for (const name of blogs.filter(slug)) tree.push({ name, kind: 'blog', depth: 0, missing: false });
  const config = !!stat(path.join(root, 'texel.config.ts'))?.isFile();
  return { tree, info: { config, books: books.length, partBooks, blogs: blogs.length, parents } };
}

export function inspectProject(project: string) {
  return scan(project, false).info;
}

export function projectTree(project: string) {
  return scan(project, true).tree;
}
