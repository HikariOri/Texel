import '../types';
import { kindLabel, relationLabel, t } from '../lib/i18n';
import type { GraphEdge, GraphNode, SearchItem } from '../types';

function initGraph(): void {
  const canvas = document.getElementById('tx-graph-canvas');
  const graph = window.TEXEL_GRAPH;
  if (!canvas || !graph || typeof window.texelCreateGraph !== 'function') {
    return;
  }

  const searchItems: SearchItem[] = Array.isArray(window.TEXEL_SEARCH?.items) ? window.TEXEL_SEARCH!.items! : [];
  const searchById: Record<string, SearchItem> = Object.create(null);
  searchItems.forEach((it) => {
    searchById[it.id] = it;
  });

  const nodesById: Record<string, GraphNode> = Object.create(null);
  graph.nodes.forEach((n) => {
    nodesById[n.id] = n;
  });

  const modeEl = document.getElementById('tx-graph-mode') as HTMLSelectElement;
  const focusEl = document.getElementById('tx-graph-focus') as HTMLSelectElement;
  const depthEl = document.getElementById('tx-graph-depth') as HTMLSelectElement;
  const kindEl = document.getElementById('tx-graph-kind') as HTMLSelectElement;
  const relEl = document.getElementById('tx-graph-relation') as HTMLSelectElement;
  const partEl = document.getElementById('tx-graph-part') as HTMLSelectElement;
  const searchEl = document.getElementById('tx-graph-search') as HTMLInputElement;
  const containsEl = document.getElementById('tx-graph-contains') as HTMLInputElement;
  const statusEl = document.getElementById('tx-graph-status') as HTMLElement;
  const previewEl = document.getElementById('tx-graph-preview') as HTMLElement;
  const listEl = document.getElementById('tx-graph-list') as HTMLElement;

  const maxLocal = Math.max(1, Number(graph.max_local_nodes) || 300);

  const kinds: Record<string, boolean> = Object.create(null);
  const rels: Record<string, boolean> = Object.create(null);
  const parts: GraphNode[] = [];

  graph.nodes.forEach((n) => {
    kinds[n.kind] = true;
    if (n.kind === 'part') parts.push(n);
    const opt = document.createElement('option');
    opt.value = n.id;
    opt.textContent = `${n.number ? `${n.number} ` : ''}${n.title || n.id} [${n.id}]`;
    focusEl.appendChild(opt);
  });
  graph.edges.forEach((e) => {
    if (e.kind !== 'contains') rels[e.kind] = true;
  });
  Object.keys(kinds)
    .sort()
    .forEach((k) => {
      const opt = document.createElement('option');
      opt.value = k;
      opt.textContent = kindLabel(k);
      kindEl.appendChild(opt);
    });
  Object.keys(rels)
    .sort()
    .forEach((r) => {
      const opt = document.createElement('option');
      opt.value = r;
      opt.textContent = relationLabel(r);
      relEl.appendChild(opt);
    });
  parts.forEach((p) => {
    const opt = document.createElement('option');
    opt.value = p.id;
    opt.textContent = `${p.number ? `${p.number} ` : ''}${p.title || p.id}`;
    partEl.appendChild(opt);
  });

  const urlParams = new URLSearchParams(window.location.search);
  const paramFocus = urlParams.get('focus');
  const degree: Record<string, number> = Object.create(null);
  graph.edges.forEach((e) => {
    if (e.kind === 'contains' || e.from === e.to) return;
    degree[e.from] = (degree[e.from] || 0) + 1;
    degree[e.to] = (degree[e.to] || 0) + 1;
  });

  function pickDefaultFocus(): string {
    let bestNonStruct: { id: string; deg: number } | null = null;
    let bestAny: { id: string; deg: number } | null = null;
    for (const n of graph!.nodes) {
      const deg = degree[n.id] || 0;
      if (deg <= 0) continue;
      const structural = n.kind === 'part' || n.kind === 'chapter' || n.kind === 'section';
      if (!structural && (!bestNonStruct || deg > bestNonStruct.deg)) {
        bestNonStruct = { id: n.id, deg };
      }
      if (!bestAny || deg > bestAny.deg) {
        bestAny = { id: n.id, deg };
      }
    }
    if (bestNonStruct) return bestNonStruct.id;
    if (bestAny) return bestAny.id;
    const nonStruct = graph!.nodes.find((n) => n.kind !== 'part' && n.kind !== 'chapter' && n.kind !== 'section');
    return (nonStruct || graph!.nodes[0] || { id: '' }).id;
  }

  const defaultFocus = paramFocus && nodesById[paramFocus] ? paramFocus : pickDefaultFocus();
  focusEl.value = defaultFocus;
  let selectedId = defaultFocus;

  function computeSubgraph() {
    const mode = modeEl.value;
    const focus = focusEl.value || defaultFocus;
    const depth = Math.min(3, Math.max(1, Number(depthEl.value) || 2));
    const kindFilter = kindEl.value;
    const relFilter = relEl.value;
    const partFilter = partEl.value;
    const q = (searchEl.value || '').trim().toLowerCase();
    const includeContains = !!containsEl.checked;

    const edgeAllowed = (e: GraphEdge) => {
      if (!includeContains && e.kind === 'contains') return false;
      if (relFilter !== 'all' && e.kind !== relFilter) return false;
      return true;
    };

    let candidateIds: Record<string, boolean> | null = null;
    let truncated = false;

    if (mode === 'local' && focus && nodesById[focus]) {
      const adj: Record<string, string[]> = Object.create(null);
      graph!.edges.forEach((e) => {
        if (!edgeAllowed(e)) return;
        (adj[e.from] ||= []).push(e.to);
        (adj[e.to] ||= []).push(e.from);
      });
      Object.keys(adj).forEach((k) => adj[k].sort());

      const visited: Record<string, boolean> = Object.create(null);
      let visitedCount = 1;
      visited[focus] = true;
      const queue = [{ id: focus, d: 0 }];
      let head = 0;
      while (head < queue.length) {
        const cur = queue[head++];
        if (cur.d >= depth) continue;
        for (const p of adj[cur.id] || []) {
          if (visited[p]) continue;
          if (visitedCount >= maxLocal) {
            truncated = true;
            continue;
          }
          visited[p] = true;
          visitedCount += 1;
          queue.push({ id: p, d: cur.d + 1 });
        }
      }
      candidateIds = visited;
    }

    const visibleNodes = graph!.nodes.filter((n) => {
      if (candidateIds && !candidateIds[n.id]) return false;
      if (kindFilter !== 'all' && n.kind !== kindFilter) return false;
      if (partFilter !== 'all' && n.part !== partFilter && n.id !== partFilter) return false;
      if (q) {
        const hay = `${n.id || ''} ${n.title || ''} ${n.number || ''}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    const visibleSet: Record<string, boolean> = Object.create(null);
    visibleNodes.forEach((n) => {
      visibleSet[n.id] = true;
    });

    const visibleEdges = graph!.edges.filter((e) => edgeAllowed(e) && visibleSet[e.from] && visibleSet[e.to]);
    return { mode, nodes: visibleNodes, edges: visibleEdges, truncated };
  }

  const renderer = window.texelCreateGraph(
    canvas,
    (id) => renderPreview(id),
    (id) => {
      const node = nodesById[id];
      if (node?.href) window.location.href = node.href;
    },
  );
  window.texelGraph = renderer;

  function renderPreview(id: string): void {
    selectedId = id;
    renderer.select(id);
    const node = nodesById[id];
    previewEl.textContent = '';

    const heading = document.createElement('h2');
    heading.textContent = t('节点预览', 'Node Preview', 'ノードプレビュー');
    previewEl.appendChild(heading);

    if (!node) {
      const empty = document.createElement('p');
      empty.textContent = t(
        '点击画布节点或右侧列表项以查看详情。',
        'Select a node to inspect details.',
        'ノードをクリックして詳細を表示します。',
      );
      previewEl.appendChild(empty);
      return;
    }

    const searchItem = searchById[id];
    const titleEl = document.createElement('div');
    titleEl.id = 'tx-graph-selected-title';
    titleEl.style.fontWeight = '680';
    const parts = [searchItem?.kind_label || node.kind];
    if (node.number) parts.push(node.number);
    if (node.title) parts.push(node.title);
    titleEl.textContent = parts.join(' ');
    previewEl.appendChild(titleEl);

    const idEl = document.createElement('div');
    idEl.id = 'tx-graph-selected-id';
    idEl.className = 'tx-backlink-loc';
    idEl.textContent = node.id;
    previewEl.appendChild(idEl);

    const richPreview = window.TEXEL_PREVIEWS?.[id];
    if (richPreview || searchItem?.preview) {
      const p = document.createElement('div');
      p.className = 'tx-backlink-snippet tx-prose';
      if (typeof window.texelRenderPreview === 'function') {
        window.texelRenderPreview(p, richPreview, searchItem?.preview, false);
      } else {
        p.textContent = searchItem?.preview || '';
      }
      previewEl.appendChild(p);
      if (typeof window.texelRenderMath === 'function') {
        void window.texelRenderMath(p);
      }
    }

    const incoming = graph!.edges.filter(
      (e) => e.kind !== 'contains' && e.from !== e.to && (e.to === id || (e.kind === 'related_to' && e.from === id)),
    );
    const outgoing = graph!.edges.filter((e) => e.kind !== 'contains' && e.from !== e.to && e.from === id);
    const relInfo = document.createElement('div');
    relInfo.className = 'tx-backlink-loc';
    relInfo.textContent = t(
      `出边：${outgoing.length} · 反链：${incoming.length}`,
      `Outgoing: ${outgoing.length} · Backlinks: ${incoming.length}`,
      `参照先：${outgoing.length} · バックリンク：${incoming.length}`,
    );
    previewEl.appendChild(relInfo);

    const actions = document.createElement('div');
    actions.className = 'tx-graph-actions';

    const openLink = document.createElement('a');
    openLink.id = 'tx-graph-open';
    openLink.className = 'tx-graph-open-link';
    openLink.href = node.href;
    openLink.textContent = t('打开原段落', 'Open source paragraph', '元の段落を開く');
    actions.appendChild(openLink);

    const focusBtn = document.createElement('button');
    focusBtn.type = 'button';
    focusBtn.id = 'tx-graph-set-focus';
    focusBtn.textContent = t('设为局部中心', 'Center local graph', '局所図の中心にする');
    focusBtn.addEventListener('click', () => {
      modeEl.value = 'local';
      focusEl.value = node.id;
      refresh();
    });
    actions.appendChild(focusBtn);
    previewEl.appendChild(actions);

    listEl.querySelectorAll<HTMLElement>('.tx-graph-node-btn').forEach((b) => {
      b.setAttribute('aria-current', b.dataset.nodeId === id ? 'true' : 'false');
    });
  }

  function refresh(): void {
    const sub = computeSubgraph();
    renderer.setGraph(sub);
    updateLabels(sub);
  }

  document.addEventListener('tx-ui-language', () => {
    for (const opt of Array.from(kindEl.options)) if (opt.value !== 'all') opt.textContent = kindLabel(opt.value);
    for (const opt of Array.from(relEl.options)) if (opt.value !== 'all') opt.textContent = relationLabel(opt.value);
    updateLabels(computeSubgraph());
  });

  function updateLabels(sub: ReturnType<typeof computeSubgraph>): void {
    statusEl.dataset.truncated = sub.truncated ? 'true' : 'false';
    statusEl.dataset.nodeCount = String(sub.nodes.length);
    statusEl.dataset.edgeCount = String(sub.edges.length);
    statusEl.textContent = t(
      `显示 ${sub.nodes.length} 个节点、${sub.edges.length} 条边${sub.truncated ? `（已按 maxLocalNodes=${maxLocal} 截断）` : ''}`,
      `Showing ${sub.nodes.length} nodes, ${sub.edges.length} edges${sub.truncated ? ` (truncated at maxLocalNodes=${maxLocal})` : ''}`,
      `${sub.nodes.length} 件のノード・${sub.edges.length} 本の辺を表示${sub.truncated ? `（上限 ${maxLocal} 件で省略）` : ''}`,
    );

    listEl.textContent = '';
    sub.nodes.forEach((n) => {
      const li = document.createElement('li');
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'tx-graph-node-btn';
      btn.dataset.nodeId = n.id;
      btn.textContent = `${n.number ? `${n.number} ` : ''}${n.title || n.id} [${kindLabel(n.kind)}]`;
      btn.addEventListener('click', () => renderPreview(n.id));

      const link = document.createElement('a');
      link.href = n.href;
      link.textContent = t('跳转', 'Open', '開く');
      link.setAttribute('aria-label', `${t('打开 ', 'Open ', '開く ')}${n.id}`);
      li.append(btn, link);
      listEl.appendChild(li);
    });

    if (selectedId && sub.nodes.some((n) => n.id === selectedId)) {
      renderPreview(selectedId);
    } else if (sub.nodes.length > 0) {
      renderPreview(sub.nodes[0].id);
    } else {
      renderPreview('');
    }
  }

  [modeEl, focusEl, depthEl, kindEl, relEl, partEl, containsEl].forEach((el) => {
    el.addEventListener('change', refresh);
  });
  searchEl.addEventListener('input', refresh);

  document.getElementById('tx-graph-zoom-in')?.addEventListener('click', () => renderer.zoomBy(1.25));
  document.getElementById('tx-graph-zoom-out')?.addEventListener('click', () => renderer.zoomBy(1 / 1.25));
  document.getElementById('tx-graph-fit')?.addEventListener('click', () => renderer.fit());

  const centerEl = document.getElementById('tx-graph-center') as HTMLInputElement | null;
  const repelEl = document.getElementById('tx-graph-repel') as HTMLInputElement | null;
  const linkEl = document.getElementById('tx-graph-link') as HTMLInputElement | null;
  const distEl = document.getElementById('tx-graph-distance') as HTMLInputElement | null;
  const arrowsEl = document.getElementById('tx-graph-arrows') as HTMLInputElement | null;
  const resetEl = document.getElementById('tx-graph-reset') as HTMLButtonElement | null;

  function syncControlOutputs(): void {
    const pairs: [HTMLInputElement | null, string, number][] = [
      [centerEl, 'tx-graph-center-val', 1],
      [repelEl, 'tx-graph-repel-val', 1],
      [linkEl, 'tx-graph-link-val', 1],
      [distEl, 'tx-graph-distance-val', 0],
    ];
    pairs.forEach(([input, outId, digits]) => {
      if (!input) return;
      const out = document.getElementById(outId);
      if (out) out.textContent = Number(input.value).toFixed(digits);
    });
  }

  function applyForces(): void {
    syncControlOutputs();
    renderer.setForces?.({
      center: centerEl ? Number(centerEl.value) : 1.0,
      repel: repelEl ? Number(repelEl.value) : 1.0,
      link: linkEl ? Number(linkEl.value) : 1.0,
      distance: distEl ? Number(distEl.value) : 100,
    });
  }

  [centerEl, repelEl, linkEl, distEl].forEach((el) => el?.addEventListener('input', applyForces));
  arrowsEl?.addEventListener('change', () => renderer.setDisplay?.({ showArrows: !!arrowsEl.checked }));
  resetEl?.addEventListener('click', () => {
    if (centerEl) centerEl.value = '1.0';
    if (repelEl) repelEl.value = '1.0';
    if (linkEl) linkEl.value = '1.0';
    if (distEl) distEl.value = '100';
    if (arrowsEl) arrowsEl.checked = true;
    syncControlOutputs();
    renderer.resetLayout?.();
  });

  syncControlOutputs();
  refresh();
  document.body.dataset.graphReady = 'true';
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', initGraph, { once: true });
} else {
  initGraph();
}
