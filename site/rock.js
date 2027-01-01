// Rock faces: cubes of the stones that the generator's crags.rs breaks steep hills into. Nobody should ever see a stone appear. The same stones are drawn at every distance:
// at the furthest they come up out of the hill as one walks (`SINK`); where narrow cubes take the place of a wide one, one dissolves into the other; and the narrowest cubes have only the small stones that faces are
// built of, each drawn over the wider one as soon as it has come, and those grow out by `ROCKV` in look.js, well within the cubes that have them. The boxes for hands and feet are asked for apart, and only close by.
const Rocks = (() => {
  const SIDE = l => 16 * 4 ** l, TOP = 2, FAR = 420, SPLIT = [0, 34, 115], EARLY = [14, 48], NEEDED = [5, 60, 260], WANTED = [14, 60, 260], FADE = .9, NEVER = 1e6, CLOSE = 60, NONE = [], OVER = [2, 16, 9]; // how near a cube of each level is cut in sixty-four; how near its parts are asked for before it is known what there is in it, and within what distance one is missed while it is not there, and comes before all others, by whoever has just arrived: closer than `EARLY` the narrower stand in for the widest; how long one takes to dissolve into the other; how near a cube does not wait for the rest; and how far a stone may reach out of the part of a cube that its middle is in
  const tiles = new Map(), spans = new Map(), surveying = every(.2), handling = every(.03); let busy = 0, asking = 0, want = [], handing = null, arriving = true, gap = 0;
  const fresh = [], SOME = 7 * 350; // cubes still to be handed to the graphics card, one to a frame; and how many boxes the climber's world takes in one go
  const off = (a, s, v) => max(a * s - v, 0, v - (a + 1) * s), far = (l, x, y, z) => { const s = SIDE(l); return hypot(off(x, s, me.x), off(y, s, me.y + 1), off(z, s, me.z)); };
  const idOf = (l, x, y, z) => l + ':' + x + ':' + y + ':' + z, splits = t => t.l > 0 && t.some.length && t.d < SPLIT[t.l] * (t.l > 1 ? Q.land : 1) * (t.cut ? 1.15 : 1), // with some slack once cut, or someone pacing about would have it made again and again
    due = t => t.l > 0 && t.some.length && t.d < SPLIT[t.l] * (t.l > 1 ? Q.land : 1) * 1.18, // what it is cut into is fetched somewhat before it is needed
    part = (t, q) => [t.l - 1, t.x * 4 + (q & 3), t.y * 4 + (q >> 2 & 3), t.z * 4 + (q >> 4)];
  function survey(now) {
    arriving = now || Veil.isDown; want = []; gap = Infinity; const seen = new Set(), up = new Set(), s = SIDE(TOP), n = ceil(FAR / s), cx = floor(me.x / s), cz = floor(me.z / s);
    /** What is close of a cube that is not here yet to say what there is in it: asked for all the same, or whoever arrives would wait for one after the other. */
    const ahead = (t, span) => { if (arriving && t.l) for (let q = 0; q < 64; q++) { const c = part(t, q), s = SIDE(t.l - 1); if (c[2] * s < span[1] && (c[2] + 1) * s > span[0] && far(...c) < EARLY[t.l - 1]) visit(...c, span); } };
    const visit = (l, x, y, z, span) => { const d = far(l, x, y, z), k = idOf(l, x, y, z), t = tiles.get(k); seen.add(k); if (!t || !t.got || t.busy && t.o) { if (d < NEEDED[l]) gap = min(gap, l === TOP ? max(d, EARLY[1]) : d); } if (!t) { want.push({ k, l, x, y, z, d, p: arriving ? (d < WANTED[l] ? 0 : 50) + max(d, l === TOP ? EARLY[1] : 0) / 100 : d / SIDE(l) - l * .25 - (!l && d < 12 ? 9 : 0) }); ahead({ l, x, y, z }, span); return; } t.d = d; if (!t.got) ahead(t, span); t.cut = splits(t); if (due(t)) for (const q of t.some) { const c = part(t, q); if (t.l > 1 || far(...c) < SPLIT[1] * 1.18) visit(...c, span); } };
    const ready = t => t && !t.busy, show = t => { if (t.l === 1) { up.add(t); if (splits(t)) for (const q of t.some) { const c = tiles.get(idOf(...part(t, q))); if (ready(c)) up.add(c); } return; } if (splits(t)) { const k = t.some.map(q => tiles.get(idOf(...part(t, q)))); if (k.every(ready)) { k.forEach(show); return; } t.gone = t.some.filter((q, i) => ready(k[i]) && k[i].d < CLOSE); t.gone.forEach(q => show(tiles.get(idOf(...part(t, q))))); } up.add(t); };
    for (const t of tiles.values()) t.gone = NONE;
    /** What there is already of a widest cube that has still to come. */
    const nearOnes = (x, y, z) => { for (let q = 0; arriving && q < 64; q++) { const c = tiles.get(idOf(...part({ l: TOP, x, y, z }, q))); if (ready(c)) show(c); } };
    for (let i = -n; i <= n; i++) for (let j = -n; j <= n; j++) { const x = cx + i, z = cz + j; if (hypot(off(x, s, me.x), off(z, s, me.z)) > FAR) continue; const k = x + ':' + z, span = spans.get(k); if (!span) { gap = min(gap, max(EARLY[1], hypot(off(x, s, me.x), off(z, s, me.z)))); if (arriving) { const guess = [me.y - EARLY[1], me.y + EARLY[1]]; for (let y = floor(guess[0] / s); y * s < guess[1]; y++) { ahead({ l: TOP, x, y, z }, guess); nearOnes(x, y, z); } } if (span === undefined) { spans.set(k, null); asking++; hereabouts(Gen.wish({ op: 'rocky', args: [x, z, s], rank: arriving ? hypot(off(x, s, me.x), off(z, s, me.z)) / 100 : 0, home: x + ':' + z, ofLand: true })).then(r => { asking--; spans.set(k, r.span); surveying.now(); }); } continue; }
      if (span[0] < span[1]) for (let y = floor(span[0] / s); y * s < span[1]; y++) { visit(TOP, x, y, z, span); const t = tiles.get(idOf(TOP, x, y, z)); if (ready(t)) show(t); else nearOnes(x, y, z); } }
    if (spans.size > 200) for (const k of spans.keys()) { const [x, z] = k.split(':'); if (hypot(off(+x, s, me.x), off(+z, s, me.z)) > FAR * 2) spans.delete(k); }
    want.sort((a, b) => a.p - b.p); for (const [k, t] of tiles) { if (t.o && !t.busy) { seem(t, up.has(t), now); if (up.has(t)) leaveOut(t); } if (!seen.has(k) && !t.busy && !t.o?.visible) { fell(t); tiles.delete(k); } }
  }
  /** Shows a cube or puts it away at once. What is put away leaves the scene, which has to look at all that is in it several times a frame. */
  const show = (t, on) => { if (t.o.visible === on) return; t.o.visible = on; if (on) scene.add(t.o); else t.o.removeFromParent(); };
  /** Leaves out of a wide cube the parts that narrower ones stand in for. Nobody close to a face should wait until all the rest of it has come. */
  function leaveOut(t) { const now = t.gone.join(); if (t.l < 2 || t.cutBy === now) return; t.cutBy = now; const g = t.o.geometry; g.clearGroups(); t.o.material = now ? [M.rock] : M.rock; if (!now) return; let at = 0; for (const q of [...t.gone, 64]) { if (t.from[q] > at) g.addGroup(at, t.from[q] - at, 0); at = t.from[q + 1]; } }
  /** When a cube began to come up out of the hill, to dissolve in, and to dissolve away: by the shader's clock. */
  const when = (t, rise, come, go) => { const a = t.o.geometry.attributes.aBorn; a.array.set([rise, come, go]); a.needsUpdate = true; };
  /** The same without anyone noticing: a cube that nothing stood for rises, and the rest dissolve one into another. */
  function seem(t, on, now) {
    const at = U.uTime.value, arriving = now || t.d > Veil.far * .8; /* and nobody sees it */ if (on) { if (t.leaves) { t.leaves = 0; when(t, -NEVER, -NEVER, NEVER); } else if (!t.o.visible) { const isNew = t.l === TOP && !t.was; when(t, isNew && !arriving ? at : -NEVER, isNew || arriving ? -NEVER : at, NEVER); show(t, true); } t.was = true; return; }
    if (!t.o.visible) return; if (arriving) { t.leaves = 0; show(t, false); } else if (!t.leaves) { t.leaves = time + FADE + .1; when(t, -NEVER, -NEVER, at); } else if (time > t.leaves) { t.leaves = 0; show(t, false); }
  }
  const soften = (t, all) => { while (t.boxes) { ground.take(t.boxes.pop() || []); if (!t.boxes.length) t.boxes = null; if (!all) return; } };
  const harden = (t, all) => { t.boxes ||= []; do { const i = t.boxes.length * SOME; if (i >= t.solid.length) return; t.boxes.push(ground.addBoxes(t.solid.subarray(i, i + SOME))); } while (all); }, isHard = t => t.boxes && t.boxes.length * SOME >= t.solid.length;
  /** Has a new cube drawn once as a single triangle, which is enough to send all of it to the graphics card; then it may take its place. */
  function hand() { if (handing) { const t = handing; handing = null; if (t.o) { t.o.geometry.setDrawRange(0, Infinity); t.o.frustumCulled = true; show(t, false); t.busy = false; surveying.now(); } } const t = fresh.shift(); if (t?.o) { handing = t; t.o.geometry.setDrawRange(0, 3); t.o.frustumCulled = false; show(t, true); } }
  function fell(t) { soften(t, true); if (t.o) { drop(t.o); t.o = null; } }
  async function load({ k, l, x, y, z, d, p }) {
    const t = { l, x, y, z, d, busy: true, got: false, some: [], gone: NONE, from: null, o: null, solid: null, asked: false, boxes: null, leaves: 0, was: false }, s = SIDE(l); tiles.set(k, t); t.asked = !l && d < 24; busy++; const r = await hereabouts(Gen.wish({ op: 'rock', args: [x, y, z, s, t.asked], rank: p, home: homeOf(x * s, z * s), ofLand: true })); busy--; t.got = true; if (t.asked) t.solid = r.solid; if (!r.idx.length) { t.busy = false; surveying.now(); return; }
    const g = landGeom(r, 4, 'aE', 'aP', 'aQ', 'aS'); for (const k of ['normal', 'aG']) (g.attributes[k].data || g.attributes[k]).onUpload(function () { this.array = null; }); // the graphics card has them now; places and triangles are kept, for `along`
    const m = t.o = new THREE.Mesh(g, M.rock); g.setAttribute('aBorn', new THREE.InstancedBufferAttribute(new Float32Array([-NEVER, -NEVER, NEVER]), 3)); m.castShadow = m.receiveShadow = true; m.customDepthMaterial = M.rockShadow; castsIn(m, ...[[0, 1], [0, 1, 2], [1, 2]][l]); m.visible = false; still(put(m, x * s, 0, z * s)); m.removeFromParent(); t.some = r.some; t.from = r.from; fresh.push(t);
  }
  /** Asks for the boxes of a narrow cube that came without them. */
  async function firm(t) { t.asked = true; busy++; const r = await hereabouts(Gen.ask('body', t.x, t.y, t.z)); busy--; t.solid = r.solid; }
  return {
    /** Asks for what is wanted: all hands to what is close, half the workers at most to what is further off, since they want the processor as much as the page does. */
    stream(now) { hand(); if (now) while (fresh.length) hand(); if (now) surveying.now(); if (surveying()) survey(now); while (want.length && busy < (now ? Gen.size() * 3 : Veil.isDown ? Gen.size() : want[0].d < 9 ? Gen.size() + 1 : max(1, Gen.size() >> 1))) load(want.shift()); },
    /** Hands the closest tiles to the climber's world, a few hundred boxes at a time, and takes back those left behind. */
    settle(now) { if (now) handling.now(); if (!handling()) return; for (const t of tiles.values()) { if (t.l) continue; const d = far(0, t.x, t.y, t.z); if (!t.asked && t.got && d < 24) firm(t); if (!t.solid) continue; if (d > 20 ? !t.boxes : d > 9 || isHard(t)) continue; if (d > 20) soften(t, now); else { const { x, y, z } = me, fits = y => limb.fits(x, y + .05, z, 1.2), free = d < 1 && fits(y); harden(t, now); if (free && !fits(y)) for (let up = .25; up < 60; up += .25) if (fits(y + up)) { place(x, y + up, z); break; } } if (!now) return; } }, // whoever got here before the rock did is not shut up in it
    clear() { busy = asking = 0; fresh.length = 0; handing = null; for (const t of tiles.values()) fell(t); tiles.clear(); spans.clear(); want = []; gap = 0; surveying.now(); },
    /** Whether the rock about a spot is there for a body to stand on: nobody should fall through a floor that is on its way. */
    isFirm(x, y, z) {
      const at = l => [x, y, z].map(v => floor(v / SIDE(l))), t = tiles.get(idOf(0, ...at(0))); if (t) return !!t.solid && !!isHard(t);
      const wide = tiles.get(idOf(1, ...at(1))); if (!wide || wide.busy) return false; // or it is not coming, for there is nothing in it
      return !wide.some.some(q => idOf(...part(wide, q)) === idOf(0, ...at(0)));
    },
    /** How far off the nearest rock is that should be here and is not. */
    gap: () => gap,
    /** Whether one can be let in: the rock underfoot is solid, and what is about it can be seen. */
    ready: () => { if (gap < 20) return false; for (const t of tiles.values()) if (!t.l && t.d < NEEDED[0] && !t.solid) return false; return true; },
    /** How far off a ray meets the surface that is drawn; not further than it has already got. `among`: of what `about` found. */
    along({ x, y, z, dx, dy, dz, t: most }, among) {
      let best = most; const meet = (p, ox, oy, oz, A, B, C) => {
        const ax = p[A], ay = p[A + 1], az = p[A + 2], ex = p[B] - ax, ey = p[B + 1] - ay, ez = p[B + 2] - az, fx = p[C] - ax, fy = p[C + 1] - ay, fz = p[C + 2] - az, hx = dy * fz - dz * fy, hy = dz * fx - dx * fz, hz = dx * fy - dy * fx, det = ex * hx + ey * hy + ez * hz; if (det < 1e-9) return;
        const sx = ox - ax, sy = y - ay, sz = oz - az, u = sx * hx + sy * hy + sz * hz; if (u < 0 || u > det) return; const qx = sy * ez - sz * ey, qy = sz * ex - sx * ez, qz = sx * ey - sy * ex, v = dx * qx + dy * qy + dz * qz; if (v < 0 || u + v > det) return; const k = (fx * qx + fy * qy + fz * qz) / det; if (k > 0 && k < best) best = k;
      };
      if (among) { for (const { p, s, t, I } of among) for (let i = 0; i < I.length; i += 3) meet(p, x - t.x * s, y, z - t.z * s, I[i], I[i + 1], I[i + 2]); return best; }
      for (const t of tiles.values()) {
        if (!t.o?.visible || t.busy) continue; const s = SIDE(t.l), ox = x - t.x * s, oy = y - t.y * s, oz = z - t.z * s, hit = (o, d) => abs(d) < 1e-9 ? o > 0 && o < s ? [-Infinity, Infinity] : [1, 0] : d > 0 ? [-o / d, (s - o) / d] : [(s - o) / d, -o / d];
        const [a, b] = hit(ox, dx), [c, d] = hit(oy, dy), [e, f] = hit(oz, dz), from = max(a, c, e, 0), to = min(b, d, f); if (from > to || from > best) continue;
        // only the parts of it that the ray comes near: a wide cube has a hundred thousand triangles
        const { index: { array: I }, attributes: { position: { array: p } } } = t.o.geometry, w = s / 4, over = OVER[t.l];
        const beside = (o, d, k) => { const lo = k * w - over - o, hi = lo + w + 2 * over; if (abs(d) < 1e-9) { if (lo > 0 || hi < 0) far = -1; return; } near = max(near, min(lo / d, hi / d)); far = min(far, max(lo / d, hi / d)); }; let near, far;
        for (let q = 0; q < 64; q++) {
          const start = t.from[q], end = t.from[q + 1]; if (start === end) continue; near = 0; far = best; beside(ox, dx, q & 3); beside(oy, dy, q >> 2 & 3); beside(oz, dz, q >> 4); if (near > far) continue;
          for (let i = start; i < end; i += 3) meet(p, ox, oy, oz, I[i] * 3, I[i + 1] * 3, I[i + 2] * 3);
        }
      }
      return best;
    },
    /** What is drawn within `r` of a spot, for several short rays there. */
    about(x, y, z, r) {
      const all = []; for (const t of tiles.values()) {
        if (!t.o?.visible || t.busy) continue; const s = SIDE(t.l), ox = x - t.x * s, oy = y - t.y * s, oz = z - t.z * s, REACH = 1; if (min(ox, oy, oz) < -REACH || max(ox, oy, oz) > s + REACH) continue; // stones stand out over the sides of their tiles
        const { index: { array: J }, attributes: { position: { array: p } } } = t.o.geometry, I = [], past = (a, b, c, o) => a < o - r && b < o - r && c < o - r || a > o + r && b > o + r && c > o + r;
        for (let i = 0; i < J.length; i += 3) { const A = J[i] * 3, B = J[i + 1] * 3, C = J[i + 2] * 3; if (past(p[A], p[B], p[C], ox) || past(p[A + 1], p[B + 1], p[C + 1], y) || past(p[A + 2], p[B + 2], p[C + 2], oz)) continue; I.push(A, B, C); } if (I.length) all.push({ p, s, t, I });
      }
      return all;
    },
    left: () => want.length + busy + asking + fresh.length, tiles,
  };
})();
onLeaving(Rocks.clear, true);
