---
id: ch-cli-diagnostics
---

# コマンドと診断コード

@ref(guide::ch-cli-diagnostics, text="简体中文") · @ref(guide-en::ch-cli-diagnostics, text="English") · 日本語

## 一連の操作

`texel --version` または `texel <command> --help` でオプションを確認できます。終了コード `0` は成功、`1` は文書または実行時のエラー、`2` は引数や設定のエラーです。対応コマンドでは `--json` で機械処理用の出力を得られます。

```sh
pnpm create texel library
cd library
pnpm install
pnpm exec texel new book algebra --title "線形代数"
pnpm exec texel new chapter matrices --book algebra --title "行列"
pnpm exec texel new blog svd --title "特異値分解ノート"
pnpm exec texel check
pnpm exec texel build --book algebra
pnpm exec texel dev
```

### プロジェクト作成と `new`

```text
pnpm create texel <DIR>
texel new <book|part|chapter|blog> <SLUG> [--project PATH] [--book ID] [--part ID] [--title TITLE] [--notebook]
```

`pnpm create texel` は `texel.config.ts`、`books/`、`blogs/` を備えた新しい v2 プロジェクトを作成します。`texel new` は書籍・部・章（`--notebook` で `.ipynb`）・ブログ記事のひな形を生成し、親の `index.md` の Frontmatter 一覧を自動更新します。

### `check` / `build`

```text
texel check [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--execute] [--no-cache] [--json]
texel build [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR] [--renderer katex|mathjax] [--execute] [--no-cache] [--json]
```

`check` は Rust エンジンで構文解析・採番・相互参照・安全検査を行い、HTML は出力しません。`build` はさらに Node.js の React 19 SSG（KaTeX/MathJax・Shiki・Vite アセット）を実行して `dist/` を原子的に更新します。

### `dev`

```text
texel dev [--project PATH] [--host HOST] [--port PORT] [--renderer katex|mathjax]
```

ループバック専用（`127.0.0.1`、`localhost`、`::1`）のローカルプレビューサーバーを起動し、ファイル保存時に自動で再ビルドします。`dev` は Notebook を実行しません。

### `graph`

```text
texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N]
    [--kind KIND] [--relation REL] [--include-contains] [--backlinks ID] [--json]
```

端末から全体図・局所図や被参照リンク（`--backlinks`）を照会します。複数作品のプロジェクトでは `作品ID::対象ID` を指定します。

### `format`

```text
texel format <FILE> [--project PATH] [--check | --write]
```

プロジェクト相対の `.md` ファイルに対して中国語と英数字・行内数式の空白を整形します（見出し・引用・コード・数式本体・リンクは保持）。`--check` は変更不要なら `0`、要修正または構文エラーなら `1` を返します。`--write` でファイルを上書きします。

### `trust`

```text
texel trust <NOTEBOOK_REL_PATH> [--project PATH] [--json]
```

コードを確認した後、プロジェクトルート・相対パス・コード指紋に紐づく許可を `.texel/trust.json` に記録します（セルは実行しません）。

### 環境変数

| 変数 | 用途 |
|---|---|
| `TEXEL_ENGINE_BIN` | Rust エンジン `texel-engine` 実行ファイルのパスを上書き |
| `TEXEL_WORKER_DIR` | `--execute` 用の `texel_worker/` ディレクトリ |

## 診断の言語を選ぶ

`LC_ALL`、`LC_MESSAGES`、`LANG` の順で最初の非空値を参照し（Windows でいずれも空ならユーザー表示言語）、中国語（`zh`）、日本語（`ja`）、英語を切り替えます。スクリプトでは `--json` の `code`・`reason`・位置情報を使ってください。

## コード一覧

| コード | 確認と対処 |
|---|---|
| `E0001` | 非対応機能または不明なテーマ名を確認します。 |
| `E0002` | 引数、`texel.config.ts` / Frontmatter の形式（`parts` と `chapters` の併用など）、相対パス、出力先重複、BibTeX / CSL / Notebook の形式を確認します。 |
| `E0003` | 権限、ファイル不足、UTF-8、シンボリックリンク、一時出力先、`dev` のポートを確認します。 |
| `E0101` | ブロック、数式、属性、参照式の閉じ忘れを確認します。 |
| `E0102` | 重複した属性、参照引数、または `#\|` 指令キーを除きます。 |
| `E0103` | 不明な属性、型不一致、数式内の `\label`/`\tag`/`\ref`、不正な `::: table` 本体、必須属性の欠落を確認します。 |
| `E0104` | 独自ブロックをリストや引用の外に移します。 |
| `E0105` | 見出し欠落、階層飛び、または Frontmatter の `title` と `#` 見出しの不一致を確認します。 |
| `E0106` | 128 段を超える入れ子、または v2 で廃止された `\include` の使用を確認します。 |
| `E0201` | 参照先の存在、作品 ID、グラフの対象 ID を確認します。 |
| `E0202` | 同一作品内の重複 ID を関連位置（`related`）に従って修正します。 |
| `E0204` | `proof` の `of` には証明可能な命題を指定します。 |
| `E0205` | `format="number"` には採番済みの対象が必要です。 |
| `E0206` | 小文字 ASCII の有効な ID を使い、予約接頭辞 `auto-` を避けます。 |
| `W0203` | ID 接頭辞を対象の種類に合わせます。 |
| `W0601` | 明示した `depends_on` 辺の循環を確認します。 |
| `E0301` | カウンター所属の衝突、範囲プレースホルダー不足、表示番号の重複を確認します。 |
| `E0401` / `E0402` | 未登録の BibTeX 文献キーまたはファイル横断の重複キーを確認します。 |
| `E0501` / `E0502` / `E0505` | `--execute` 時の未許可／変更済み `.ipynb`、ワーカー・カーネルのタイムアウトや異常、出力サイズ超過を確認します。 |
| `W0501` / `W0502` | 未実行の raw セルまたはスキップされたウィジェット出力を確認します。 |
| `E0701` / `E0702` | 図・グリッド・動画属性、メディアファイル、MP4/WebM ヘッダー、禁止された SVG の `DOCTYPE`/`ENTITY` を確認します。 |
