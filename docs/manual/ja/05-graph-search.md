# 05 グラフ、被参照リンク、検索

[简体中文](../05-graph-search.md) · [English](../en/05-graph-search.md) · **日本語** · [目次](README.md)

## 画像を拡大する

本文の図をクリックするか、Tab で図にフォーカスして Enter またはスペースを押します。左右の矢印キーで同じページの画像を切り替えます。画像が 1 枚の場合、切り替えボタンは無効です。

画像をクリックすると初期表示と 2 倍表示を切り替えられます。ホイール、拡大・縮小ボタン、または `+` と `-` キーで倍率を調整します。拡大後はマウスや指でドラッグして画面外の部分を確認できます。倍率表示をクリックするか `0` を押すと初期表示に戻ります。画像を切り替えても表示がリセットされます。Esc で閉じると元の画像にフォーカスが戻ります。

## 依存関係をたどる

`graph.html` を開くか、各ページのグラフボタンから現在の対象を中心に表示します。全体図は部と章ごとにまとまります。局所図の深さは 1～3 で、`graph.max_local_nodes` がノード上限です。ドラッグで移動し、ホイールやボタンで拡大縮小します。ポイントすると隣接ノードが強調されます。クリックでプレビュー、ダブルクリックで本文を開きます。キーボードで操作できる一覧もあります。種類、関係、部、文字列で絞り込めます。

`graph.json` は参照元から参照先への有向辺を記録します。明示的な ID を持つ対象、文書構造、引用文献がノードになります。参照と依存は別々です。`depends_on` の循環には W0601 が出ます。

| 辺 | 生成元 |
|---|---|
| `references` | `@id` |
| `proves` | `proof` の `of` |
| `cites` | `[@key]` |
| `contains` | 親から子。既定では非表示 |
| `depends_on`, `derives_from`, `related_to` | `depends-on`, `derives-from`, `related-to` |
| `generalizes`, `specializes`, `illustrates`, `contradicts` | 原稿の同名属性 |

## 被参照リンクとローカル検索

v2 では章末、v1 では節末に被参照リンクがあります。参照先ごとにまとまり、別ページからの参照は数式、コード、図を含む元の段落や対象を表示します。同じページ内の関係は展開して確認できます。参照にポインターを合わせるとプレビューが開きます。移動先の強調表示が消えた後も URL のフラグメントは残ります。図はクリックで拡大、矢印キーで切り替え、Esc で閉じます。

検索はローカルの `search.json` を使います。無題の式でも、所属する定理や節の名前で探せます。端末から特定の定理や定義を確認するには、リポジトリのルートで次を試してください。

```sh
texel graph --project examples/textbook --focus thm-ftc --depth 2 --json
texel graph --project examples/textbook --backlinks def-limit
texel graph --project examples/textbook --focus thm-ftc --kind theorem --relation depends_on --max-nodes 50
```
