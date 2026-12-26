// Rock faces: cubes of one surface that the generator's crags.rs works out, finer the closer they are, and drawn with the ground's own material, so that rock, moss, soil
// and snow run on from one to the other. The boxes for hands and feet come with the cubes of one size, whether or not finer ones are drawn in their place.
const Rocks = (() => {
  const SIDE = l => 6 * 2 ** l, TOP = 5, NEAR = 1, REACH = 420, SPLIT = [0, 5, 15, 40, 100, 260]; // how near a cube of each level is cut in eight
  const tiles = new Map(), spans = new Map(); let busy = 0, due = 0, due2 = 0, want = [], era = 0, handing = null;
  const fresh = [], SOME = 7 * 350; // cubes still to be handed to the graphics card, one to a frame; and how many boxes the climber's world takes in one go
  const off = (a, s, v) => max(a * s - v, 0, v - (a + 1) * s), far = (l, x, y, z) => { const s = SIDE(l); return hypot(off(x, s, me.x), off(y, s, me.y + 1), off(z, s, me.z)); };
  const idOf = (l, x, y, z) => l + ':' + x + ':' + y + ':' + z, splits = t => t.l > 0 && t.some && t.d < SPLIT[t.l], part = (t, q) => [t.l - 1, t.x * 2 + (q & 1), t.y * 2 + (q >> 1 & 1), t.z * 2 + (q >> 2)];
  /** The eight parts of a cube that have any rock in them, as its own rougher surface tells it. */
  const parts = t => [0, 1, 2, 3, 4, 5, 6, 7].filter(q => t.some >> q & 1);
  function survey() {
    want = []; const seen = new Set(), up = new Set(), s = SIDE(TOP), n = ceil(REACH / s), cx = floor(me.x / s), cz = floor(me.z / s);
    const visit = (l, x, y, z) => { const d = far(l, x, y, z), k = idOf(l, x, y, z), t = tiles.get(k); seen.add(k); if (!t) { want.push({ k, l, x, y, z, d, p: d / SIDE(l) - l * .6 - (l === NEAR && d < 14 ? 9 : 0) }); return; } t.d = d; if (splits(t)) for (const q of parts(t)) visit(...part(t, q)); };
    const ready = t => t && !t.busy, show = t => { if (splits(t)) { const k = parts(t).map(q => tiles.get(idOf(...part(t, q)))); if (k.every(ready)) { k.forEach(show); return; } } up.add(t); };
    for (let i = -n; i <= n; i++) for (let j = -n; j <= n; j++) { const x = cx + i, z = cz + j; if (hypot(off(x, s, me.x), off(z, s, me.z)) > REACH) continue; const k = x + ':' + z, span = spans.get(k); if (!span) { if (span === undefined) { spans.set(k, null); const e = era; busy++; Gen.ask('rocky', x, z, s).then(r => { if (e !== era) return; busy--; spans.set(k, r.span); due = 0; }); } continue; }
      if (span[0] < span[1]) for (let y = floor(span[0] / s); y * s < span[1]; y++) { visit(TOP, x, y, z); const t = tiles.get(idOf(TOP, x, y, z)); if (ready(t)) show(t); } }
    if (spans.size > 200) for (const k of spans.keys()) { const [x, z] = k.split(':'); if (hypot(off(+x, s, me.x), off(+z, s, me.z)) > REACH * 2) spans.delete(k); }
    want.sort((a, b) => a.p - b.p); for (const [k, t] of tiles) { if (t.o && !t.busy) t.o.visible = up.has(t); if (!seen.has(k) && !t.busy && !up.has(t)) { fell(t); tiles.delete(k); } }
  }
  const soften = (t, all) => { while (t.boxes) { ground.take(t.boxes.pop() || []); if (!t.boxes.length) t.boxes = null; if (!all) return; } };
  const harden = (t, all) => { t.boxes ||= []; do { const i = t.boxes.length * SOME; if (i >= t.solid.length) return; t.boxes.push(ground.addBoxes(t.solid.subarray(i, i + SOME))); } while (all); }, isHard = t => t.boxes && t.boxes.length * SOME >= t.solid.length;
  /** Has a new cube drawn once as a single triangle, which is enough to send all of it to the graphics card; then it may take its place. */
  function hand() { if (handing) { const t = handing; handing = null; if (t.o) { t.o.geometry.setDrawRange(0, Infinity); t.o.frustumCulled = true; t.o.visible = false; t.busy = false; due = 0; } } const t = fresh.shift(); if (t?.o) { handing = t; t.o.geometry.setDrawRange(0, 3); t.o.frustumCulled = false; t.o.visible = true; } }
  function fell(t) { soften(t, true); if (t.o) { drop(t.o); t.o.geometry.dispose(); t.o = null; } }
  async function load({ k, l, x, y, z, d }) {
    const t = { l, x, y, z, d, busy: true, some: 0, o: null, solid: null, boxes: null }, e = era, s = SIDE(l); tiles.set(k, t); busy++; const r = await Gen.ask('rock', x, y, z, s); if (e !== era) return; busy--; t.solid = r.solid.length ? r.solid : null; if (!r.idx.length) { t.busy = false; due = 0; return; }
    const g = new THREE.BufferGeometry(), b = new THREE.InterleavedBuffer(r.mat, 16); g.setAttribute('position', new THREE.BufferAttribute(r.pos, 3)); g.setAttribute('normal', new THREE.BufferAttribute(r.nor, 4, true)); ['aG', 'aR', 'aM', 'aL'].forEach((n, i) => g.setAttribute(n, new THREE.InterleavedBufferAttribute(b, 4, i * 4, true))); g.setIndex(new THREE.BufferAttribute(r.idx, 1)); g.boundingSphere = ballOf(r.ball);
    const m = t.o = new THREE.Mesh(g, M.land); m.castShadow = m.receiveShadow = true; castsIn(m, ...[[0, 1], [0, 1], [0, 1], [1], [1, 2], [2]][l]); m.visible = false; still(put(m, x * s, 0, z * s)); t.some = r.some; fresh.push(t);
  }
  return {
    stream(now) { hand(); if (now) while (fresh.length) hand(); if (now || time > due) { due = time + .2; survey(); } while (want.length && busy < Gen.size() + 1) load(want.shift()); },
    /** Hands the closest tiles to the climber's world, a few hundred boxes at a time, and takes back those left behind. */
    settle(now) { if (!now && time < due2) return; due2 = time + .03; for (const t of tiles.values()) { if (t.l !== NEAR || !t.solid) continue; const d = far(t.l, t.x, t.y, t.z); if (d > 26 ? !t.boxes : d > 13 || isHard(t)) continue; if (d > 26) soften(t, now); else harden(t, now); if (!now) return; } },
    clear() { era++; busy = 0; fresh.length = 0; handing = null; for (const t of tiles.values()) fell(t); tiles.clear(); spans.clear(); want = []; due = 0; },
    /** Whether all the rock within reach of a body has come. */
    ready: () => { for (const t of tiles.values()) if (t.busy && t.d < 14 && !t.solid) return false; const s = SIDE(TOP); return !want.some(t => t.d < 14) && !!spans.get(floor(me.x / s) + ':' + floor(me.z / s)); },
    left: () => want.length + busy + fresh.length, tiles,
  };
})();
