# 03 Writing mathematics in Markdown

[简体中文](../03-writing.md) · **English** · [日本語](../ja/03-writing.md) · [Contents](README.md)

## Typography in mixed-language notes

In Chinese prose, leave a space around Latin words, numbers and inline math where they meet Chinese characters. Keep Chinese punctuation adjacent, as in “用 Python 取 3 个样本，设 $f(x) = x$。” Use the punctuation conventions of the surrounding language. Preserve code, URLs, reference targets and established notation.

Write `$x$` without spaces inside the delimiters. For a derivation with one number, use `aligned` inside one display and keep its ID on the closing `$$` line.

## Headings and environments

Use CommonMark with GFM tables, task lists, strikethrough and footnotes. Code and math protect literal examples from Texel extensions. Every chapter file uses H1 (`#`) for the chapter title, H2 (`##`) for sections, and H3–H6 for subsections. Never skip a level. Append `{#sec-detail}` to provide a stable ID. Let Texel supply numbers.

```markdown
::: definition {#def-even}
An integer is even if it is twice an integer.
:::

:::: theorem {#thm-even depends-on="def-even"}
The sum of two even integers is even.

::: proof {of="thm-even"}
$2a+2b=2(a+b)$.
:::
::::
```

Use more colons on outer fences. Keep custom blocks out of lists and block quotes. Common attributes include `#id`, `title` and `numbered`. Use `of` to connect a proof to its claim. For multiple targets, separate IDs with commas in `depends-on`, `related-to`, `derives-from`, `generalizes`, `specializes`, `illustrates` or `contradicts`.

| Default | Environments |
|---|---|
| Numbered | `definition theorem lemma corollary proposition axiom conjecture property identity example counterexample exercise algorithm` |
| Unnumbered | `proof solution remark assumption notation` |

## Math and references

Write inline math as `$x^2$` on one line without spaces inside the delimiters. Escape a literal dollar as `\$`. Put `$$` on separate lines around display math. Use `aligned` for a single numbered group, and configure macros such as `RR` under `math.macros` in `texel.config.ts`. Avoid TeX numbering commands like `\label` or `\tag`. Optional titles appear in previews and search.

```markdown
$$
(a+b)^2=a^2+2ab+b^2
$$ {#eq-square title="Expansion"}

@thm-even · @ref(eq-square, format="number") · @refs(def-even, thm-even)
```

Plain references support forward and cross-page targets. Use `@ref(thm-even, text="proof idea")` for custom wording, `@ref(notes::thm-ftc)` for another work and `\@` for a literal sign. Missing targets stop the build. A number-only link needs a numbered target.

## Local video

```markdown
::: embed {#fig-wave type="video" src="../wave.webm" poster="../cover.png" title="Sine wave" width="80%"}
:::

@ref(fig-wave)
```

Paths are relative to the Markdown file and must stay inside the project. Use a local MP4 or WebM file with a browser-compatible codec. The optional poster follows the image rules. Leave the block empty. The native player does not autoplay. Remote URLs, iframes and scripts are unsupported.

`title` labels the player and supplies the default caption. Set `caption` separately if needed. Use an integer percentage from 1% to 100% for `width` and `left`, `center` or `right` for `align`. Videos share figure numbering unless you specify `numbered=false`.

## Tables, figures and bibliography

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

Place the three images beside the source (or inside `assets/`) and adjust the paths. Standalone images and GFM tables get numbers automatically. Tables inherit `reader.table.style` (`'three-line'` by default, or `'normal'` for bordered grid tables) from `texel.config.ts`, and individual tables can override it with `::: table {style="normal"}` or `::: table {style="three-line"}`. Use `\vert` in table math. PNG, JPEG, WebP, GIF and sanitized SVG are supported. Set `columns` to 1–6 or fractional weights. Optional `areas` must be rectangular, and `gap` ranges from 0 to 64px. Narrow screens stack panels. Subfigures inherit the group number, for example 2.3(a).

Register BibTeX files under `bibliography.sources` and cite with `[@rudin1976, pp. 8-10; @lang2002]`. Citation keys have their own namespace. Only cited entries appear. Use an empty `::: bibliography` block to choose placement or open `references.html`. Texel does not fetch DOI data.

## Callouts

Write callouts with blockquote markers (`> [!type]`, optional `+` to start expanded or `-` to start collapsed, and an optional inline title) or with a `::: callout` container when you need `#id` anchors or nested Texel blocks such as theorems or tables:

```markdown
> [!tip]+ Collapsible tip with $e^{i\pi}+1=0$
> Body text supports math, code, cross-references, citations, and nested callouts.

:::: callout {#cal-note type="warning" title="Common pitfall" fold="closed"}
Container callouts support `fold="none" | "open" | "closed"` and nested blocks.
::::
```

Built-in types (case-insensitive): `note`, `tip` (`hint`), `info`, `important`, `warning` (`caution`), `danger` (`error`), `question` (`faq`), `abstract` (`summary`), `success` (`check`), `example`, and `quote`. Unknown types, missing `type`, or invalid `fold` values fail compilation with `E0103`. Escape literal markers with `> \[!note]`.

## Interactive media

Use an empty container with a title. Supply a Sketchfab or YouTube ID, or a full Desmos calculator or 3D URL. The reader activates each external frame separately. Source links remain available in print and without JavaScript.

~~~markdown
::: embed {type="sketchfab" src="25c098543a2d4f579bee56ba7d82b70d" title="3D model"}
:::

::: embed {type="desmos" src="https://www.desmos.com/calculator/4ssj1lzhvp?embed" title="Graph"}
:::

::: embed {type="desmos" src="https://www.desmos.com/3d/23cep9amn9" title="3D graph"}
:::

::: embed {type="youtube" src="M7lc1UVf-VE" title="YouTube demo"}
:::
~~~

Sketchfab uses Model numbers. Local video and YouTube share Video numbers. Desmos shares Figure numbers with images.

~~~markdown
::: embed {type="youtube" src="M7lc1UVf-VE" title="Demo" numbered=false}
:::
~~~
