import fs from 'node:fs';
import path from 'node:path';

export interface PlannedWrite {
  relPath: string;
  action: 'create' | 'update';
  content: string;
}

export interface CreateResult {
  dryRun: boolean;
  files: PlannedWrite[];
}

const SLUG_RE = /^[a-z][a-z0-9_-]*$/;

function assertValidSlug(slug: string, kind: string): void {
  if (!SLUG_RE.test(slug) || slug.startsWith('auto-')) {
    throw new Error(
      `Invalid ${kind} slug \`${slug}\`: must start with a lowercase letter and contain only [a-z0-9_-] (cannot start with \`auto-\`).`,
    );
  }
}

function todayYmd(): string {
  const now = new Date();
  const y = now.getFullYear();
  const m = String(now.getMonth() + 1).padStart(2, '0');
  const d = String(now.getDate()).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

function defaultTitleFromSlug(slug: string): string {
  return slug
    .split(/[-_]+/)
    .filter(Boolean)
    .map((w) => w[0].toUpperCase() + w.slice(1))
    .join(' ');
}

function yamlScalar(s: string): string {
  if (/[:#[\]{}&*!|>'"%@`\n\r]/.test(s) || /^\s|\s$/.test(s)) {
    return JSON.stringify(s);
  }
  return s;
}

function applyWrites(projectRoot: string, writes: PlannedWrite[], dryRun: boolean): CreateResult {
  if (!dryRun) {
    for (const w of writes) {
      const full = path.join(projectRoot, w.relPath);
      fs.mkdirSync(path.dirname(full), { recursive: true });
      fs.writeFileSync(full, w.content, 'utf8');
    }
  }
  return { dryRun, files: writes };
}

/**
 * Create a new blog post under `blogs/<slug>/index.md` with matching Frontmatter `title` and `#` H1.
 */
export function createBlog(
  projectRoot: string,
  slug: string,
  opts: { title?: string; dryRun?: boolean } = {},
): CreateResult {
  assertValidSlug(slug, 'blog');
  const indexRel = `blogs/${slug}/index.md`;
  const indexFull = path.join(projectRoot, indexRel);
  if (fs.existsSync(indexFull)) {
    throw new Error(`Blog already exists: ${indexRel}`);
  }
  const title = opts.title?.trim() || defaultTitleFromSlug(slug);
  const date = todayYmd();
  const content = [
    '---',
    `title: ${yamlScalar(title)}`,
    `date: ${date}`,
    'tags: []',
    '---',
    '',
    `# ${title}`,
    '',
    '## Overview',
    '',
    'Write your article here.',
    '',
  ].join('\n');

  return applyWrites(projectRoot, [{ relPath: indexRel, action: 'create', content }], Boolean(opts.dryRun));
}

/**
 * Create a new book under `books/<slug>/` (flat `chapters` by default, or `parts` with `--parts`).
 */
export function createBook(
  projectRoot: string,
  slug: string,
  opts: { parts?: boolean; title?: string; dryRun?: boolean } = {},
): CreateResult {
  assertValidSlug(slug, 'book');
  const indexRel = `books/${slug}/index.md`;
  if (fs.existsSync(path.join(projectRoot, indexRel))) {
    throw new Error(`Book already exists: ${indexRel}`);
  }
  const title = opts.title?.trim() || defaultTitleFromSlug(slug);
  const date = todayYmd();
  const writes: PlannedWrite[] = [];

  if (opts.parts) {
    writes.push({
      relPath: indexRel,
      action: 'create',
      content: [
        '---',
        `title: ${yamlScalar(title)}`,
        `date: ${date}`,
        'tags: []',
        'parts:',
        '  - part-1',
        '---',
        '',
        `# ${title}`,
        '',
        'Book introduction.',
        '',
      ].join('\n'),
    });
    writes.push({
      relPath: `books/${slug}/part-1/index.md`,
      action: 'create',
      content: [
        '---',
        'title: Part 1',
        'chapters:',
        '  - intro.md',
        '---',
        '',
        '# Part 1',
        '',
      ].join('\n'),
    });
    writes.push({
      relPath: `books/${slug}/part-1/intro.md`,
      action: 'create',
      content: ['# Introduction', '', '## Motivation', '', 'Start writing here.', ''].join('\n'),
    });
  } else {
    writes.push({
      relPath: indexRel,
      action: 'create',
      content: [
        '---',
        `title: ${yamlScalar(title)}`,
        `date: ${date}`,
        'tags: []',
        'chapters:',
        '  - intro.md',
        '---',
        '',
        `# ${title}`,
        '',
        'Book introduction.',
        '',
      ].join('\n'),
    });
    writes.push({
      relPath: `books/${slug}/intro.md`,
      action: 'create',
      content: ['# Introduction', '', '## Motivation', '', 'Start writing here.', ''].join('\n'),
    });
  }

  return applyWrites(projectRoot, writes, Boolean(opts.dryRun));
}

/**
 * Create a new part under an existing `parts`-mode book `books/<book>/<part>/index.md`
 * and register `<part>` in `books/<book>/index.md` Frontmatter `parts`.
 */
export function createPart(
  projectRoot: string,
  bookSlug: string,
  partSlug: string,
  opts: { title?: string; dryRun?: boolean } = {},
): CreateResult {
  assertValidSlug(bookSlug, 'book');
  assertValidSlug(partSlug, 'part');

  const bookIndexRel = `books/${bookSlug}/index.md`;
  const bookIndexFull = path.join(projectRoot, bookIndexRel);
  if (!fs.existsSync(bookIndexFull)) {
    throw new Error(`Book not found: ${bookIndexRel}`);
  }
  const partIndexRel = `books/${bookSlug}/${partSlug}/index.md`;
  if (fs.existsSync(path.join(projectRoot, partIndexRel))) {
    throw new Error(`Part already exists: ${partIndexRel}`);
  }

  const bookRaw = fs.readFileSync(bookIndexFull, 'utf8');
  const updatedBook = appendFrontmatterListItem(bookRaw, 'parts', partSlug, bookIndexRel);

  const title = opts.title?.trim() || defaultTitleFromSlug(partSlug);
  const writes: PlannedWrite[] = [
    { relPath: bookIndexRel, action: 'update', content: updatedBook },
    {
      relPath: partIndexRel,
      action: 'create',
      content: [
        '---',
        `title: ${yamlScalar(title)}`,
        'chapters:',
        '  - overview.md',
        '---',
        '',
        `# ${title}`,
        '',
      ].join('\n'),
    },
    {
      relPath: `books/${bookSlug}/${partSlug}/overview.md`,
      action: 'create',
      content: [`# ${title} Overview`, '', '## Getting Started', '', 'Start writing here.', ''].join('\n'),
    },
  ];
  return applyWrites(projectRoot, writes, Boolean(opts.dryRun));
}

/**
 * Create an atomic single-file chapter (`*.md` or `--notebook` `*.ipynb`) under either
 * `books/<book>/<chapter>` (flat book) or `books/<book>/<part>/<chapter>` (parted book),
 * and append it to the parent `index.md` Frontmatter `chapters` list.
 */
export function createChapter(
  projectRoot: string,
  target: string,
  opts: { notebook?: boolean; title?: string; dryRun?: boolean } = {},
): CreateResult {
  const segs = target
    .replace(/\\/g, '/')
    .split('/')
    .filter(Boolean);
  if (segs.length !== 2 && segs.length !== 3) {
    throw new Error(
      `Invalid chapter target \`${target}\`: use \`<book>/<chapter>\` (flat book) or \`<book>/<part>/<chapter>\` (parted book).`,
    );
  }

  const bookSlug = segs[0];
  const partSlug = segs.length === 3 ? segs[1] : null;
  const rawName = segs[segs.length - 1];
  const stem = rawName.replace(/\.(md|ipynb)$/i, '');
  assertValidSlug(bookSlug, 'book');
  if (partSlug) assertValidSlug(partSlug, 'part');
  assertValidSlug(stem, 'chapter');

  const isNotebook = Boolean(opts.notebook) || rawName.endsWith('.ipynb');
  const fileName = `${stem}.${isNotebook ? 'ipynb' : 'md'}`;
  const parentRelDir = partSlug ? `books/${bookSlug}/${partSlug}` : `books/${bookSlug}`;
  const parentIndexRel = `${parentRelDir}/index.md`;
  const parentIndexFull = path.join(projectRoot, parentIndexRel);
  if (!fs.existsSync(parentIndexFull)) {
    throw new Error(`Parent index not found: ${parentIndexRel}`);
  }

  const chapterRel = `${parentRelDir}/${fileName}`;
  if (fs.existsSync(path.join(projectRoot, chapterRel))) {
    throw new Error(`Chapter already exists: ${chapterRel}`);
  }

  const parentRaw = fs.readFileSync(parentIndexFull, 'utf8');
  const updatedParent = appendFrontmatterListItem(parentRaw, 'chapters', fileName, parentIndexRel);
  const title = opts.title?.trim() || defaultTitleFromSlug(stem);

  const chapterContent = isNotebook
    ? JSON.stringify(
        {
          nbformat: 4,
          nbformat_minor: 5,
          metadata: {},
          cells: [
            {
              cell_type: 'markdown',
              id: 'cell-title',
              metadata: {},
              source: [`# ${title}\n\n## Overview\n\nNotebook chapter content.`],
            },
            {
              cell_type: 'code',
              id: 'cell-code',
              metadata: {},
              execution_count: null,
              source: ['print("hello texel")'],
              outputs: [],
            },
          ],
        },
        null,
        2,
      ) + '\n'
    : [`# ${title}`, '', '## Overview', '', 'Write chapter content here.', ''].join('\n');

  return applyWrites(
    projectRoot,
    [
      { relPath: parentIndexRel, action: 'update', content: updatedParent },
      { relPath: chapterRel, action: 'create', content: chapterContent },
    ],
    Boolean(opts.dryRun),
  );
}

/**
 * Safely append a new item to a YAML Frontmatter list (`parts` or `chapters`),
 * supporting both block sequences and inline flow arrays (`chapters: [a.md]`).
 */
function appendFrontmatterListItem(
  raw: string,
  field: 'parts' | 'chapters',
  newItem: string,
  fileLabel: string,
): string {
  const eol = raw.includes('\r\n') ? '\r\n' : '\n';
  const lines = raw.split(/\r?\n/);
  if (lines[0]?.trim() !== '---') {
    throw new Error(`${fileLabel} is missing leading YAML frontmatter`);
  }
  const closeIdx = lines.findIndex((l, idx) => idx > 0 && (l.trim() === '---' || l.trim() === '...'));
  if (closeIdx === -1) {
    throw new Error(`${fileLabel} has unclosed YAML frontmatter`);
  }

  const keyIdx = lines.findIndex(
    (l, idx) => idx > 0 && idx < closeIdx && new RegExp(`^${field}\\s*:`).test(l),
  );
  if (keyIdx === -1) {
    throw new Error(`${fileLabel} does not declare \`${field}\` in frontmatter`);
  }

  const keyLine = lines[keyIdx];
  const afterColon = keyLine.slice(keyLine.indexOf(':') + 1).trim();
  if (afterColon.startsWith('[') && afterColon.endsWith(']')) {
    // Convert or append inside inline array
    const inner = afterColon.slice(1, -1).trim();
    const existing = inner
      ? inner
          .split(',')
          .map((s) => s.trim().replace(/^['"]|['"]$/g, ''))
          .filter(Boolean)
      : [];
    if (existing.includes(newItem)) {
      throw new Error(`\`${newItem}\` is already listed in ${fileLabel} \`${field}\``);
    }
    existing.push(newItem);
    lines[keyIdx] = `${field}: [${existing.join(', ')}]`;
    return lines.join(eol);
  }

  // Block sequence: find last `- ` item under this key
  let insertAt = keyIdx + 1;
  while (insertAt < closeIdx) {
    const trimmed = lines[insertAt].trim();
    if (trimmed === '' || trimmed.startsWith('#')) {
      insertAt += 1;
      continue;
    }
    if (/^\s+-\s+/.test(lines[insertAt])) {
      const existingVal = trimmed.replace(/^-\s+/, '').replace(/^['"]|['"]$/g, '');
      if (existingVal === newItem) {
        throw new Error(`\`${newItem}\` is already listed in ${fileLabel} \`${field}\``);
      }
      insertAt += 1;
    } else {
      break;
    }
  }
  lines.splice(insertAt, 0, `  - ${newItem}`);
  return lines.join(eol);
}
