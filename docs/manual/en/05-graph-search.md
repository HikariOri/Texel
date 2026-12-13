# 05 Graphs, backlinks and search

[简体中文](../05-graph-search.md) · **English** · [日本語](../ja/05-graph-search.md) · [Contents](README.md)

## Explore a dependency

Open `graph.html` or use the graph control from a page to center on its current object. In global mode nodes cluster by part and chapter. In local mode choose a depth of 1–3 and limit the size with `graph.max_local_nodes`. Drag nodes, zoom with the wheel or buttons, and fit the view. Hover highlights neighbors. Click for a preview, double-click to read the source, or use the keyboard-accessible node list. Filter by kind, relation, part or text.

`graph.json` records a directed edge from the source to the target. Explicitly identified objects, document structure and cited works form the nodes. References do not imply dependencies. A cycle of `depends_on` edges produces W0601.

| Edge | Origin |
|---|---|
| `references` | `@id` |
| `proves` | `proof` with `of` |
| `cites` | `[@key]` |
| `contains` | Parent to child, hidden by default |
| `depends_on`, `derives_from`, `related_to` | `depends-on`, `derives-from`, `related-to` |
| `generalizes`, `specializes`, `illustrates`, `contradicts` | Same names in source |

## Backlinks and local search

Find the backlinks below the whole chapter in v2 or the section in v1. Entries are grouped by target. External references show the original paragraph or object, with math, code and figures. Expand same-page relationships separately. Hover a reference for a preview, then follow it. The highlight fades but the address retains its fragment. Click a figure to enlarge it, switch figures with the arrow keys and close with Esc.

Search uses the local `search.json` index. Search by object title or containing theorem and section, even for an untitled equation. To inspect a particular proof or definition at the terminal, try these commands from the repository root.

```sh
texel graph --project examples/textbook --focus thm-ftc --depth 2 --json
texel graph --project examples/textbook --backlinks def-limit
texel graph --project examples/textbook --focus thm-ftc --kind theorem --relation depends_on --max-nodes 50
```
