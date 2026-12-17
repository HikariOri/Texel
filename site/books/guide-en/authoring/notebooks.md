---
id: ch-notebooks
---

# Running Jupyter notebooks safely

@ref(guide::ch-notebooks, text="简体中文") · English · @ref(guide-ja::ch-notebooks, text="日本語")

@ref(notes::sec-ftc, text="Open the notebook example")

## Read stored output first

Point a section or article `source` at a v4 `.ipynb`. Markdown cells accept math, environments, references and citations. A v2 book supplies the H2 from the section title, so start headings inside cells at H3. By default Texel displays stored outputs without running Python or writing to the notebook.

## Review and authorize execution

**Notebook code runs with your user permissions.** Read every code cell before trusting it. Install the Python worker dependencies and a Jupyter kernel such as ipykernel yourself. Set `notebook.python` and `notebook.kernel_name` for that environment. Only after review, run these commands from the repository root.

```sh
texel trust analysis/ftc.ipynb --project examples/textbook
texel build --project examples/textbook --execute
```

`trust` records the project root, relative path and code fingerprint in `.texel/trust.json`. Trust again after moving the file or changing code, cell IDs, code order or effective `eval` settings. Output-only edits leave authorization intact. Unauthorized execution fails with E0501. Cells share one kernel in sequence. A timeout terminates the kernel and its children.

## Control a cell

```python
#| echo: false
#| output: true
print(6 * 7)
```

This displays 42 and hides the code. Leading `#|` directives override `cell.metadata.texel`, then project defaults. Do not repeat keys. The five switches default to true. Use `echo` for source, `output` for results and `warning` for warnings. Hiding warnings leaves errors visible. `eval: false` skips the cell and clears its old outputs in the execution copy. `cache: false` disables caching for the whole notebook. Use `label`, `fig-cap`, `tbl-cap` or `tbl-style` (`three-line` or `normal`) for a single figure or table.

Declare data files in `notebook.inputs`. Successful executions reuse the code, environment, timeout and input fingerprints. Force a fresh run with `--execute --no-cache`. Each output bundle uses the first supported representation in order of Markdown, SVG, PNG, JPEG, LaTeX, HTML and plain text. Markdown is parsed again. SVG and HTML are sanitized. Interactive widgets and arbitrary JavaScript are unsupported.
