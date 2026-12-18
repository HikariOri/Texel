import fs from 'node:fs';
import path from 'node:path';

export function inspectProject(project: string) {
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
  function fields(dir: string) {
    const lines = fs.readFileSync(path.join(dir, 'index.md'), 'utf8').split(/\r?\n/);
    const end = lines.findIndex((line, i) => i > 0 && /^(---|\.\.\.)$/.test(line.trim()));
    return lines[0]?.trim() === '---' && end > 0 ? lines.slice(1, end) : [];
  }
  const valid = (s: string) => /^[a-z][a-z0-9_-]*$/.test(s) && !s.startsWith('auto-');
  for (const book of books.filter(valid)) {
    const dir = path.join(booksDir, book);
    const header = fields(dir);
    if (header.some(line => /^parts\s*:/.test(line))) {
      partBooks.push(book);
      for (const part of entries(dir).filter(valid)) {
        if (fields(path.join(dir, part)).some(line => /^chapters\s*:/.test(line))) parents.push(book + '/' + part);
      }
    } else if (header.some(line => /^chapters\s*:/.test(line))) parents.push(book);
  }
  return {
    config: !!stat(path.join(root, 'texel.config.ts'))?.isFile(),
    books: books.length, partBooks, blogs: entries(path.join(root, 'blogs')).length, parents,
  };
}
