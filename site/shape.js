// Turns what the generator makes into what the page can use as it is: normals, bounds, blocks sorted into squares, boxes to stand on.
// It runs in the workers: gen.js hands them the source of `shaping`, so nothing in here can see the page, THREE, or anything outside it but `SHARED`, which it is given.
const shaping = ({ HOLD, BLOCK, PLANT, VERTEX, PACK: [AXIS, SOLID, ROOM, NAME], MATTER, GREEN, POOL, DEAD, DEAD_AGE, KINS, EACH }) => {
  /** What a block's packed number says; `sites::pack` in the generator writes it. */
  const REACH = 128, GLASS = MATTER.indexOf('glass'), CLOTH = MATTER.indexOf('cloth'), HANDS = 2, unpack = k => ({ mat: k % AXIS, axis: Math.floor(k % SOLID / AXIS), solid: Math.floor(k % ROOM / SOLID), piece: Math.floor(k / NAME) });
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
  const oneOf = (x, z, turn, slot, lod, age) => { if (slot < 3 && age === DEAD_AGE) return DEAD; const tree = slot < 3, i = Math.floor(x / 192), j = Math.floor(z / 192), one = (mixed(i, j, slot) + Math.floor(turn * 977) % (tree ? 3 : 2) * (tree ? 1 : 2)) % (tree ? POOL : KINS * EACH); return lod > 1 ? one % (lod > 2 ? 1 : 3) : tree && Math.floor(turn * 7919) % 13 === 0 && mixed(i, j, 9) % 3 === slot ? DEAD : one; };
  /** The plants of a square whose corner is at x0, z0, sorted into stands of one kind. In the closest squares `at` holds a matrix for each; further off, where only their
   * pictures are drawn, a place and a height. `own` is what sets one apart from the rest: a random number, its age, how the wind has bent it, its breadth.
   * `spots` are the ones to bump into: x, y, z, scale. */
  const stands = (p, lod, x0, z0) => {
    const by = new Map(), out = []; for (let q = 0; q < p.length; q += PLANT.n) { const slot = p[q + PLANT.slot], k = `${p[q + PLANT.i]},${p[q + PLANT.j]},${slot},${oneOf(x0 + p[q], z0 + p[q + 2], p[q + PLANT.turn], slot, lod, p[q + PLANT.age])}`; let l = by.get(k); if (!l) by.set(k, l = []); l.push(q); }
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
  /** A block as it is drawn: its middle, half its size, the three ways it faces, as `spin` in look.js turns it, and how far it goes from its middle along x, y and z. */
  const drawn = (a, i) => {
    const turn = a[i + BLOCK.turn], c = Math.cos(turn), s = Math.sin(turn), { mat, axis, solid } = unpack(a[i + BLOCK.kind]);
    const p = [a[i], a[i + 1], a[i + 2]], h = [a[i + BLOCK.wide], a[i + BLOCK.high], a[i + BLOCK.deep]], ways = [[[c, 0, -s], [0, 1, 0], [s, 0, c]], [[1, 0, 0], [0, c, s], [0, -s, c]], [[c, s, 0], [-s, c, 0], [0, 0, 1]]][axis];
    return { solid, turn, axis, p, h, ways, far: p.map((_, q) => h[0] * Math.abs(ways[0][q]) + h[1] * Math.abs(ways[1][q]) + h[2] * Math.abs(ways[2][q])), isOpen: !solid && (mat === CLOTH || a[i + BLOCK.glow] > 0) };
  };
  const isIn = ({ p, h, ways }, x, y, z) => { const a = x - p[0], b = y - p[1], c = z - p[2]; for (let k = 0; k < 3; k++) { const w = ways[k]; if (Math.abs(w[0] * a + w[1] * b + w[2] * c) >= h[k]) return false; } return true; };
  /** Whether two blocks are the same but for how they are turned; and whether one is there twice. */
  const isSame = (a, b) => a.axis === b.axis && [0, 1, 2].every(k => a.p[k] === b.p[k] && a.h[k] === b.h[k]), isCopy = (a, b) => a.turn === b.turn && isSame(a, b);
  const isBeside = (a, b) => { for (let k = 0; k < 3; k++) if (Math.abs(a.p[k] - b.p[k]) > a.far[k] + b.far[k] + .1) return false; return true; };
  /** Whether a block is turned so far that its edges are not where a box that is not turned has them. */
  const isAskew = ({ turn, h, axis }) => Math.abs(Math.sin(turn)) * Math.max(...h.filter((_, k) => k !== [1, 0, 2][axis])) > .02;
  /** Finds the twins of a block, which are one thing with it: drums are drawn as squares in one another, turned differently, of which only one is solid. */
  const twins = all => {
    const by = new Map(), spot = ({ p }) => Math.round(p[0] * 50) * 73856093 ^ Math.round(p[1] * 50) * 19349663 ^ Math.round(p[2] * 50) * 83492791;
    for (const b of all) if (!b.isOpen) { const k = spot(b), l = by.get(k); if (l) l.push(b); else by.set(k, [b]); }
    return b => { const near = by.get(spot(b)); return near && near.length > 1 ? near.filter(other => !b.axis && isSame(b, other) && !isCopy(b, other)) : []; };
  };
  /** Finds the blocks beside a block, of those that fingers do not go through. */
  const besides = all => {
    const WIDE = 2, cells = new Map(), over = ({ p, far }, visit) => { const [x0, x1, z0, z1] = [p[0] - far[0] - .1, p[0] + far[0] + .1, p[2] - far[2] - .1, p[2] + far[2] + .1].map(v => Math.floor(v / WIDE)); for (let x = x0; x <= x1; x++) for (let z = z0; z <= z1; z++) visit(x * 65536 + z); };
    for (const b of all) if (!b.isOpen) over(b, k => { const l = cells.get(k); if (l) l.push(b); else cells.set(k, [b]); });
    return b => { const found = new Set(); over(b, k => { for (const other of cells.get(k) || []) if (!isCopy(b, other) && isBeside(b, other)) found.add(other); }); return [...found]; };
  };
  /** What fingers need about an edge, out from it and up: room before it for the hand, and over it and behind for the fingers. */
  const FINGERS = [[.05, -.04], [.08, .03], [-.005, .045], [-.04, .045]], STEEPEST = .5, SHORTEST = .05, ON_ITS_SIDE = .35;
  /** The edges round the top of a block, or the side that has come uppermost if it is turned nearly over, but for those too steep to hold: the middle, from there to one end, and which way it is held from. */
  const topEdges = ({ p, h, ways }) => {
    const up = Math.abs(ways[1][1]) > ON_ITS_SIDE ? 1 : [0, 1, 2].reduce((most, k) => Math.abs(ways[k][1]) > Math.abs(ways[most][1]) + 1e-6 ? k : most, 0), high = Math.sign(ways[up][1]) * h[up];
    return [0, 1, 2].filter(k => k !== up).flatMap(k => [1, -1].map(side => {
      const along = 3 - up - k, flat = Math.hypot(ways[k][0], ways[k][2]) * side;
      return { mid: p.map((v, q) => v + ways[up][q] * high + ways[k][q] * h[k] * side), reach: ways[along].map(v => v * h[along]), out: [ways[k][0] / flat, ways[k][2] / flat] };
    })).filter(({ reach }) => Math.abs(reach[1]) <= STEEPEST * Math.hypot(reach[0], reach[2]));
  };
  /** A spot on an edge: -1 is one end, 1 the other. */
  const spotOn = ({ mid, reach }, u) => mid.map((v, q) => v + reach[q] * u);
  /** From where to where along an edge, as `spotOn` counts, something holds. */
  const stretches = (holds, many) => {
    const at = n => (n / many * 2 - 1) * .999, last = (is, isNot) => { for (let n = 0; n < 6; n++) { const m = (is + isNot) / 2; if (holds(m)) is = m; else isNot = m; } return is; }, all = []; let from = null;
    for (let n = 0; n <= many; n++) { const is = holds(at(n)); if (is && from === null) from = n ? last(at(n), at(n - 1)) : -1; if (!is && from !== null) { all.push([from, last(at(n - 1), at(n))]); from = null; } }
    if (from !== null) all.push([from, 1]); return all;
  };
  /** The box for hands of a piece of an edge, as `Ground.addBoxes` takes it: held from whichever of the four ways is nearest to how it faces, and told how far it is turned from that. */
  const edgeBox = (edge, from, to, deep) => {
    const [a, b] = [spotOn(edge, from), spotOn(edge, to)], [x, z] = edge.out, held = Math.abs(x) > Math.abs(z) ? 0 : 2, along = 2 - held, sign = Math.sign(held ? z : x), slant = Math.round(Math.atan2(held ? -sign * x : sign * z, Math.abs(held ? z : x)) / HOLD.SLANT);
    const front = (a[held] + b[held]) / 2, back = front - sign * deep, top = (a[1] + b[1]) / 2, lo = [0, top - HOLD.TALL, 0], hi = [0, top, 0]; lo[held] = Math.min(front, back); hi[held] = Math.max(front, back); lo[along] = Math.min(a[along], b[along]); hi[along] = Math.max(a[along], b[along]);
    return [...lo, ...hi, HOLD.EDGE + 8 * (1 << held + (sign < 0)) + 128 * (slant + HOLD.STRAIGHT)];
  };
  /** The edges of a block that a hand can hold, in pieces that lie as they are drawn: one that slopes goes up in steps, and one that lies askew is not told from too far along it. `near`: the blocks beside it. */
  const edgeBoxes = (b, near) => topEdges(b).flatMap(edge => {
    const { mid, reach, out } = edge, half = Math.hypot(...reach), close = near.filter(other => isBeside(other, { p: mid, far: reach.map(Math.abs) })), isFree = u => { const [x, y, z] = spotOn(edge, u); return !close.some(other => FINGERS.some(([d, up]) => isIn(other, x + out[0] * d, y + up, z + out[1] * d))); };
    const longest = Math.abs(reach[1]) > .02 * half ? .1 : Math.min(Math.abs(out[0]), Math.abs(out[1])) > .02 ? .3 : Infinity, deep = Math.min(HOLD.DEEP, 2 * b.h[0], 2 * b.h[2]);
    return stretches(isFree, Math.ceil(2 * half / .1)).filter(([from, to]) => (to - from) * half >= SHORTEST).flatMap(([from, to]) => { const many = Math.ceil((to - from) * half / longest) || 1, step = (to - from) / many; return Array.from({ length: many }, (_, n) => edgeBox(edge, from + n * step, from + (n + 1) * step, deep)); });
  });
  /** Which way a block that slopes does, of the three it faces. */
  const slopeOf = b => b.axis === 1 ? 2 : 0;
  /** Whether a block is thin and slopes, as the slats of a roof do. */
  const isSlat = b => { const rise = Math.abs(b.ways[slopeOf(b)][1]); return b.axis > 0 && rise >= HOLD.SLOPES[0] && rise <= HOLD.SLOPES[1] && b.h[1] <= HOLD.THIN; };
  /** Boxes that are not turned, for bodies, in place of a block that is: the middle of each, and half its size. A slat is a flight of them, so that one stands about where it is drawn. */
  const standIns = b => {
    if (!isSlat(b)) return [[b.p, roughHalf(b)]]; const { p, h, ways } = b, along = slopeOf(b), way = ways[along], rise = Math.abs(way[1]);
    const many = Math.ceil(2 * h[along] * rise / HOLD.STEP), half = h[along] / many, size = [h[0], half * rise + h[1] / 2, h[2]]; size[along] = half * Math.hypot(way[0], way[2]);
    return Array.from({ length: many }, (_, n) => [p.map((v, q) => v + way[q] * (2 * n + 1 - many) * half), size]);
  };
  /** Half the size of a box that is not turned in place of a block that is. */
  const roughHalf = ({ turn, axis, h, far }) => { const t = Math.abs(turn), [x, y, z] = h; return axis ? [x, t > .3 ? Math.max(y, Math.min(x, z, .42) * Math.sin(t) * .9) : y, z] : t > .5 ? [far[0] * .86, y, far[2] * .86] : h; };
  /** What the climber can stand on and hold of some blocks, as `Ground.addBoxes` takes it: a box for each that is solid, or several for a slat. Those of a turned one are only roughly where it is, and are for bodies; its edges are told apart, and so are those of whatever has a twin. One that is for hands only and turned has no box but its edges. */
  const boxes = (blocks, at, beside, twinsOf) => {
    const all = [], put = ([x0, y0, z0, x1, y1, z1, how]) => all.push(at[0] + x0, at[1] + y0, at[2] + z0, at[0] + x1, at[1] + y1, at[2] + z1, how);
    for (const b of blocks) {
      const same = twinsOf(b), solid = b.solid || same.find(twin => twin.solid)?.solid; if (!solid) continue;
      const askew = isAskew(b), isTold = askew || same.length > 0;
      if (b.solid && !(isTold && solid === HANDS)) for (const [mid, half] of askew ? standIns(b) : [[b.p, b.h]]) put([...mid.map((v, k) => v - half[k]), ...mid.map((v, k) => v + half[k]), askew ? isSlat(b) ? HOLD.SLAT : HOLD.ROUGH : isTold ? HOLD.NONE : solid]);
      if (isTold && solid !== HOLD.NONE) edgeBoxes(b, beside(b)).forEach(put);
    }
    return new Float64Array(all);
  };
  /** Blocks sorted into squares, each to be drawn with one call. `list` has the biggest first, about the point `at`. */
  const squares = (list, SQUARE, at) => {
    const all = []; for (let i = 0; i < list.length; i += BLOCK.n) all.push(drawn(list, i)); const beside = besides(all), twinsOf = twins(all), by = new Map();
    all.forEach((b, i) => { const k = Math.floor(b.p[0] / SQUARE) + ',' + Math.floor(b.p[2] / SQUARE), l = by.get(k); if (l) l.push(i); else by.set(k, [i]); });
    return [...by.values()].map(own => {
      const a = new Float32Array(own.length * BLOCK.n), lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; let some = 0, few = 0;
      own.forEach((k, i) => { a.set(list.subarray(k * BLOCK.n, (k + 1) * BLOCK.n), i * BLOCK.n); const { p, h, far } = all[k]; for (let q = 0; q < 3; q++) { lo[q] = Math.min(lo[q], p[q] - far[q]); hi[q] = Math.max(hi[q], p[q] + far[q]); } const [wide, high] = [...h].sort((x, y) => y - x); if (wide * high > .035) some = i + 1; if (wide * high > .5) few = i + 1; });
      return { a, at, lo, hi, all: own.length, some, few, solid: boxes(own.map(k => all[k]), at, beside, twinsOf) };
    });
  };
  /** Directions as four bytes each, which is as much as an eye can tell. */
  const small = n => { const o = new Int8Array(n.length / 3 * 4); for (let i = 0, k = 0; i < n.length; i += 3, k += 4) for (let q = 0; q < 3; q++) o[k + q] = Math.round(n[i + q] * 127); return o; };
  /** Boxes, seven numbers each, put where they are in the world. */
  const placed = (b, x, z) => { const o = Float64Array.from(b); for (let i = 0; i < o.length; i += 7) { o[i] += x; o[i + 3] += x; o[i + 2] += z; o[i + 5] += z; } return o; };
  /** Panes of glass with a light behind them: where, and what colour. */
  const panes = b => { const o = []; for (let i = 0; i < b.length; i += BLOCK.n) if (b[i + BLOCK.glow] >= 1 && unpack(b[i + BLOCK.kind]).mat === GLASS) o.push([b[i], b[i + 1], b[i + 2], b[i + BLOCK.r], b[i + BLOCK.g], b[i + BLOCK.b]]); return o; };
  return { ball, creased, plant, stands, squares, panes, small, placed, unpack, REACH };
};
const { unpack, REACH } = shaping(SHARED); // REACH: how far, in metres, a limb may join from the foot of its plant
