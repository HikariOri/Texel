import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  ConfigError,
  createI18n,
  extractEngineConfig,
  loadConfig,
  validateAndNormalizeConfig,
} from '../dist/index.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CLI_PATH = path.resolve(__dirname, '../dist/cli.js');

function mkTempProject(prefix: string): string {
  return fs.mkdtempSync(path.join(os.tmpdir(), `texel-m36-${prefix}-`));
}

function runCli(args: string[]): { status: number; stdout: string; stderr: string } {
  const res = spawnSync(process.execPath, [CLI_PATH, ...args], {
    encoding: 'utf8',
    stdio: ['pipe', 'pipe', 'pipe'],
  });
  return {
    status: res.status ?? 1,
    stdout: res.stdout ?? '',
    stderr: res.stderr ?? '',
  };
}

describe('M36: texel.config.ts loader and validation', () => {
  it('loads TypeScript texel.config.ts and cleanly strips frontend fields from engine payload', async () => {
    const dir = mkTempProject('cfg');
    try {
      fs.writeFileSync(
        path.join(dir, 'texel.config.ts'),
        `
import github from 'texel/themes/github';
export default {
  site: { title: 'My Math Site', output: 'dist/site' },
  i18n: { defaultLocale: 'zh-CN' },
  theme: github.configure({ colorScheme: 'dark', lineNumbers: true }),
  math: { renderer: 'katex', macros: { RR: '\\\\mathbb{R}' } },
  graph: { enabled: true, maxLocalNodes: 120 },
};
`,
        'utf8',
      );
      const loaded = await loadConfig(dir);
      assert.ok(loaded.configPath?.endsWith('texel.config.ts'));
      assert.equal(loaded.config.site.title, 'My Math Site');
      assert.equal(loaded.config.theme.colorScheme, 'dark');
      assert.equal(loaded.config.theme.code.lineNumbers, true);
      assert.equal(loaded.config.graph.enabled, true);
      assert.equal(loaded.config.math.renderer, 'katex');

      const engine = extractEngineConfig(loaded.config);
      assert.deepEqual(engine.math.macros, { RR: '\\mathbb{R}' });
      assert.equal(engine.graph.max_local_nodes, 120);
      assert.equal('enabled' in engine.graph, false);
      assert.equal('theme' in engine, false);
      assert.equal('site' in engine, false);
      assert.equal('i18n' in engine, false);
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  it('rejects unknown keys with Levenshtein suggestions and rejects unsafe URLs', () => {
    assert.throws(
      () => validateAndNormalizeConfig({ theem: {} }),
      (err: unknown) =>
        err instanceof ConfigError &&
        err.diagnostic.code === 'E0002' &&
        err.diagnostic.key === 'unknown_config_key' &&
        err.diagnostic.params?.suggestion === 'theme',
    );
    assert.throws(
      () =>
        validateAndNormalizeConfig({
          site: { profile: { name: 'Lin', links: [{ label: 'Bad', url: 'javascript:alert(1)' }] } },
        }),
      (err: unknown) =>
        err instanceof ConfigError && err.diagnostic.key === 'unsafe_url_scheme',
    );
    assert.throws(
      () =>
        validateAndNormalizeConfig({
          math: { macros: { R1: '\\mathbb{R}' } },
        }),
      (err: unknown) =>
        err instanceof ConfigError &&
        err.diagnostic.code === 'E0002' &&
        err.diagnostic.key === 'invalid_math_macro_name',
    );
    assert.throws(
      () =>
        validateAndNormalizeConfig({
          math: { macros: { RR: '\\mathbb{R}', '\\RR': '\\mathbf{R}' } },
        }),
      (err: unknown) =>
        err instanceof ConfigError &&
        err.diagnostic.code === 'E0002' &&
        err.diagnostic.key === 'duplicate_math_macro_name',
    );
  });

  it('supports custom locale overrides without touching Rust', () => {
    const i18n = createI18n('fr', {
      fr: {
        env: { theorem: 'Théorème' },
        diagnostics: { title_mismatch: 'Titre différent: {heading_title} != {frontmatter_title}' },
      },
    });
    assert.equal(i18n.tRefLabel('theorem', '1.2'), 'Théorème 1.2');
    assert.equal(
      i18n.tDiagnostic('title_mismatch', { heading_title: 'A', frontmatter_title: 'B' }, 'fallback'),
      'Titre différent: A != B',
    );
  });
});

describe('M36: end-to-end npm CLI (`new`, `check`, trilingual diagnostics, `graph`, `format`)', () => {
  it('scaffolds books (with & without parts), notebook chapter, and blog without texel.toml and validates via real texel-engine', () => {
    const dir = mkTempProject('e2e');
    try {
      fs.writeFileSync(
        path.join(dir, 'texel.config.ts'),
        `export default {
  site: { title: 'Test Site' },
  i18n: { defaultLocale: 'zh-CN' },
  theme: 'github',
};\n`,
        'utf8',
      );

      // 1. Create a book WITH parts, add a part, add a Markdown chapter and a Notebook chapter
      assert.equal(
        runCli(['new', 'book', 'analysis', '--parts', '--title', '数学分析', '--project', dir]).status,
        0,
      );
      assert.equal(
        runCli(['new', 'part', 'analysis/algebra', '--title', '线性代数', '--project', dir]).status,
        0,
      );
      assert.equal(
        runCli(['new', 'chapter', 'analysis/algebra/matrices', '--title', '矩阵基础', '--project', dir]).status,
        0,
      );
      assert.equal(
        runCli([
          'new',
          'chapter',
          'analysis/algebra/lab',
          '--notebook',
          '--title',
          '数值实验',
          '--project',
          dir,
        ]).status,
        0,
      );

      // 2. Create a flat book WITHOUT parts and add a chapter
      assert.equal(
        runCli(['new', 'book', 'notes', '--title', '短篇讲义', '--project', dir]).status,
        0,
      );
      assert.equal(
        runCli(['new', 'chapter', 'notes/second', '--title', '第二章', '--project', dir]).status,
        0,
      );

      // 3. Create a blog post
      assert.equal(
        runCli(['new', 'blog', 'svd', '--title', '理解奇异值分解', '--project', dir]).status,
        0,
      );

      // Verify zero texel.toml exists anywhere
      assert.equal(fs.existsSync(path.join(dir, 'texel.toml')), false);

      // 4. Run `texel check --json` via real texel-engine
      const chk = runCli(['check', '--project', dir, '--json']);
      assert.equal(chk.status, 0, `check failed:\n${chk.stdout}\n${chk.stderr}`);
      const chkJson = JSON.parse(chk.stdout);
      assert.equal(chkJson.ok, true);
      assert.equal(chkJson.locale, 'zh-CN');

      // 5. Run `texel graph` and verify pure GraphV3 JSON (zero `.html`)
      const gr = runCli(['graph', '--project', dir]);
      assert.equal(gr.status, 0, gr.stderr);
      assert.equal(gr.stdout.includes('.html'), false);
      const graphJson = JSON.parse(gr.stdout);
      assert.equal(graphJson.schema_version, 3);
      assert.ok(Array.isArray(graphJson.nodes) && graphJson.nodes.length > 0);

      // 6. Test `texel format` check + write on a Markdown file
      const blogPath = path.join(dir, 'blogs/svd/index.md');
      fs.appendFileSync(blogPath, '\n中文English混排。\n', 'utf8');
      assert.equal(runCli(['format', 'blogs/svd/index.md', '--project', dir, '--check']).status, 1);
      assert.equal(runCli(['format', 'blogs/svd/index.md', '--project', dir, '--write']).status, 0);
      assert.ok(fs.readFileSync(blogPath, 'utf8').includes('中文 English 混排。'));

      // 7. Introduce a blog H1 != frontmatter title mismatch and verify trilingual frontend diagnostic i18n!
      fs.writeFileSync(blogPath, '---\ntitle: 正确标题\n---\n\n# 错误标题\n\n正文。\n', 'utf8');

      const zhRes = runCli(['check', '--project', dir, '--locale', 'zh-CN']);
      assert.equal(zhRes.status, 1);
      assert.ok(zhRes.stderr.includes('正文一级标题「错误标题」与 Frontmatter 中的 title「正确标题」不一致'), zhRes.stderr);

      const enRes = runCli(['check', '--project', dir, '--locale', 'en']);
      assert.equal(enRes.status, 1);
      assert.ok(enRes.stderr.includes('Heading `# 错误标题` does not match frontmatter title `正确标题`'), enRes.stderr);

      const jaRes = runCli(['check', '--project', dir, '--locale', 'ja']);
      assert.equal(jaRes.status, 1);
      assert.ok(jaRes.stderr.includes('Frontmatter の title `正确标题` と一致しません'), jaRes.stderr);
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  it('validates compiler.mode config and reports trilingual history rename hints across strict and loose modes', () => {
    assert.equal(validateAndNormalizeConfig({}).compiler.mode, 'strict');
    assert.equal(validateAndNormalizeConfig({ compiler: { mode: 'loose' } }).compiler.mode, 'loose');
    assert.equal(
      extractEngineConfig(validateAndNormalizeConfig({ compiler: { mode: 'loose' } })).compiler.mode,
      'loose',
    );
    assert.throws(
      () => validateAndNormalizeConfig({ compiler: { mode: 'relaxed' as never } }),
      (err: unknown) =>
        err instanceof ConfigError &&
        err.diagnostic.code === 'E0002' &&
        err.diagnostic.key === 'invalid_config_enum',
    );
    assert.throws(
      () => validateAndNormalizeConfig({ compiler: { extra: true } as never }),
      (err: unknown) => err instanceof ConfigError && err.diagnostic.code === 'E0002',
    );

    const dir = mkTempProject('history-modes');
    try {
      fs.writeFileSync(
        path.join(dir, 'texel.config.ts'),
        `export default {\n  site: { title: 'History & Mode Test' },\n  compiler: { mode: 'loose' },\n};\n`,
        'utf8',
      );
      fs.mkdirSync(path.join(dir, 'books', 'math'), { recursive: true });
      fs.writeFileSync(
        path.join(dir, 'books', 'math', 'index.md'),
        `---\ntitle: 数学\nchapters:\n  - ch1.md\n  - ch2.md\n---\n`,
        'utf8',
      );
      fs.writeFileSync(
        path.join(dir, 'books', 'math', 'ch1.md'),
        `# 第一章\n\n$$\ne^{i\\pi} + 1 = 0\n$$ {#eq-euler}\n`,
        'utf8',
      );
      fs.writeFileSync(
        path.join(dir, 'books', 'math', 'ch2.md'),
        `# 第二章\n\n见 @ref(eq-euler)。\n`,
        'utf8',
      );

      // Conflicting flags exit 2
      assert.equal(runCli(['check', '--project', dir, '--strict', '--loose']).status, 2);

      // 1. Clean initial check writes `.texel/cache/symbol-history.json`
      const clean = runCli(['check', '--project', dir, '--strict', '--json']);
      assert.equal(clean.status, 0, clean.stderr);

      // 2. Rename equation ID without updating @ref(eq-euler)
      fs.writeFileSync(
        path.join(dir, 'books', 'math', 'ch1.md'),
        `# 第一章\n\n$$\ne^{i\\pi} + 1 = 0\n$$ {#eq-complex-identity}\n`,
        'utf8',
      );

      // 3. Config defaults to loose -> succeeds (exit 0) with warning & rename hint!
      const looseZh = runCli(['check', '--project', dir, '--locale', 'zh-CN']);
      assert.equal(looseZh.status, 0, looseZh.stderr);
      assert.ok(looseZh.stderr.includes('warning[E0201]'), looseZh.stderr);
      assert.ok(looseZh.stderr.includes('eq-complex-identity'), looseZh.stderr);
      assert.ok(looseZh.stderr.includes('历史对比检测到该对象可能已重命名为'), looseZh.stderr);

      // 4. --strict overrides config's loose mode -> fails (exit 1) with localized hints in en & ja
      const strictEn = runCli(['check', '--project', dir, '--strict', '--locale', 'en']);
      assert.equal(strictEn.status, 1);
      assert.ok(strictEn.stderr.includes('error[E0201]'), strictEn.stderr);
      assert.ok(strictEn.stderr.includes('history diff indicates it was likely renamed to `eq-complex-identity`'), strictEn.stderr);
      assert.ok(strictEn.stderr.includes('Likely renamed definition `eq-complex-identity` is located here'), strictEn.stderr);

      const strictJa = runCli(['check', '--project', dir, '--strict', '--locale', 'ja']);
      assert.equal(strictJa.status, 1);
      assert.ok(strictJa.stderr.includes('`eq-complex-identity` に改名された可能性があります'), strictJa.stderr);
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });
});
