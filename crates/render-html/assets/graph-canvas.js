/* Texel graph renderer. First-party MIT; no external runtime or network access. */
(function () {
  'use strict';
  window.texelCreateGraph = function (host, onSelect, onOpen) {
    var canvas = document.createElement('canvas');
    canvas.style.cssText = 'display:block;width:100%;height:100%;touch-action:none';
    canvas.setAttribute('aria-hidden', 'true'); // The adjacent node list is the keyboard equivalent.
    host.appendChild(canvas);
    var ctx = canvas.getContext('2d');
    var nodes = [], edges = [], clusters = [], byId = new Map(), positions = new Map();
    var width = 1, height = 1, scale = 1, ox = 0, oy = 0, selected = '', hovered = '';
    var frame = 0, colors = {}, pointers = new Map(), gesture = null, mode = 'local';
    function color(name) { return colors[name] || colors['--tx-g-node']; }
    function palette() {
      var css = getComputedStyle(document.documentElement);
      ['--tx-fg', '--tx-g-node', '--tx-g-def', '--tx-g-bib', '--tx-g-proof', '--tx-g-struct',
        '--tx-g-sel', '--tx-g-edge', '--tx-g-edge-label', '--tx-g-dep', '--tx-g-cluster-bg',
        '--tx-g-cluster-border', '--tx-env-concept', '--tx-env-result', '--tx-env-example',
        '--tx-env-algorithm', '--tx-env-exercise', '--tx-env-alert', '--tx-rel-depends',
        '--tx-rel-proves', '--tx-rel-illustrates', '--tx-rel-derives', '--tx-rel-contradicts',
        '--tx-rel-references', '--tx-rel-related'].forEach(function (key) {
        colors[key] = css.getPropertyValue(key).trim();
      });
      requestDraw();
    }
    function requestDraw() {
      if (!frame) frame = requestAnimationFrame(function () { frame = 0; draw(); });
    }
    function screen(n) { return { x: n.x * scale + ox, y: n.y * scale + oy }; }
    function world(p) { return { x: (p.x - ox) / scale, y: (p.y - oy) / scale }; }
    function eventPoint(e) {
      var r = canvas.getBoundingClientRect();
      return { x: e.clientX - r.left, y: e.clientY - r.top };
    }
    function hit(p) {
      var found = null, best = Infinity;
      nodes.forEach(function (n) {
        var s = screen(n), d = Math.hypot(p.x - s.x, p.y - s.y);
        if (d < Math.max(8, 13 * scale) && d < best) { found = n; best = d; }
      });
      return found;
    }
    function nodeColor(n) {
      if (/^(definition|axiom|notation|assumption)$/.test(n.kind)) return color('--tx-env-concept');
      if (/^(theorem|lemma|corollary|proposition|property|identity)$/.test(n.kind)) return color('--tx-env-result');
      if (/^(example|technique)$/.test(n.kind)) return color('--tx-env-example');
      if (/^(conjecture|counterexample)$/.test(n.kind)) return color('--tx-env-alert');
      if (/^(part|chapter|section)$/.test(n.kind)) return color('--tx-g-struct');
      if (n.kind === 'bibliography') return color('--tx-g-bib');
      if (n.kind === 'proof') return color('--tx-g-proof');
      if (n.kind === 'algorithm') return color('--tx-env-algorithm');
      if (n.kind === 'exercise') return color('--tx-env-exercise');
      return color('--tx-g-node');
    }
    function edgeColor(e) {
      var keys = { depends_on: 'depends', proves: 'proves', illustrates: 'illustrates',
        derives_from: 'derives', generalizes: 'derives', specializes: 'derives',
        contradicts: 'contradicts', references: 'references', cites: 'references', related_to: 'related' };
      return color(keys[e.kind] ? '--tx-rel-' + keys[e.kind] : '--tx-g-edge');
    }
    function draw() {
      ctx.clearRect(0, 0, width, height);
      ctx.save();
      ctx.translate(ox, oy); ctx.scale(scale, scale);
      ctx.font = '11px sans-serif';
      clusters.forEach(function (c) {
        ctx.globalAlpha = .65;
        ctx.fillStyle = color('--tx-g-cluster-bg');
        ctx.strokeStyle = color('--tx-g-cluster-border');
        ctx.lineWidth = 1 / scale;
        ctx.fillRect(c.x, c.y, c.w, c.h); ctx.strokeRect(c.x, c.y, c.w, c.h);
        ctx.globalAlpha = 1; ctx.fillStyle = color('--tx-fg');
        ctx.fillText(c.title, c.x + 8, c.y + 15);
      });
      var neighbors = new Set([hovered]);
      if (hovered) edges.forEach(function (e) {
        if (e.from === hovered) neighbors.add(e.to);
        if (e.to === hovered) neighbors.add(e.from);
      });
      edges.forEach(function (e) {
        var a = byId.get(e.from), b = byId.get(e.to);
        ctx.globalAlpha = hovered && e.from !== hovered && e.to !== hovered ? .08 : .75;
        ctx.strokeStyle = ctx.fillStyle = edgeColor(e);
        ctx.lineWidth = e.kind === 'depends_on' ? 2.4 : 1.5;
        ctx.setLineDash(e.kind === 'related_to' ? [6, 4] : e.kind === 'contradicts' ? [2, 4] : []);
        ctx.beginPath();
        if (a === b) {
          ctx.arc(a.x, a.y - 19, 18, .3, Math.PI * 2 + .1);
        } else {
          var dx = b.x - a.x, dy = b.y - a.y, length = Math.max(1, Math.hypot(dx, dy));
          var ux = dx / length, uy = dy / length;
          var bend = e.offset * 16;
          var mx = (a.x + b.x) / 2 - uy * bend, my = (a.y + b.y) / 2 + ux * bend;
          ctx.moveTo(a.x, a.y); ctx.quadraticCurveTo(mx, my, b.x - ux * 14, b.y - uy * 14);
        }
        ctx.stroke(); ctx.setLineDash([]);
        if (a === b && e.kind !== 'related_to') {
          ctx.beginPath(); ctx.moveTo(a.x + 18, a.y - 17);
          ctx.lineTo(a.x + 12, a.y - 23); ctx.lineTo(a.x + 22, a.y - 25);
          ctx.closePath(); ctx.fill();
        }
        if (a !== b && e.kind !== 'related_to' && length > 30) {
          var angle = Math.atan2(b.y - my, b.x - mx);
          var x = b.x - Math.cos(angle) * 15, y = b.y - Math.sin(angle) * 15;
          ctx.beginPath(); ctx.moveTo(x, y);
          ctx.lineTo(x - Math.cos(angle - .45) * 8, y - Math.sin(angle - .45) * 8);
          ctx.lineTo(x - Math.cos(angle + .45) * 8, y - Math.sin(angle + .45) * 8);
          ctx.closePath(); ctx.fill();
        }
        if (scale > .8 && (!hovered || e.from === hovered || e.to === hovered) && a !== b) {
          ctx.fillText(e.kind, mx + 3, my - 3);
        }
      });
      nodes.forEach(function (n) {
        ctx.globalAlpha = hovered && !neighbors.has(n.id) ? .15 : 1;
        ctx.fillStyle = nodeColor(n); ctx.beginPath();
        if (n.kind === 'bibliography') ctx.rect(n.x - 12, n.y - 10, 24, 20);
        else ctx.arc(n.x, n.y, 13, 0, Math.PI * 2);
        ctx.fill();
        if (n.id === selected || n.id === hovered) {
          ctx.strokeStyle = color('--tx-g-sel'); ctx.lineWidth = 3 / scale; ctx.stroke();
        }
        if (scale > .45 || n.id === selected || n.id === hovered) {
          ctx.fillStyle = color('--tx-fg'); ctx.textAlign = 'center';
          var label = n.title || n.id;
          ctx.fillText(label.length > 30 ? label.slice(0, 29) + '…' : label, n.x, n.y + 27);
          ctx.textAlign = 'left';
        }
      });
      ctx.restore();
    }
    function resize() {
      width = Math.max(1, host.clientWidth); height = Math.max(1, host.clientHeight);
      var dpr = Math.min(3, window.devicePixelRatio || 1);
      canvas.width = Math.round(width * dpr); canvas.height = Math.round(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      requestDraw();
    }
    function fit() {
      if (!nodes.length) { scale = 1; ox = width / 2; oy = height / 2; requestDraw(); return; }
      var x1 = Infinity, y1 = Infinity, x2 = -Infinity, y2 = -Infinity;
      nodes.forEach(function (n) {
        x1 = Math.min(x1, n.x - 55); y1 = Math.min(y1, n.y - 35);
        x2 = Math.max(x2, n.x + 55); y2 = Math.max(y2, n.y + 40);
      });
      clusters.forEach(function (b) {
        x1 = Math.min(x1, b.x); y1 = Math.min(y1, b.y);
        x2 = Math.max(x2, b.x + b.w); y2 = Math.max(y2, b.y + b.h);
      });
      scale = Math.max(.02, Math.min(2, (width - 40) / Math.max(1, x2 - x1), (height - 40) / Math.max(1, y2 - y1)));
      ox = width / 2 - (x1 + x2) * scale / 2; oy = height / 2 - (y1 + y2) * scale / 2;
      requestDraw();
    }
    function zoomBy(factor, point) {
      point = point || { x: width / 2, y: height / 2 };
      var before = world(point);
      scale = Math.max(.02, Math.min(8, scale * factor));
      ox = point.x - before.x * scale; oy = point.y - before.y * scale;
      requestDraw();
    }
    function setGraph(sub) {
      hovered = ''; gesture = null; mode = sub.mode;
      nodes = sub.nodes.map(function (n, i) {
        var saved = positions.get(mode + ':' + n.id), angle = i * 2.399963229728653;
        var r = Math.sqrt(i + 1) * 36;
        return Object.assign({}, n, saved || { x: Math.cos(angle) * r, y: Math.sin(angle) * r }, { fixed: !!saved });
      });
      byId = new Map(nodes.map(function (n) { return [n.id, n]; }));
      var pairs = new Map();
      edges = sub.edges.filter(function (e) { return byId.has(e.from) && byId.has(e.to); }).map(function (e) {
        var key = JSON.stringify([e.from, e.to].sort()), index = pairs.get(key) || 0;
        pairs.set(key, index + 1);
        return Object.assign({}, e, { offset: index === 0 ? 0 : (index % 2 ? 1 : -1) * Math.ceil(index / 2) });
      });
      var groups = new Map();
      if (sub.mode === 'global') nodes.forEach(function (n) {
        var key = n.chapter || n.part || n.id;
        if (!groups.has(key)) groups.set(key, groups.size);
      });
      // Fixed initialization and iteration order keep layout reproducible. Cap pair work on large global graphs.
      var steps = nodes.length > 600 ? 45 : 110, stride = Math.max(1, Math.ceil(nodes.length / 600));
      var index = new Map(nodes.map(function (n, i) { return [n.id, i]; }));
      var needsLayout = nodes.some(function (n) { return !n.fixed; });
      for (var step = 0; needsLayout && step < steps; step++) {
        var forces = nodes.map(function (n) {
          var group = groups.get(n.chapter || n.part || n.id) || 0;
          var angle = group * 2 * Math.PI / Math.max(1, groups.size);
          var r = groups.size > 1 ? Math.sqrt(nodes.length) * 55 : 0;
          return { x: ((sub.mode === 'global' ? Math.cos(angle) * r : 0) - n.x) * .008,
            y: ((sub.mode === 'global' ? Math.sin(angle) * r : 0) - n.y) * .008 };
        });
        nodes.forEach(function (a, i) {
          for (var j = (step % stride); j < nodes.length; j += stride) {
            if (i === j) continue;
            var b = nodes[j], dx = a.x - b.x, dy = a.y - b.y;
            var d2 = Math.max(36, dx * dx + dy * dy), force = 1500 * stride / d2;
            forces[i].x += dx * force / Math.sqrt(d2); forces[i].y += dy * force / Math.sqrt(d2);
          }
        });
        edges.forEach(function (e) {
          var i = index.get(e.from), j = index.get(e.to), a = nodes[i], b = nodes[j];
          var dx = b.x - a.x, dy = b.y - a.y, d = Math.max(1, Math.hypot(dx, dy));
          var pull = (d - 100) * .012 / d;
          forces[i].x += dx * pull; forces[i].y += dy * pull;
          forces[j].x -= dx * pull; forces[j].y -= dy * pull;
        });
        nodes.forEach(function (n, i) {
          if (n.fixed) return;
          var f = forces[i], d = Math.max(1, Math.hypot(f.x, f.y) / 12);
          n.x += f.x / d; n.y += f.y / d;
        });
      }
      nodes.forEach(function (n) { positions.set(mode + ':' + n.id, { x: n.x, y: n.y }); });
      updateClusters();
      resize(); fit();
    }
    function updateClusters() {
      clusters = [];
      if (mode === 'global') {
        ['part', 'chapter'].forEach(function (kind) {
          var grouped = new Map();
          nodes.forEach(function (n) {
            var id = n[kind] || (n.kind === kind ? n.id : '');
            if (!id) return;
            if (!grouped.has(id)) grouped.set(id, []);
            grouped.get(id).push(n);
          });
          grouped.forEach(function (members, id) {
            var pad = kind === 'part' ? 75 : 40;
            var x = Infinity, y = Infinity, right = -Infinity, bottom = -Infinity;
            members.forEach(function (n) {
              x = Math.min(x, n.x - pad); y = Math.min(y, n.y - pad);
              right = Math.max(right, n.x + pad); bottom = Math.max(bottom, n.y + pad);
            });
            var source = byId.get(id);
            clusters.push({ id: id, title: source ? source.title || id : id, x: x, y: y, w: right - x, h: bottom - y });
          });
        });
      }
    }
    canvas.addEventListener('wheel', function (e) {
      e.preventDefault(); zoomBy(Math.exp(-Math.max(-200, Math.min(200, e.deltaY)) * .002), eventPoint(e));
    }, { passive: false });
    canvas.addEventListener('pointerdown', function (e) {
      if (e.button !== 0) return;
      var p = eventPoint(e);
      pointers.set(e.pointerId, p); canvas.setPointerCapture(e.pointerId);
      gesture = { start: p, last: p, node: hit(p), moved: false };
      if (pointers.size === 2) {
        var points = Array.from(pointers.values());
        gesture = { pinch: true, distance: Math.hypot(points[0].x - points[1].x, points[0].y - points[1].y),
          center: { x: (points[0].x + points[1].x) / 2, y: (points[0].y + points[1].y) / 2 } };
      }
    });
    canvas.addEventListener('pointermove', function (e) {
      var p = eventPoint(e);
      if (pointers.has(e.pointerId)) pointers.set(e.pointerId, p);
      if (gesture && pointers.has(e.pointerId)) {
        if (gesture.pinch && pointers.size === 2) {
          var points = Array.from(pointers.values());
          var center = { x: (points[0].x + points[1].x) / 2, y: (points[0].y + points[1].y) / 2 };
          var distance = Math.hypot(points[0].x - points[1].x, points[0].y - points[1].y);
          zoomBy(distance / Math.max(1, gesture.distance), gesture.center);
          ox += center.x - gesture.center.x; oy += center.y - gesture.center.y;
          gesture.distance = distance; gesture.center = center;
        } else if (!gesture.pinch) {
          if (Math.hypot(p.x - gesture.start.x, p.y - gesture.start.y) > 4) gesture.moved = true;
          if (gesture.moved) {
            var dx = p.x - gesture.last.x, dy = p.y - gesture.last.y;
            if (gesture.node) {
              gesture.node.x += dx / scale; gesture.node.y += dy / scale;
              positions.set(mode + ':' + gesture.node.id, { x: gesture.node.x, y: gesture.node.y });
              updateClusters();
            } else { ox += dx; oy += dy; }
          }
          gesture.last = p;
        }
        requestDraw();
      } else {
        var n = hit(p), id = n ? n.id : '';
        if (id !== hovered) { hovered = id; canvas.style.cursor = id ? 'grab' : 'default'; requestDraw(); }
      }
    });
    function release(e) {
      if (!pointers.has(e.pointerId)) return;
      if (e.type === 'pointerup' && gesture && !gesture.pinch && !gesture.moved && gesture.node) {
        selected = gesture.node.id; onSelect(selected);
      }
      pointers.delete(e.pointerId); gesture = null; requestDraw();
    }
    ['pointerup', 'pointercancel', 'lostpointercapture'].forEach(function (type) { canvas.addEventListener(type, release); });
    canvas.addEventListener('pointerleave', function () { hovered = ''; requestDraw(); });
    canvas.addEventListener('dblclick', function (e) { var n = hit(eventPoint(e)); if (n) onOpen(n.id); });
    new ResizeObserver(resize).observe(host);
    document.addEventListener('tx-theme-change', palette);
    palette(); resize();
    return {
      setGraph: setGraph, fit: fit, zoomBy: zoomBy,
      select: function (id) { selected = id; requestDraw(); },
      snapshot: function () {
        return { zoom: scale, hovered: hovered, selected: selected, color: color('--tx-g-node'),
          clusters: clusters.map(function (c) { return c.id; }),
          nodes: nodes.map(function (n) { return Object.assign({ id: n.id }, screen(n)); }),
          edges: edges.map(function (e) { return { from: e.from, to: e.to, kind: e.kind }; }) };
      }
    };
  };
})();
