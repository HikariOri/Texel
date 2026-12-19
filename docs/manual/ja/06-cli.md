# 06 CLI リファレンス（Texel v2）

[简体中文](../06-cli.md) · [English](../en/06-cli.md) · **日本語**

Texel v2 は標準的な npm / pnpm コマンド（`pnpm create texel`、`pnpm texel <cmd>`、`npx texel <cmd>`）を提供し、内部で各プラットフォーム向けネイティブ `texel-engine` を自動実行します。

| コマンド | 説明 |
|---|---|
| `texel tui [--project <path>] [--locale <locale>]` | ↑/↓ または 1–9 で選択し Enter で実行、q で終了。3 はビルド段階と経過時間を表示。5 はメニュー言語で初期化（空欄で --project）、6 は書籍、7 は章を作成。/q で中止。ファイル一覧を確認し y で保存、Enter で中止。 |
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

## 対話モード

```bash
pnpm texel tui --project . --locale ja
```

ホームにはディレクトリ名、設定ファイルの有無、index.md を含む書籍とブログのディレクトリ数が表示されます。↑ ↓ または数字で選び Enter で決定します。完了・中止・失敗後はホームが更新されます。ホームで q または Esc を押すと終了します。

1. 5 で初期化します。新しいサブディレクトリを作成するとそのプロジェクトに切り替わります。空欄で現在のディレクトリを使用します。
2. 6 で書籍を作り、7 で章を追加します。矢印で書籍または部（例 algebra/part-1）を選択し、Esc で戻ります。一覧にない場合は手入力できます。変更予定を確認し y で保存、/q で中止します。
3. 3 でビルドし 4 でプレビューします。2 で開発サーバーを起動できます。起動後に Enter または Esc で停止してホームに戻ります。

件数は Frontmatter を検証しません。1 で検査してください。スクリプトで終了コードが必要な場合は各コマンドを直接使用してください。

幅の広い端末では操作を2列に表示します。j/k で下・上に移動し、? でヘルプ、/ でコマンド名・番号・表示名を検索します。検索中は矢印で選択、Enter で実行、Esc で検索解除。8 で部構成の書籍に部を追加し、9 でブログ記事を作成します。ID とタイトルを入力し、変更予定を確認します。

### プロジェクトの参照と診断

`texel tui` のホームで `/tree` と入力して Enter を押すか、↑ で 10 番を選びます。部・章・付録はマニフェスト順です。`+` の項目で Enter を押すと部や章を追加できます。`!` はファイルの欠落を示します。Esc で戻ります。

1 と Enter で検査します。1、2、3 と Enter で全件、エラー、警告を切り替えます。診断を選び Enter を押すと全文と関連位置を確認できます。ホームで 3 と Enter を押すとビルドし、各段階の所要時間と成功時のページ数・素材数を表示します。Ctrl+C で次の段階の前に中止します。公開処理中は完了を待ちます。
