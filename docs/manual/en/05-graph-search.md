# 05 Graphs, backlinks and search

[简体中文](../05-graph-search.md) · **English** · [日本語](../ja/05-graph-search.md) · [Contents](README.md)

## Inspect an image

Click a figure or focus it with Tab and press Enter or Space. Left and Right switch images on the page. Navigation is disabled for a single image.

Click the image to toggle between the initial view and 2× zoom. Use the wheel, zoom buttons or `+` and `-` keys for smaller steps. Drag with a mouse or finger to see the edges of an enlarged image. Click the percentage or press `0` to reset. Changing images also resets the view. Esc closes the viewer and returns focus to the original image.

## Explore a dependency

Enable the Knowledge Graph in `texel.config.ts` with `graph: { enabled: true }` (default `false`), then open `graph.html` or use the graph control from a page to center on its current object. In global mode nodes cluster by part and chapter. In local mode choose a depth of 1–3 and limit the size with `graph.maxLocalNodes` in `texel.config.ts`. Drag nodes, zoom with the wheel or buttons, and fit the view. Hover highlights neighbors. Click for a preview, double-click to read the source, or use the keyboard-accessible node list. Filter by kind, relation, part or text.

`graph.json` records a directed edge from the source to the target. Explicitly identified objects, document structure and cited works form the nodes. References do not imply dependencies. A cycle of `depends_on` edges produces W0601.

| Edge | Origin |
|---|---|
| `references` | `@id` |
| `proves` | `proof` with `of` |
| `cites` | `[@key]` |
| `contains` | Parent to child, hidden by default |
| `depends_on`, `derives_from`, `related_to` | `depends-on`, `derives-from`, `related-to` |
| `generalizes`, `specializes`, `illustrates`, `contradicts` | Same names in source |

A bundled native Canvas renderer draws the graph. Drag empty space to pan; wheel zoom stays anchored under the pointer. Touch supports two-finger zoom. Node sizes scale smoothly with their degree in the visible subgraph. Dragging a node pulls connected neighbors with damped live force physics that automatically settle to rest after release. Expand the **Forces & Display** panel in the sidebar to tune center, repel, and link forces, adjust link distance, toggle directed arrows, or reset the layout. Node positions are kept separately for local and global views within the current page and reset on reload. At low zoom, ordinary labels are hidden; the list and preview retain full titles.

## Backlinks and local search

Find the backlinks below each chapter or blog post. Entries are grouped by target. External references show the original paragraph or object, with math, code and figures. Expand same-page relationships separately. Hover a reference for a preview, then follow it. The highlight fades but the address retains its fragment. Click a figure to enlarge it, switch figures with the arrow keys and close with Esc.

Search uses the local `data/search.json` index. Search by object title or containing theorem and section, even for an untitled equation. To inspect a particular proof or definition at the terminal, try these commands from the repository root.

```sh
pnpm exec texel graph --project examples/textbook --focus notes::thm-ftc --depth 2 --json
pnpm exec texel graph --project examples/textbook --backlinks notes::def-limit
pnpm exec texel graph --project examples/textbook --focus notes::thm-ftc --kind theorem --relation depends_on --max-nodes 50
```
