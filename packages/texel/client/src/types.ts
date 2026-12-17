export interface SearchItem {
  id: string;
  kind: string;
  kind_label?: string;
  number?: string;
  title?: string;
  context?: string;
  href: string;
  text?: string;
  preview?: string;
}

export interface GraphNode {
  id: string;
  kind: string;
  number?: string;
  title?: string;
  href: string;
  part?: string;
}

export interface GraphEdge {
  from: string;
  to: string;
  kind: string;
}

export interface GraphData {
  nodes: GraphNode[];
  edges: GraphEdge[];
  max_local_nodes?: number;
}

export interface GraphRenderer {
  setGraph: (sub: { mode: string; nodes: GraphNode[]; edges: GraphEdge[]; truncated: boolean }) => void;
  select: (id: string) => void;
  zoomBy: (factor: number) => void;
  fit: () => void;
  setForces?: (f: { center: number; repel: number; link: number; distance: number }) => void;
  setDisplay?: (d: { showArrows: boolean }) => void;
  resetLayout?: () => void;
}

declare global {
  interface Window {
    TEXEL_SEARCH?: { items?: SearchItem[] };
    TEXEL_PREVIEWS?: Record<string, string>;
    TEXEL_EXTERNAL?: Record<string, SearchItem>;
    TEXEL_GRAPH?: GraphData;
    katex?: {
      render: (tex: string, el: HTMLElement, opts: Record<string, unknown>) => void;
    };
    MathJax?: {
      startup?: { promise?: Promise<void>; defaultReady?: () => void; typeset?: boolean; ready?: () => void };
      texReset?: () => void;
      typesetPromise?: (els: HTMLElement[]) => Promise<void>;
      _?: Record<string, unknown>;
      [key: string]: unknown;
    };
    texelCreateGraph?: (
      canvas: HTMLElement,
      onSelect: (id: string) => void,
      onOpen: (id: string) => void,
    ) => GraphRenderer;
    texelGraph?: GraphRenderer;
    texelRenderPreview?: (container: HTMLElement, richHtml: string | undefined, fallbackText: string | undefined, stripLinks: boolean) => boolean;
    texelRenderMath?: (container: ParentNode) => Promise<number>;
    texelTheme?: { get: () => 'light' | 'dark'; set: (t: string) => void };
    texelFont?: { get: () => 'sans' | 'serif'; set: (f: string) => void };
  }
}
