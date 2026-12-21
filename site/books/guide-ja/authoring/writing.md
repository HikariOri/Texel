---
id: ch-writing
---

# Markdown と数式の書き方

@ref(guide::ch-writing, text="简体中文") · @ref(guide-en::ch-writing, text="English") · 日本語

## 多言語の文章と数式の組版

中国語の文章では「用 Python 取 3 个样本，设 $f(x) = x$。」のように、漢字と英単語・数字・行内数式の間に半角スペースを入れ、句読点の前後は詰めます。日本語の段落では日本語の表記に従います。コード、URL、参照先、定義済みの記号はそのままにします。

行内数式は `$x$` のように区切り記号の内側に空白を入れずに書きます。複数行の導出に番号を一つ付ける場合は、別行立て数式の中で `aligned` を使い、閉じる `$$` の行に ID を残します。

## 見出しと環境

CommonMark に加え、GFM の表、タスクリスト、取り消し線、脚注を使えます。コードや数式内の例は Texel の拡張構文として解釈されません。章ファイルでは H1（`#`）が章名、H2（`##`）が節名、H3～H6 がその下の見出しです。階層を飛ばさず、固定 ID は末尾に `{#sec-detail}` と書きます。番号は自動で付きます。

```markdown
::: definition {#def-even}
整数の 2 倍で表せる整数を偶数と呼ぶ。
:::

:::: theorem {#thm-even depends-on="def-even"}
二つの偶数の和は偶数である。

::: proof {of="thm-even"}
$2a+2b=2(a+b)$.
:::
::::
```

外側の区切りには内側より多くのコロンを使います。リストや引用の中に独自ブロックは置けません。共通属性は `#id`、`title`、`numbered` です。証明は `of` で命題に結び付けます。`depends-on`、`related-to`、`derives-from`、`generalizes`、`specializes`、`illustrates`、`contradicts` の対象が複数なら ID をコンマで区切ります。

| 既定の採番 | 環境 |
|---|---|
| あり | `definition theorem lemma corollary proposition axiom conjecture property identity example counterexample exercise algorithm` |
| なし | `proof solution remark assumption notation` |

## 数式と相互参照

行内数式は `$x^2$` のように区切りの内側に空白を置かず、1 行で書きます。ドル記号そのものは `\$` です。別行立ての式は `$$` の行で囲みます。複数行に一つの番号を付けるには `aligned` を使い、`RR` などのマクロは `texel.config.ts` の `math.macros` で定義します。`\label` や `\tag` による採番は避けます。任意のタイトルは検索結果やプレビューに表示されます。

```markdown
$$
(a+b)^2=a^2+2ab+b^2
$$ {#eq-square title="Expansion"}

@thm-even · @ref(eq-square, format="number") · @refs(def-even, thm-even)
```

前方参照とページをまたぐ参照が可能です。表示文を変えるには `@ref(thm-even, text="証明の考え方")`、別の作品には `@ref(notes::thm-ftc)`、記号そのものには `\@` を使います。参照先がなければビルドは停止します。番号だけの参照には採番済みの対象が必要です。

## ローカル動画

```markdown
::: embed {#fig-wave type="video" src="../wave.webm" poster="../cover.png" title="Sine wave" width="80%"}
:::

@ref(fig-wave)
```

Markdown ファイルからの相対パスで、プロジェクト内の MP4 または WebM を指定します。再生にはブラウザーが対応するコーデックが必要です。省略可能なポスター画像には図と同じ規則が適用されます。ブロック内は空にします。ブラウザーの再生操作を使い、自動再生はしません。外部 URL、iframe、スクリプトには対応しません。

`title` はプレーヤーの名前と既定の図説明に使われます。図説明を分ける場合は `caption` を指定します。`width` は 1%～100% の整数、`align` は `left`、`center`、`right` のいずれかです。動画は図として採番されます。`numbered=false` で採番を省略できます。

## 表、図、参考文献

```markdown
::: table {#tbl-d caption="Derivatives"}
| Function | Derivative |
|---|---|
| $x^2$ | $2x$ |
:::

![Circle](circle.svg){#fig-circle width="40%" align="center"}

::: figure-group {#fig-g columns="1fr 1fr" gap="16px" caption="Transforms"}
![Rotation](rotate.svg){#fig-rotate}
![Scaling](scale.svg){#fig-scale}
:::
```

画像は原稿と同じ階層（または `assets/`）に置き、パスを調整します。単独の画像と GFM 表は自動採番されます。表のスタイルは `texel.config.ts` の `reader.table.style`（既定は三線表の `'three-line'`、通常表は `'normal'`）を引き継ぎ、個別の表は `::: table {style="normal"}` または `::: table {style="three-line"}` で上書きできます。表内の数式では `\vert` を使います。PNG、JPEG、WebP、GIF、安全処理した SVG に対応します。`columns` は 1～6 または比率です。任意の `areas` は長方形、`gap` は 0～64px とします。狭い画面では縦に並びます。子図は 2.3(a) のように図群の番号を引き継ぎます。

`bibliography.sources` に BibTeX ファイルを登録し、`[@rudin1976, pp. 8-10; @lang2002]` と引用します。文献キーは本文の ID と別に管理されます。引用された項目だけが掲載されます。空の `::: bibliography` ブロックで掲載位置を指定するか、`references.html` を開きます。DOI の取得は行いません。

## Callout ブロック

引用ブロック記法（`> [!type]`、任意の `+` 展開 / `-` 折りたたみ、任意のインライン見出し）または `#id` や定理・表などの入れ子に使える `::: callout` コンテナ記法の両方に対応します。

```markdown
> [!tip]+ 数式入り見出し $e^{i\pi}+1=0$
> 本文では数式、コード、相互参照、文献引用、入れ子 Callout が使えます。

:::: callout {#cal-note type="warning" title="注意点" fold="closed"}
コンテナ記法では `fold="none" | "open" | "closed"` とカスタムブロックの入れ子に対応します。
::::
```

組み込み種別（大文字・小文字を区別しません）：`note`、`tip`（`hint`）、`info`、`important`、`warning`（`caution`）、`danger`（`error`）、`question`（`faq`）、`abstract`（`summary`）、`success`（`check`）、`example`、`quote`。未知の種別、`type` の欠落、不正な `fold` 値は `E0103` でビルドを停止します。リテラルとして `[!note]` を書く場合は `> \[!note]` とエスケープします。

::: embed {#fig-wave type="video" src="assets/wave.webm" poster="assets/cover.png" title="正弦波の伝播" width="80%"}
:::

## タブ切替ブロック {#sec-tabs}

外側の `:::: tabs` と内側の `::: tab {title="..."}` で、複数言語のコード例やコマンドを切り替えて表示できます。外側では `#id`、ページ内の同グループを連動・保存する `sync="<group>"`、初期選択の `default=<0始まりの番号 | key | title>` を指定でき、各 `tab` には必須の `title` と任意の `key` を指定します。

:::: tabs {#tabs-install-demo sync="pkg"}
::: tab {title="pnpm" key="pnpm"}
```bash
pnpm add -D texel
```
:::
::: tab {title="npm" key="npm"}
```bash
npm install -D texel
```
:::
::::

タブ内では数式・コード・表・相互参照（非表示タブ内のアンカーへジャンプすると自動で該当タブへ切替）をすべて利用でき、印刷時はすべてのパネルが見出し付きで展開されます。空の `tabs`、`tab` 以外の直接の子要素、単独の `tab`、`title` の欠落、不正な `default` はコンパイル時に `E0103` となります。
