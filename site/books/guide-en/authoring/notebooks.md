---
id: ch-notebooks
---

# Running Jupyter notebooks safely

@ref(guide::ch-notebooks, text="简体中文") · English · @ref(guide-ja::ch-notebooks, text="日本語")

@ref(notes::sec-ftc, text="Open the notebook example")

## Read stored output first

List a v4 `.ipynb` file in a book or part `chapters` list (or place it under a blog folder). Markdown cells accept math, environments, references and citations, using `#` for the chapter title and `##` for sections. By default Texel displays stored outputs without running Python or writing to the notebook.

## Review and authorize execution

**Notebook code runs with your user permissions.** Read every code cell before trusting it. Install the Python worker dependencies and a Jupyter kernel such as ipykernel yourself. Configure `notebook.python` and `notebook.kernelName` in `texel.config.ts`. Only after review, run these commands from the repository root.

```sh
pnpm exec texel trust books/notes/analysis/ftc.ipynb --project examples/textbook
pnpm exec texel build --project examples/textbook --execute
```

`trust` records the project root, relative path and code fingerprint in `.texel/trust.json`. Trust again after moving the file or changing code, cell IDs, code order or effective `eval` settings. Output-only edits leave authorization intact. Unauthorized execution fails with E0501. Cells share one kernel in sequence. A timeout terminates the kernel and its children.

## Control a cell

```python
#| echo: false
#| output: true
print(6 * 7)
```

This displays 42 and hides the code. Leading `#|` directives override `cell.metadata.texel`, then project defaults. Do not repeat keys. The five switches default to true. Use `echo` for source, `output` for results and `warning` for warnings. Hiding warnings leaves errors visible. `eval: false` skips the cell and clears its old outputs in the execution copy. `cache: false` disables caching for the whole notebook. Use `label`, `fig-cap`, or `tbl-cap` for a single figure or table (table styling is controlled by the active theme).

Declare data files in `notebook.inputs`. Successful executions reuse the code, environment, timeout and input fingerprints. Force a fresh run with `--execute --no-cache`. Each output bundle uses the first supported representation in order of Markdown, SVG, PNG, JPEG, LaTeX, HTML and plain text. Markdown is parsed again. SVG and HTML are sanitized. Interactive widgets and arbitrary JavaScript are unsupported.
