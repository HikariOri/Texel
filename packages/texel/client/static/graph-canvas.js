/* Texel graph renderer. First-party MIT; no external runtime or network access. */
(function () {
  'use strict';
  var DEFAULT_FORCES = { center: 1.0, repel: 1.0, link: 1.0, distance: 100 };
  var BH_THETA2 = 0.64; // theta = 0.8
  var QUAD_MAX_DEPTH = 16;

  function clamp(v, lo, hi, fallback) {
    var n = Number(v);
    if (!Number.isFinite(n)) return fallback;
    return Math.max(lo, Math.min(hi, n));
  }

  function buildQuadtree(nodes) {
    if (!nodes.length) return null;
    var minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    for (var i = 0; i < nodes.length; i++) {
      var n = nodes[i];
      if (n.x < minX) minX = n.x;
      if (n.x > maxX) maxX = n.x;
      if (n.y < minY) minY = n.y;
      if (n.y > maxY) maxY = n.y;
    }
    var half = Math.max(1, (maxX - minX) / 2, (maxY - minY) / 2) + 1;
    var root = { cx: (minX + maxX) / 2, cy: (minY + maxY) / 2, half: half, mass: 0, sx: 0, sy: 0, node: null, children: null };
    for (var k = 0; k < nodes.length; k++) insertQuad(root, nodes[k], 0);
    return root;
  }

  function childIndex(cell, x, y) {
    return (x >= cell.cx ? 1 : 0) + (y >= cell.cy ? 2 : 0);
  }

  function ensureChild(cell, idx) {
    if (!cell.children) cell.children = [null, null, null, null];
    var child = cell.children[idx];
    if (!child) {
      var h = cell.half / 2;
      child = {
        cx: cell.cx + (idx & 1 ? h : -h),
        cy: cell.cy + (idx & 2 ? h : -h),
        half: h, mass: 0, sx: 0, sy: 0, node: null, children: null
      };
      cell.children[idx] = child;
    }
    return child;
  }

  function insertQuad(cell, node, depth) {
    cell.mass += 1;
    cell.sx += node.x;
    cell.sy += node.y;
    if (cell.mass === 1) {
      cell.node = node;
      return;
    }
    if (depth >= QUAD_MAX_DEPTH || cell.half < 0.5) {
      cell.node = null;
      return;
    }
    if (cell.node) {
      var prev = cell.node;
      cell.node = null;
      insertQuad(ensureChild(cell, childIndex(cell, prev.x, prev.y)), prev, depth + 1);
    }
    insertQuad(ensureChild(cell, childIndex(cell, node.x, node.y)), node, depth + 1);
  }

  function accumulateRepulsion(cell, target, repelStrength, out) {
    if (!cell || cell.mass === 0) return;
    if (cell.node === target && cell.mass === 1) return;
    var qx = cell.sx / cell.mass, qy = cell.sy / cell.mass;
    var dx = target.x - qx, dy = target.y - qy;
    var d2 = dx * dx + dy * dy;
    var w = cell.half * 2;
    if (!cell.children || (w * w < BH_THETA2 * d2)) {
      if (d2 < 36) {
        if (d2 < 1e-6) { dx = 0.5; dy = -0.5; d2 = 36; }
        else d2 = 36;
      }
      var inv = 1 / Math.sqrt(d2);
      var f = (repelStrength * cell.mass) / d2;
      out.x += dx * inv * f;
      out.y += dy * inv * f;
      return;
    }
    for (var i = 0; i < 4; i++) {
      if (cell.children[i]) accumulateRepulsion(cell.children[i], target, repelStrength, out);
    }
  }

  window.texelCreateGraph = function (host, onSelect, onOpen) {
    var canvas = document.createElement('canvas');
    canvas.style.cssText = 'display:block;width:100%;height:100%;touch-action:none';
    canvas.setAttribute('aria-hidden', 'true'); // The adjacent node list is the keyboard equivalent.
    host.appendChild(canvas);
    var ctx = canvas.getContext('2d');
    var nodes = [], edges = [], clusters = [], byId = new Map(), positions = new Map();
    var nodeIndex = new Map(), groups = new Map(), lastSub = null;
    var width = 1, height = 1, scale = 1, ox = 0, oy = 0, selected = '', hovered = '';
    var frame = 0, colors = {}, pointers = new Map(), gesture = null, mode = 'local';
    var labelFont = 'sans-serif';
    var forces = Object.assign({}, DEFAULT_FORCES);
    var showArrows = true;
    var alpha = 0, simulating = false;
    var ALPHA_MIN = 0.008, ALPHA_DECAY = 0.935;

    function color(name) { return colors[name] || colors['--tx-g-node']; }
    function palette() {
      var css = getComputedStyle(document.documentElement);
      labelFont = css.getPropertyValue('--tx-graph-font').trim() || 'sans-serif';
      ['--tx-fg', '--tx-graph-bg', '--tx-g-node', '--tx-g-def', '--tx-g-bib', '--tx-g-proof', '--tx-g-struct',
        '--tx-g-sel', '--tx-g-edge', '--tx-g-edge-label', '--tx-g-dep', '--tx-g-cluster-bg',
        '--tx-g-cluster-border', '--tx-env-concept', '--tx-env-result', '--tx-env-example',
        '--tx-env-algorithm', '--tx-env-exercise', '--tx-env-alert', '--tx-rel-depends',
        '--tx-rel-proves', '--tx-rel-illustrates', '--tx-rel-derives', '--tx-rel-contradicts',
        '--tx-rel-references', '--tx-rel-related'].forEach(function (key) {
        colors[key] = css.getPropertyValue(key).trim();
      });
      requestDraw();
    }

    function tick() {
      frame = 0;
      if (simulating) {
        stepLivePhysics();
      }
      draw();
      if (simulating) {
        frame = requestAnimationFrame(tick);
      }
    }

    function requestDraw() {
      if (!frame) frame = requestAnimationFrame(tick);
    }

    function heat(targetAlpha) {
      if (!nodes.length) return;
      alpha = Math.max(alpha, targetAlpha);
      simulating = true;
      requestDraw();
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
        var limit = Math.max(9, (n.r || 12) * scale + 3);
        if (d < limit && d < best) { found = n; best = d; }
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

    function computeForces() {
      var tree = buildQuadtree(nodes);
      var repelStrength = 1500 * forces.repel;
      var centerStrength = 0.008 * forces.center;
      var linkStrength = 0.012 * forces.link;
      var linkDist = forces.distance;
      var groupRadius = groups.size > 1 ? Math.sqrt(nodes.length) * 55 : 0;
      var groupCount = Math.max(1, groups.size);
      var out = new Array(nodes.length);

      for (var i = 0; i < nodes.length; i++) {
        var n = nodes[i];
        var gx = 0, gy = 0;
        if (mode === 'global') {
          var group = groups.get(n.chapter || n.part || n.id) || 0;
          var angle = group * 2 * Math.PI / groupCount;
          gx = Math.cos(angle) * groupRadius;
          gy = Math.sin(angle) * groupRadius;
        }
        var f = { x: (gx - n.x) * centerStrength, y: (gy - n.y) * centerStrength };
        accumulateRepulsion(tree, n, repelStrength, f);
        out[i] = f;
      }

      for (var k = 0; k < edges.length; k++) {
        var e = edges[k];
        var ia = nodeIndex.get(e.from), ib = nodeIndex.get(e.to);
        if (ia === undefined || ib === undefined || ia === ib) continue;
        var a = nodes[ia], b = nodes[ib];
        var dx = b.x - a.x, dy = b.y - a.y, d = Math.max(1, Math.hypot(dx, dy));
        var pull = (d - linkDist) * linkStrength / d;
        out[ia].x += dx * pull; out[ia].y += dy * pull;
        out[ib].x -= dx * pull; out[ib].y -= dy * pull;
      }
      return out;
    }

    function stepLivePhysics() {
      var draggingNode = gesture && !gesture.pinch && gesture.moved && gesture.node ? gesture.node : null;
      var fList = computeForces();
      var maxMove = 0;
      var stepScale = Math.min(1.4, 0.35 + alpha * 1.4);
      for (var i = 0; i < nodes.length; i++) {
        var n = nodes[i];
        if (n.pinned || n.userFixed) {
          n.vx = 0; n.vy = 0;
          continue;
        }
        var f = fList[i];
        var mag = Math.hypot(f.x, f.y);
        var cap = mag > 16 ? 16 / mag : 1;
        n.vx = (n.vx + f.x * cap * stepScale) * 0.7;
        n.vy = (n.vy + f.y * cap * stepScale) * 0.7;
        var speed = Math.hypot(n.vx, n.vy);
        if (speed > 18) {
          n.vx = n.vx * 18 / speed;
          n.vy = n.vy * 18 / speed;
          speed = 18;
        }
        n.x += n.vx;
        n.y += n.vy;
        if (speed > maxMove) maxMove = speed;
        positions.set(mode + ':' + n.id, { x: n.x, y: n.y, userFixed: false });
      }
      if (mode === 'global') updateClusters();
      if (draggingNode) {
        alpha = Math.max(alpha, 0.32);
      } else {
        alpha *= ALPHA_DECAY;
        if (alpha < ALPHA_MIN || (alpha < 0.04 && maxMove < 0.08)) {
          alpha = 0;
          simulating = false;
          for (var j = 0; j < nodes.length; j++) { nodes[j].vx = 0; nodes[j].vy = 0; }
        }
      }
    }

    function draw() {
      ctx.clearRect(0, 0, width, height);
      ctx.save();
      ctx.translate(ox, oy); ctx.scale(scale, scale);
      ctx.font = '11px ' + labelFont;
      var pad = 90 / Math.max(0.02, scale);
      var vx1 = -ox / scale - pad, vy1 = -oy / scale - pad;
      var vx2 = (width - ox) / scale + pad, vy2 = (height - oy) / scale + pad;

      clusters.forEach(function (c) {
        if (c.x + c.w < vx1 || c.x > vx2 || c.y + c.h < vy1 || c.y > vy2) return;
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
        if (!a || !b) return;
        if (Math.max(a.x, b.x) < vx1 || Math.min(a.x, b.x) > vx2 ||
            Math.max(a.y, b.y) < vy1 || Math.min(a.y, b.y) > vy2) return;
        var highlighted = !hovered || e.from === hovered || e.to === hovered;
        ctx.globalAlpha = highlighted ? (hovered ? .9 : .45) : .08;
        ctx.strokeStyle = ctx.fillStyle = edgeColor(e);
        ctx.lineWidth = (e.kind === 'depends_on' ? 2.4 : 1.5) * (hovered && highlighted ? 1.15 : 1);
        ctx.setLineDash(e.kind === 'related_to' ? [6, 4] : e.kind === 'contradicts' ? [2, 4] : []);
        ctx.beginPath();
        var length = 0, mx = a.x, my = a.y, targetR = (b.r || 12) + 2;
        if (a === b) {
          ctx.arc(a.x, a.y - (a.r || 12) - 6, 16, .3, Math.PI * 2 + .1);
        } else {
          var dx = b.x - a.x, dy = b.y - a.y;
          length = Math.max(1, Math.hypot(dx, dy));
          var ux = dx / length, uy = dy / length;
          var bend = e.offset * 16;
          mx = (a.x + b.x) / 2 - uy * bend; my = (a.y + b.y) / 2 + ux * bend;
          ctx.moveTo(a.x, a.y); ctx.quadraticCurveTo(mx, my, b.x - ux * targetR, b.y - uy * targetR);
        }
        ctx.stroke(); ctx.setLineDash([]);
        if (showArrows) {
          if (a === b && e.kind !== 'related_to') {
            ctx.beginPath(); ctx.moveTo(a.x + 16, a.y - (a.r || 12) - 4);
            ctx.lineTo(a.x + 10, a.y - (a.r || 12) - 10); ctx.lineTo(a.x + 20, a.y - (a.r || 12) - 12);
            ctx.closePath(); ctx.fill();
          }
          if (a !== b && e.kind !== 'related_to' && length > targetR + 14) {
            var angle = Math.atan2(b.y - my, b.x - mx);
            var x = b.x - Math.cos(angle) * (targetR + 1), y = b.y - Math.sin(angle) * (targetR + 1);
            ctx.beginPath(); ctx.moveTo(x, y);
            ctx.lineTo(x - Math.cos(angle - .45) * 8, y - Math.sin(angle - .45) * 8);
            ctx.lineTo(x - Math.cos(angle + .45) * 8, y - Math.sin(angle + .45) * 8);
            ctx.closePath(); ctx.fill();
          }
        }
        var showEdgeLabel = scale > .85 && highlighted && a !== b && (hovered || selected === e.from || selected === e.to || edges.length <= 18);
        if (showEdgeLabel) {
          ctx.save();
          ctx.lineWidth = 3 / scale;
          ctx.strokeStyle = color('--tx-graph-bg') || '#ffffff';
          ctx.fillStyle = color('--tx-g-edge-label');
          ctx.strokeText(e.kind, mx + 3, my - 3);
          ctx.fillText(e.kind, mx + 3, my - 3);
          ctx.restore();
        }
      });

      nodes.forEach(function (n) {
        if (n.x < vx1 || n.x > vx2 || n.y < vy1 || n.y > vy2) return;
        var r = n.r || 12;
        var alphaNode = hovered && !neighbors.has(n.id) ? .15 : 1;
        ctx.globalAlpha = alphaNode;
        if (n.id === selected || n.id === hovered) {
          ctx.save();
          ctx.globalAlpha = .25 * alphaNode;
          ctx.fillStyle = color('--tx-g-sel');
          ctx.beginPath();
          if (n.kind === 'bibliography') ctx.rect(n.x - r - 4, n.y - r * .82 - 4, (r + 4) * 2, (r * .82 + 4) * 2);
          else ctx.arc(n.x, n.y, r + 5, 0, Math.PI * 2);
          ctx.fill();
          ctx.restore();
          ctx.globalAlpha = alphaNode;
        }
        ctx.fillStyle = nodeColor(n); ctx.beginPath();
        if (n.kind === 'bibliography') ctx.rect(n.x - r, n.y - r * .82, r * 2, r * 1.64);
        else ctx.arc(n.x, n.y, r, 0, Math.PI * 2);
        ctx.fill();
        if (n.id === selected || n.id === hovered) {
          ctx.strokeStyle = color('--tx-g-sel'); ctx.lineWidth = 2.5 / scale; ctx.stroke();
        }
        var showLabel = scale > .45 || n.id === selected || n.id === hovered || (scale > .25 && n.degree >= 12);
        if (showLabel) {
          ctx.textAlign = 'center';
          var label = n.title || n.id;
          var shortLabel = label.length > 30 ? label.slice(0, 29) + '…' : label;
          ctx.save();
          ctx.lineWidth = 3.5 / scale;
          ctx.strokeStyle = color('--tx-graph-bg') || '#ffffff';
          ctx.fillStyle = color('--tx-fg');
          ctx.strokeText(shortLabel, n.x, n.y + r + 14);
          ctx.fillText(shortLabel, n.x, n.y + r + 14);
          ctx.restore();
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
      lastSub = sub;
      hovered = ''; gesture = null; mode = sub.mode;
      alpha = 0; simulating = false;
      var deg = new Map();
      sub.edges.forEach(function (e) {
        if (e.from === e.to) return;
        deg.set(e.from, (deg.get(e.from) || 0) + 1);
        deg.set(e.to, (deg.get(e.to) || 0) + 1);
      });
      nodes = sub.nodes.map(function (n, i) {
        var saved = positions.get(mode + ':' + n.id), angle = i * 2.399963229728653;
        var rSpiral = Math.sqrt(i + 1) * 36;
        var d = deg.get(n.id) || 0;
        var radius = 9 + Math.min(9, Math.sqrt(d) * 2.2);
        return Object.assign(
          {}, n,
          saved ? { x: saved.x, y: saved.y } : { x: Math.cos(angle) * rSpiral, y: Math.sin(angle) * rSpiral },
          { vx: 0, vy: 0, fixed: !!saved, userFixed: !!(saved && saved.userFixed), pinned: false, degree: d, r: radius }
        );
      });
      byId = new Map(nodes.map(function (n) { return [n.id, n]; }));
      nodeIndex = new Map(nodes.map(function (n, i) { return [n.id, i]; }));
      var pairs = new Map();
      edges = sub.edges.filter(function (e) { return byId.has(e.from) && byId.has(e.to); }).map(function (e) {
        var key = JSON.stringify([e.from, e.to].sort()), index = pairs.get(key) || 0;
        pairs.set(key, index + 1);
        return Object.assign({}, e, { offset: index === 0 ? 0 : (index % 2 ? 1 : -1) * Math.ceil(index / 2) });
      });
      groups = new Map();
      if (sub.mode === 'global') nodes.forEach(function (n) {
        var key = n.chapter || n.part || n.id;
        if (!groups.has(key)) groups.set(key, groups.size);
      });

      // Fixed initialization and deterministic Barnes-Hut iteration order keep layout reproducible.
      var steps = nodes.length > 600 ? 75 : 110;
      var needsLayout = nodes.some(function (n) { return !n.fixed; });
      for (var step = 0; needsLayout && step < steps; step++) {
        var fList = computeForces();
        for (var i = 0; i < nodes.length; i++) {
          var n = nodes[i];
          if (n.fixed) continue;
          var f = fList[i], d = Math.max(1, Math.hypot(f.x, f.y) / 12);
          n.x += f.x / d; n.y += f.y / d;
        }
      }
      nodes.forEach(function (n) { positions.set(mode + ':' + n.id, { x: n.x, y: n.y, userFixed: !!n.userFixed }); });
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
    function setForces(partial) {
      if (!partial || typeof partial !== 'object') return;
      if ('center' in partial) forces.center = clamp(partial.center, 0.1, 2.5, forces.center);
      if ('repel' in partial) forces.repel = clamp(partial.repel, 0.2, 3.0, forces.repel);
      if ('link' in partial) forces.link = clamp(partial.link, 0.2, 3.0, forces.link);
      if ('distance' in partial) forces.distance = clamp(partial.distance, 40, 240, forces.distance);
      nodes.forEach(function (n) { n.userFixed = false; n.fixed = false; });
      heat(0.7);
    }
    function setDisplay(partial) {
      if (!partial || typeof partial !== 'object') return;
      if ('showArrows' in partial) showArrows = !!partial.showArrows;
      requestDraw();
    }
    function resetLayout() {
      forces = Object.assign({}, DEFAULT_FORCES);
      showArrows = true;
      alpha = 0; simulating = false;
      var prefix = mode + ':';
      Array.from(positions.keys()).forEach(function (k) {
        if (k.indexOf(prefix) === 0) positions.delete(k);
      });
      if (lastSub) setGraph(lastSub);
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
            canvas.style.cursor = 'grabbing';
            if (gesture.node) {
              gesture.node.pinned = true;
              gesture.node.vx = 0; gesture.node.vy = 0;
              gesture.node.x += dx / scale; gesture.node.y += dy / scale;
              positions.set(mode + ':' + gesture.node.id, { x: gesture.node.x, y: gesture.node.y, userFixed: true });
              updateClusters();
              heat(0.4);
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
      if (gesture && !gesture.pinch && gesture.node) {
        gesture.node.pinned = false;
        if (gesture.moved) {
          gesture.node.userFixed = true;
          gesture.node.vx = 0; gesture.node.vy = 0;
          positions.set(mode + ':' + gesture.node.id, { x: gesture.node.x, y: gesture.node.y, userFixed: true });
        } else if (e.type === 'pointerup') {
          selected = gesture.node.id; onSelect(selected);
        }
      }
      pointers.delete(e.pointerId); gesture = null;
      canvas.style.cursor = hovered ? 'grab' : 'default';
      requestDraw();
    }
    ['pointerup', 'pointercancel', 'lostpointercapture'].forEach(function (type) { canvas.addEventListener(type, release); });
    canvas.addEventListener('pointerleave', function () {
      hovered = '';
      if (!pointers.size) canvas.style.cursor = 'default';
      requestDraw();
    });
    canvas.addEventListener('dblclick', function (e) { var n = hit(eventPoint(e)); if (n) onOpen(n.id); });
    new ResizeObserver(resize).observe(host);
    document.addEventListener('tx-theme-change', palette);
    palette(); resize();
    return {
      setGraph: setGraph, fit: fit, zoomBy: zoomBy,
      setForces: setForces,
      getForces: function () { return Object.assign({}, forces); },
      setDisplay: setDisplay,
      resetLayout: resetLayout,
      select: function (id) { selected = id; requestDraw(); },
      snapshot: function () {
        return { zoom: scale, hovered: hovered, selected: selected, color: color('--tx-g-node'),
          simulating: simulating, alpha: alpha, showArrows: showArrows, forces: Object.assign({}, forces),
          clusters: clusters.map(function (c) { return c.id; }),
          nodes: nodes.map(function (n) { return Object.assign({ id: n.id, r: n.r }, screen(n)); }),
          edges: edges.map(function (e) { return { from: e.from, to: e.to, kind: e.kind }; }) };
      }
    };
  };
})();
