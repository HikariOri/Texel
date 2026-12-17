import type { BlockIrV3, RemoteEmbedV3 } from '../types.js';

export function mediaLinks({ provider, id }: RemoteEmbedV3) {
  const key = encodeURIComponent(id);
  switch (provider) {
    case 'sketchfab': {
      const href = 'https://sketchfab.com/models/' + key;
      return { label: 'Sketchfab', href, src: href + '/embed' };
    }
    case 'youtube':
      return {
        label: 'YouTube',
        href: 'https://www.youtube.com/watch?v=' + key,
        src: 'https://www.youtube.com/embed/' + key,
      };
    case 'desmos':
    case 'desmos3d': {
      const is3d = provider === 'desmos3d';
      const href = 'https://www.desmos.com/' + (is3d ? '3d/' : 'calculator/') + key;
      return { label: is3d ? 'Desmos 3D' : 'Desmos', href, src: href + '?embed' };
    }
  }
}

export function framePolicy(blocks: BlockIrV3[]) {
  const origins = new Set<string>();
  function visit(items: BlockIrV3[]) {
    for (const block of items) {
      if (block.kind === 'figure' && block.embed?.kind === 'remote') {
        origins.add(new URL(mediaLinks(block.embed).src).origin);
      } else if (block.kind === 'tabs' || block.kind === 'list') {
        for (const item of block.items) visit(item.blocks);
      } else if ('body' in block) {
        visit(block.body);
      }
    }
  }
  visit(blocks);
  return origins.size ? '; frame-src ' + [...origins].sort().join(' ') : '';
}
