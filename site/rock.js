// Rock faces: cubes of one surface that the generator's crags.rs works out, finer the closer they are, and drawn with the ground's own material, so that rock, moss, soil
// and snow run on from one to the other. The boxes for hands and feet come with the cubes of one size, whether or not finer ones are drawn in their place.
const Rocks = (() => {
  const SIDE = l => 8 * 2 ** l, TOP = 5, NEAR = 1, REACH = 420, SPLIT = [0, 5, 12, 34, 85, 220]; // how near a cube of each level is cut in eight
  const tiles = new Map(), spans = new Map(); let busy = 0, due = 0, due2 = 0, want = [], era = 0, handing = null, hurry = false; // nobody running past sees the finest cubes
  const fresh = [], SOME = 7 * 350; // cubes still to be handed to the graphics card, one to a frame; and how many boxes the climber's world takes in one go
  const off = (a, s, v) => max(a * s - v, 0, v - (a + 1) * s), far = (l, x, y, z) => { const s = SIDE(l); return hypot(off(x, s, me.x), off(y, s, me.y + 1), off(z, s, me.z)); };
  const idOf = (l, x, y, z) => l + ':' + x + ':' + y + ':' + z, splits = t => t.l > (hurry ? 1 : 0) && t.some && t.d < (t.l > NEAR + 1 ? SPLIT[t.l] * Q.land : SPLIT[t.l]) * (t.cut ? 1.25 : 1), // with some slack once cut, or someone pacing about would have it made again and again
    part = (t, q) => [t.l - 1, t.x * 2 + (q & 1), t.y * 2 + (q >> 1 & 1), t.z * 2 + (q >> 2)];
  /** The eight parts of a cube that have any rock in them, as its own rougher surface tells it. */
  const parts = t => [0, 1, 2, 3, 4, 5, 6, 7].filter(q => t.some >> q & 1);
  /** What someone arriving should not have to do without: solid rock underfoot, and everything about as fine as they will see it. The last touches can come while they look round. */
  const first = t => t.d < [0, 11, 18, 55, 150, REACH][t.l];
  function survey(now) {
    hurry = hypot(limb.vel.x, limb.vel.z) > 4;
    want = []; const seen = new Set(), up = new Set(), s = SIDE(TOP), n = ceil(REACH / s), cx = floor(me.x / s), cz = floor(me.z / s);
    const visit = (l, x, y, z) => { const d = far(l, x, y, z), k = idOf(l, x, y, z), t = tiles.get(k); seen.add(k); if (!t) { want.push({ k, l, x, y, z, d, p: d / SIDE(l) - l * .25 - (l === NEAR && d < 12 ? 9 : 0) }); return; } t.d = d; t.cut = splits(t); if (t.cut) for (const q of parts(t)) visit(...part(t, q)); };
    const ready = t => t && !t.busy, show = t => { if (splits(t)) { const k = parts(t).map(q => tiles.get(idOf(...part(t, q)))); if (k.every(ready)) { k.forEach(show); return; } } up.add(t); };
    for (let i = -n; i <= n; i++) for (let j = -n; j <= n; j++) { const x = cx + i, z = cz + j; if (hypot(off(x, s, me.x), off(z, s, me.z)) > REACH) continue; const k = x + ':' + z, span = spans.get(k); if (!span) { if (span === undefined) { spans.set(k, null); const e = era; busy++; Gen.ask('rocky', x, z, s).then(r => { if (e !== era) return; busy--; spans.set(k, r.span); due = 0; }); } continue; }
      if (span[0] < span[1]) for (let y = floor(span[0] / s); y * s < span[1]; y++) { visit(TOP, x, y, z); const t = tiles.get(idOf(TOP, x, y, z)); if (ready(t)) show(t); } }
    if (spans.size > 200) for (const k of spans.keys()) { const [x, z] = k.split(':'); if (hypot(off(+x, s, me.x), off(+z, s, me.z)) > REACH * 2) spans.delete(k); }
    want.sort(now ? (a, b) => first(b) - first(a) || a.p - b.p : (a, b) => a.p - b.p); for (const [k, t] of tiles) { if (t.o && !t.busy) seem(t, up.has(t)); if (!seen.has(k) && !t.busy && !up.has(t)) { fell(t); tiles.delete(k); } }
  }
  /** Shows a cube or puts it away. What is put away leaves the scene, which has to look at all that is in it several times a frame. */
  const seem = (t, on) => { if (t.o.visible === on) return; t.o.visible = on; if (on) scene.add(t.o); else t.o.removeFromParent(); };
  const soften = (t, all) => { while (t.boxes) { ground.take(t.boxes.pop() || []); if (!t.boxes.length) t.boxes = null; if (!all) return; } };
  const harden = (t, all) => { t.boxes ||= []; do { const i = t.boxes.length * SOME; if (i >= t.solid.length) return; t.boxes.push(ground.addBoxes(t.solid.subarray(i, i + SOME))); } while (all); }, isHard = t => t.boxes && t.boxes.length * SOME >= t.solid.length;
  /** Has a new cube drawn once as a single triangle, which is enough to send all of it to the graphics card; then it may take its place. */
  function hand() { if (handing) { const t = handing; handing = null; if (t.o) { t.o.geometry.setDrawRange(0, Infinity); t.o.frustumCulled = true; seem(t, false); t.busy = false; due = 0; } } const t = fresh.shift(); if (t?.o) { handing = t; t.o.geometry.setDrawRange(0, 3); t.o.frustumCulled = false; seem(t, true); } }
  function fell(t) { soften(t, true); if (t.o) { drop(t.o); t.o.geometry.dispose(); t.o = null; } }
  async function load({ k, l, x, y, z, d }) {
    const t = { l, x, y, z, d, busy: true, some: 0, o: null, solid: null, boxes: null }, e = era, s = SIDE(l); tiles.set(k, t); busy++; const r = await Gen.ask('rock', x, y, z, s); if (e !== era) return; busy--; t.solid = r.solid.length ? r.solid : null; if (!r.idx.length) { t.busy = false; due = 0; return; }
    const g = new THREE.BufferGeometry(), b = new THREE.InterleavedBuffer(r.mat, 16); g.setAttribute('position', new THREE.BufferAttribute(r.pos, 3)); g.setAttribute('normal', new THREE.BufferAttribute(r.nor, 4, true)); ['aG', 'aR', 'aM', 'aL'].forEach((n, i) => g.setAttribute(n, new THREE.InterleavedBufferAttribute(b, 4, i * 4, true))); g.setIndex(new THREE.BufferAttribute(r.idx, 1)); g.boundingSphere = ballOf(r.ball);
    const m = t.o = new THREE.Mesh(g, M.land); m.castShadow = m.receiveShadow = true; castsIn(m, ...[[0, 1], [0, 1], [0, 1], [1], [1, 2], [2]][l]); m.visible = false; still(put(m, x * s, 0, z * s)); m.removeFromParent(); t.some = r.some; fresh.push(t);
  }
  return {
    /** Asks for what is wanted: all hands to what is close, half the workers at most to what is further off, since they want the processor as much as the page does. */
    stream(now) { hand(); if (now) while (fresh.length) hand(); if (now || time > due) { due = time + .2; survey(now); } while (want.length && busy < (now ? Gen.size() * 3 : want[0].d < 9 ? Gen.size() + 1 : max(1, Gen.size() >> 1))) load(want.shift()); },
    /** Hands the closest tiles to the climber's world, a few hundred boxes at a time, and takes back those left behind. */
    settle(now) { if (!now && time < due2) return; due2 = time + .03; for (const t of tiles.values()) { if (t.l !== NEAR || !t.solid) continue; const d = far(t.l, t.x, t.y, t.z); if (d > 20 ? !t.boxes : d > 9 || isHard(t)) continue; if (d > 20) soften(t, now); else { const { x, y, z } = me, fits = y => limb.fits(x, y + .05, z, 1.2), free = d < 1 && fits(y); harden(t, now); if (free && !fits(y)) for (let up = .25; up < 60; up += .25) if (fits(y + up)) { place(x, y + up, z); break; } } if (!now) return; } }, // whoever got here before the rock did is not shut up in it
    clear() { era++; busy = 0; fresh.length = 0; handing = null; for (const t of tiles.values()) fell(t); tiles.clear(); spans.clear(); want = []; due = 0; },
    /** Whether what comes `first` has come. */
    ready: () => { for (const t of tiles.values()) if (t.busy && !t.solid && first(t)) return false; const s = SIDE(TOP); return !want.some(first) && !!spans.get(floor(me.x / s) + ':' + floor(me.z / s)) && ![...spans.values()].includes(null); },
    /** How far off a ray meets the surface that is drawn; not further than it has already got. */
    along({ x, y, z, dx, dy, dz, t: most }) {
      let best = most; for (const t of tiles.values()) {
        if (!t.o?.visible || t.busy) continue; const s = SIDE(t.l), ox = x - t.x * s, oy = y - t.y * s, oz = z - t.z * s, hit = (o, d) => abs(d) < 1e-9 ? o > 0 && o < s ? [-Infinity, Infinity] : [1, 0] : d > 0 ? [-o / d, (s - o) / d] : [(s - o) / d, -o / d];
        const [a, b] = hit(ox, dx), [c, d] = hit(oy, dy), [e, f] = hit(oz, dz), from = max(a, c, e, 0), to = min(b, d, f); if (from > to || from > best) continue;
        const { index: { array: I }, attributes: { position: { array: p } } } = t.o.geometry; for (let i = 0; i < I.length; i += 3) {
          const A = I[i] * 3, B = I[i + 1] * 3, C = I[i + 2] * 3, ax = p[A], ay = p[A + 1], az = p[A + 2], ex = p[B] - ax, ey = p[B + 1] - ay, ez = p[B + 2] - az, fx = p[C] - ax, fy = p[C + 1] - ay, fz = p[C + 2] - az, hx = dy * fz - dz * fy, hy = dz * fx - dx * fz, hz = dx * fy - dy * fx, det = ex * hx + ey * hy + ez * hz; if (det < 1e-9) continue;
          const sx = ox - ax, sy = y - ay, sz = oz - az, u = sx * hx + sy * hy + sz * hz; if (u < 0 || u > det) continue; const qx = sy * ez - sz * ey, qy = sz * ex - sx * ez, qz = sx * ey - sy * ex, v = dx * qx + dy * qy + dz * qz; if (v < 0 || u + v > det) continue; const k = (fx * qx + fy * qy + fz * qz) / det; if (k > 0 && k < best) best = k;
        }
      }
      return best;
    },
    handing: () => handing?.o ? handing.o.geometry.attributes.position.array.length * 32 / 3 : 0,
    left: () => want.length + busy + fresh.length, tiles,
  };
})();
