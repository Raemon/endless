// Turns what the generator makes into what the page can use as it is: normals, bounds, blocks sorted into squares, boxes to stand on.
// It runs in the workers: gen.js hands them the source of `shaping`, so nothing in here can see the page, THREE, or anything outside it but `SHARED`, which it is given.
const shaping = ({ BLOCK, PLANT, VERTEX, PACK: [AXIS, SOLID, ROOM, NAME], MATTER, GREEN, POOL, DEAD, KINS, EACH }) => {
  /** What a block's packed number says; `sites::pack` in the generator writes it. */
  const REACH = 128, GLASS = MATTER.indexOf('glass'), unpack = k => ({ mat: k % AXIS, axis: Math.floor(k % SOLID / AXIS), solid: Math.floor(k % ROOM / SOLID), piece: Math.floor(k / NAME) });
  /** A sphere round points that lie `step` numbers apart: middle xyz, radius. */
  const ball = (a, step) => {
    const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (let i = 0; i < a.length; i += step) for (let k = 0; k < 3; k++) { const v = a[i + k]; if (v < lo[k]) lo[k] = v; if (v > hi[k]) hi[k] = v; }
    const m = lo.map((v, k) => (v + hi[k]) / 2); let r = 0; for (let i = 0; i < a.length; i += step) r = Math.max(r, (a[i] - m[0]) ** 2 + (a[i + 1] - m[1]) ** 2 + (a[i + 2] - m[2]) ** 2); return [...m, Math.sqrt(r)];
  };
  /** Positions, colours and glow from the generator, with normals that crease only at sharp edges. */
  const creased = (a, crease = .55) => {
    if (!a.length) return null;
    const n = a.length / VERTEX.n, pos = new Float32Array(n * 3), col = new Float32Array(n * 3), glow = new Float32Array(n), nor = new Float32Array(n * 3), fn = new Float32Array(n), map = new Map();
    for (let i = 0; i < n; i++) { const o = i * VERTEX.n; for (let k = 0; k < 3; k++) { pos[i * 3 + k] = a[o + k]; col[i * 3 + k] = a[o + VERTEX.r + k]; } glow[i] = a[o + VERTEX.glow]; }
    for (let t = 0; t < n; t += 3) { const p = t * 3, ax = pos[p + 3] - pos[p], ay = pos[p + 4] - pos[p + 1], az = pos[p + 5] - pos[p + 2], bx = pos[p + 6] - pos[p], by = pos[p + 7] - pos[p + 1], bz = pos[p + 8] - pos[p + 2]; const x = ay * bz - az * by, y = az * bx - ax * bz, z = ax * by - ay * bx; for (let k = 0; k < 3; k++) { nor[p + k * 3] = x; nor[p + k * 3 + 1] = y; nor[p + k * 3 + 2] = z; } fn[t] = fn[t + 1] = fn[t + 2] = Math.hypot(x, y, z) || 1; }
    const key = i => Math.round(pos[i * 3] * 500) * 73856093 ^ Math.round(pos[i * 3 + 1] * 500) * 19349663 ^ Math.round(pos[i * 3 + 2] * 500) * 83492791;
    for (let i = 0; i < n; i++) { const k = key(i); let l = map.get(k); if (!l) map.set(k, l = []); l.push(i); }
    const out = new Float32Array(n * 3);
    for (const l of map.values()) for (const i of l) { const fx = nor[i * 3] / fn[i], fy = nor[i * 3 + 1] / fn[i], fz = nor[i * 3 + 2] / fn[i]; let x = 0, y = 0, z = 0; for (const j of l) { const d = (nor[j * 3] * fx + nor[j * 3 + 1] * fy + nor[j * 3 + 2] * fz) / fn[j], s = d < 0 ? -1 : 1; if (d * s > crease) { x += nor[j * 3] * s; y += nor[j * 3 + 1] * s; z += nor[j * 3 + 2] * s; } } const q = Math.hypot(x, y, z) || 1; out[i * 3] = x / q; out[i * 3 + 1] = y / q; out[i * 3 + 2] = z / q; }
    return { pos, nor: out, col, glow, ball: ball(pos, 3) };
  };
  /** One plant, its vertices as shoot::Green says, packed small, with its bounds and the mean colour of its leaves. */
  const plant = (v, idx) => {
    const n = v.length / GREEN, pos = new Float32Array(n * 3), nor = new Int8Array(n * 4), uv = new Int16Array(n * 2), leaf = new Uint8Array(n * 4), other = new Uint8Array(n * 4), limb = new Int16Array(n * 4), lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9], mean = [0, 0, 0]; let m = 0;
    const byte = x => Math.round(Math.min(1, Math.max(0, x)) * 255), hue = x => byte(Math.sqrt(Math.max(0, x)));
    for (let i = 0; i < n; i++) { const o = i * GREEN; for (let k = 0; k < 3; k++) { const x = pos[i * 3 + k] = v[o + k]; lo[k] = Math.min(lo[k], x); hi[k] = Math.max(hi[k], x); nor[i * 4 + k] = v[o + 3 + k] * 127; leaf[i * 4 + k] = hue(v[o + 8 + k]); other[i * 4 + k] = hue(v[o + 12 + k]); limb[i * 4 + k] = v[o + 16 + k] / REACH * 32767; }
      uv[i * 2] = v[o + 6] * 32767; uv[i * 2 + 1] = v[o + 7] * 32767; leaf[i * 4 + 3] = byte(v[o + 11]); other[i * 4 + 3] = byte(v[o + 15]); limb[i * 4 + 3] = v[o + 19] * 32767; if (i % 7 === 0 && v[o + 6] >= 0) { for (let k = 0; k < 3; k++) mean[k] += v[o + 8 + k]; m++; } }
    // wood first, then every other leaf card, then the rest: for a shadow seen from afar, `few` corners are enough
    const parts = [[], [], []]; let card = 0; for (let k = 0; k < idx.length; k += 3) { const q = uv[idx[k] * 2] < 0 ? 0 : 1 + (card++ >> 1 & 1); parts[q].push(idx[k], idx[k + 1], idx[k + 2]); } const few = parts[0].length + parts[1].length, order = parts.flat();
    return { pos, nor, uv, leaf, other, limb, few, idx: n < 65536 ? new Uint16Array(order) : new Uint32Array(order), lo, hi, ball: ball(pos, 3), mean: mean.map(x => x / (m || 1)) };
  };
  /** Which individual of its kind a plant is; one in some has died standing, and is the last. A square of 192 metres has a few out of a pool, the next square others. Its turn is as good as a random number. */
  const mixed = (a, b, c) => { let h = Math.imul(a, 374761393) ^ Math.imul(b, 668265263) ^ Math.imul(c, 1274126177); h = Math.imul(h ^ h >>> 15, 0x2c1b3c6d); return (h ^ h >>> 13) >>> 0; };
  const oneOf = (x, z, turn, slot, lod) => { const tree = slot < 3, i = Math.floor(x / 192), j = Math.floor(z / 192), one = (mixed(i, j, slot) + Math.floor(turn * 977) % (tree ? 3 : 2) * (tree ? 1 : 2)) % (tree ? POOL : KINS * EACH); return lod > 1 ? one % (lod > 2 ? 1 : 3) : tree && Math.floor(turn * 7919) % 13 === 0 && mixed(i, j, 9) % 3 === slot ? DEAD : one; };
  /** The plants of a square whose corner is at x0, z0, sorted into stands of one kind. In the closest squares `at` holds a matrix for each; further off, where only their
   * pictures are drawn, a place and a height. `own` is what sets one apart from the rest: a random number, its age, how the wind has bent it, its breadth.
   * `spots` are the ones to bump into: x, y, z, scale. */
  const stands = (p, lod, x0, z0) => {
    const by = new Map(), out = []; for (let q = 0; q < p.length; q += PLANT.n) { const slot = p[q + PLANT.slot], k = `${p[q + PLANT.i]},${p[q + PLANT.j]},${slot},${oneOf(x0 + p[q], z0 + p[q + 2], p[q + PLANT.turn], slot, lod)}`; let l = by.get(k); if (!l) by.set(k, l = []); l.push(q); }
    for (const [k, l] of by) {
      const [i, j, slot, one] = k.split(',').map(Number), rock = slot > 4, at = new Float32Array(l.length * (lod ? 4 : 16)), own = new Float32Array(l.length * 4), spots = !lod && slot !== 3 && slot !== 4 ? new Float32Array(l.length * 4) : null; let lo = 1e9, hi = -1e9, big = 0;
      l.forEach((q, n) => {
        const x = p[q], y = p[q + 1], z = p[q + 2], turn = p[q + PLANT.turn], size = p[q + PLANT.size], age = p[q + PLANT.age], wind = p[q + PLANT.wind], some = k => turn * k % 1, tall = size * (rock ? .8 + .5 * some(57) : .84 + .32 * some(57)), w = size * (rock ? .85 + .3 * some(31) : .86 + .28 * some(31)); lo = Math.min(lo, y); hi = Math.max(hi, y); big = Math.max(big, tall, size); if (spots) spots.set([x, y, z, size], n * 4);
        own.set([some(1553), age, wind, w / tall], n * 4); if (lod) { at.set([x, y, z, tall], n * 4); return; }
        const c = Math.cos(turn), t = Math.sin(turn); if (!rock) { at.set([c * w, 0, -t * w, 0, 0, tall, 0, 0, t * w, 0, c * w, 0, x, y, z, 1], n * 16); return; }
        const e = (some(419) - .5) * .9, C = Math.cos(e), S = Math.sin(e), d = w * (.8 + .4 * some(73)); at.set([c * w, 0, -t * w, 0, t * S * tall, C * tall, c * S * tall, 0, t * C * d, -S * d, c * C * d, 0, x, y, z, 1], n * 16); // a stone lies as it fell
      });
      out.push({ i, j, slot, one, n: l.length, at, own, spots, lo, hi, big });
    }
    return out;
  };
  /** What the climber can stand on and hold: a box for each solid block, as `Ground.addBoxes` takes them. */
  const boxes = (a, at) => {
    const o = []; for (let i = 0; i < a.length; i += BLOCK.n) { const { solid: how, axis: ax } = unpack(a[i + BLOCK.kind]); if (!how) continue; let hx = a[i + BLOCK.wide], hy = a[i + BLOCK.high], hz = a[i + BLOCK.deep]; const t = a[i + BLOCK.turn]; if (Math.abs(t) > .5 && ax === 0) { const c = Math.abs(Math.cos(t)), s = Math.abs(Math.sin(t)); [hx, hz] = [(hx * c + hz * s) * .86, (hx * s + hz * c) * .86]; } else if (ax && Math.abs(t) > .3) hy = Math.max(hy, Math.min(hx, hz, .42) * Math.sin(Math.abs(t)) * .9); const x = at[0] + a[i], y = at[1] + a[i + 1], z = at[2] + a[i + 2]; o.push(x - hx, y - hy, z - hz, x + hx, y + hy, z + hz, how); }
    return new Float64Array(o);
  };
  /** Blocks sorted into squares, each to be drawn with one call. `list` has the biggest first, about the point `at`. */
  const squares = (list, SQUARE, at) => {
    const by = new Map(); for (let o = 0; o < list.length; o += BLOCK.n) { const k = Math.floor(list[o] / SQUARE) + ',' + Math.floor(list[o + 2] / SQUARE); let l = by.get(k); if (!l) by.set(k, l = []); l.push(o); }
    return [...by.values()].map(l => { const a = new Float32Array(l.length * BLOCK.n), lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; let some = 0, few = 0; l.forEach((o, i) => { a.set(list.subarray(o, o + BLOCK.n), i * BLOCK.n); const h = [list[o + BLOCK.wide], list[o + BLOCK.high], list[o + BLOCK.deep]], r = list[o + BLOCK.turn] ? Math.max(...h) : 0; for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], list[o + k] - Math.max(h[k], r)); hi[k] = Math.max(hi[k], list[o + k] + Math.max(h[k], r)); } h.sort((x, y) => y - x); if (h[0] * h[1] > .035) some = i + 1; if (h[0] * h[1] > .5) few = i + 1; });
      return { a, at, lo, hi, all: l.length, some, few, solid: boxes(a, at) }; });
  };
  /** Directions as four bytes each, which is as much as an eye can tell. */
  const small = n => { const o = new Int8Array(n.length / 3 * 4); for (let i = 0, k = 0; i < n.length; i += 3, k += 4) for (let q = 0; q < 3; q++) o[k + q] = Math.round(n[i + q] * 127); return o; };
  /** Which eighths of a cube any of these points are in or close to, one bit each: 1 for the upper half in x, 2 in y, 4 in z. */
  const eighths = (p, low, size) => { let o = 0; const h = size / 2, e = size / 24, half = v => (v < h + e) | (v > h - e) << 1; for (let i = 0; i < p.length && o < 255; i += 3) { const a = half(p[i]), b = half(p[i + 1] - low), c = half(p[i + 2]); for (let q = 0; q < 8; q++) if (a >> (q & 1) & 1 && b >> (q >> 1 & 1) & 1 && c >> (q >> 2) & 1) o |= 1 << q; } return o; };
  /** Boxes, seven numbers each, put where they are in the world. */
  const placed = (b, x, z) => { const o = Float64Array.from(b); for (let i = 0; i < o.length; i += 7) { o[i] += x; o[i + 3] += x; o[i + 2] += z; o[i + 5] += z; } return o; };
  /** Panes of glass with a light behind them: where, and what colour. */
  const panes = b => { const o = []; for (let i = 0; i < b.length; i += BLOCK.n) if (b[i + BLOCK.glow] >= 1 && unpack(b[i + BLOCK.kind]).mat === GLASS) o.push([b[i], b[i + 1], b[i + 2], b[i + BLOCK.r], b[i + BLOCK.g], b[i + BLOCK.b]]); return o; };
  return { ball, creased, plant, stands, squares, panes, small, placed, eighths, unpack, REACH };
};
const { unpack, REACH } = shaping(SHARED); // REACH: how far, in metres, a limb may join from the foot of its plant
