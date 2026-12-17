---
id: ch-notebooks
---

# Jupyter Notebook の安全な実行

@ref(guide::ch-notebooks, text="简体中文") · @ref(guide-en::ch-notebooks, text="English") · 日本語

@ref(notes::sec-ftc, text="Notebook の実例を開く")

## まず保存済みの出力を読む

節または記事の `source` に v4 の `.ipynb` を指定します。Markdown セルでは数式、環境、参照、引用が使えます。v2 書籍の H2 は節名から作るため、セル内の見出しは H3 から始めます。通常は Python を起動せず、保存済み出力を表示し、原稿には書き込みません。

## コードを確認して実行を許可する

**Notebook のコードは現在のユーザー権限で実行されます。** 許可する前にすべてのコードセルを確認してください。Python ワーカーの依存パッケージと ipykernel などの Jupyter カーネルを用意し、`notebook.python` と `notebook.kernel_name` を設定します。内容を確認してからリポジトリのルートで実行します。

```sh
texel trust analysis/ftc.ipynb --project examples/textbook
texel build --project examples/textbook --execute
```

`trust` はプロジェクトルート、相対パス、コードの指紋に対応する許可を `.texel/trust.json` に保存します。移動、コード、セル ID、コード順、実効 `eval` の変更後は再確認が必要です。保存済み出力だけの変更では失効しません。未許可の実行は E0501 になります。同じカーネルで順番に実行し、タイムアウト時は子プロセスも終了します。

## セルを制御する

```python
#| echo: false
#| output: true
print(6 * 7)
```

コードを隠し、42 を表示します。先頭の `#|`、`cell.metadata.texel`、プロジェクト設定の順に優先されます。キーは重複させません。五つのスイッチは既定で true です。`echo` はコード、`output` は結果、`warning` は警告の表示を制御します。エラーは非表示になりません。`eval: false` は実行用コピーのセルを飛ばし古い出力を消します。`cache: false` は Notebook 全体のキャッシュを無効にします。単一の図や表には `label`、`fig-cap`、`tbl-cap`、`tbl-style`（`three-line` または `normal`）を使えます。

データファイルは `notebook.inputs` に登録します。コード、環境、制限時間、入力の情報から成功時の結果を再利用します。再実行には `--execute --no-cache` を使います。出力は Markdown、SVG、PNG、JPEG、LaTeX、HTML、平文の順で最初に使える形式を選びます。Markdown は再解析し、SVG と HTML は安全処理します。ウィジェットや任意の JavaScript は実行できません。
