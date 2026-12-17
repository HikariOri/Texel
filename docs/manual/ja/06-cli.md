# 06 CLI リファレンス（Texel v2）

[简体中文](../06-cli.md) · [English](../en/06-cli.md) · **日本語**

Texel v2 は標準的な npm / pnpm コマンド（`pnpm create texel`、`pnpm texel <cmd>`、`npx texel <cmd>`）を提供し、内部で各プラットフォーム向けネイティブ `texel-engine` を自動実行します。

| コマンド | 説明 |
|---|---|
| `pnpm create texel [dir]` | 新規 Texel v2 プロジェクトを生成（`package.json`、`texel.config.ts`、サンプル書・ブログ・About） |
| `texel init [dir]` | 指定ディレクトリに Texel v2 プロジェクトを初期化（`--title`、`--locale`、`--parts`、`--force`、`--dry-run`） |
| `texel new book <slug>` | `books/<slug>/index.md` を作成（`--parts` で Part 付き構成） |
| `texel new part <book>/<part>` | Part を作成し書籍の `parts` に追記 |
| `texel new chapter <book>[/<part>]/<name>` | 単一ファイル章（`--notebook` で `.ipynb`）を作成し `chapters` に追記 |
| `texel new blog <slug>` | `blogs/<slug>/index.md` を作成（Frontmatter `title` と `#` を自動一致） |
| `texel dev` | ライブリロード開発サーバーを起動（スタイル変更のみなら Rust スキップ、エラー時は前回 `dist/` を保持しオーバーレイ表示） |
| `texel build` | Rust IR v3 コンパイル + React 19 SSG 静的サイトビルドを実行し `site.output` へアトミック出力（`-j, --jobs <N>`、`--execute`、`--no-cache`、`--json` 対応） |
| `texel preview` | ループバック静的プレビュー（動画の HTTP Byte Range `206`/`416` 対応） |
| `texel check` | 設定・Frontmatter・構文・参照・参考文献のみ検証（`-j, --jobs <N>`、`--json`、`--locale`、`--execute`） |
| `texel graph` | 全グラフまたは `--focus <id> --depth <1-3>` 局所サブグラフ JSON を出力 |
| `texel format <file>` | 和欧文・数式スペースの整形（`--check` / `--write`） |
| `texel trust <notebook>` | `--execute` 実行前に `.ipynb` パスを明示的に信頼登録 |
