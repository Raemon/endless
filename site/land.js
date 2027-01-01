// The country itself, streamed in ever larger squares out to the horizon, with its plants; and what the ground is like, which the squares know.
const CH = 96, CELLS = 48, CORNERS = CELLS + 1; // the closest squares of ground: metres to a side; and of every square, cells to a side, and corners

/* ---- Streaming: a square splits into four as you come near. A square stays up until what replaces it is ready. ---- */
const nodes = new Map(), kinds = new Map(); let inflight = 0, trunks = [], trunkAt = '', trunkDue = false;
/** The name of the stretch of land that a spot is in, for whoever shares out the work. */
const homeOf = (x, z) => floor(x / 256) + ':' + floor(z / 256);
const nid = (l, x, z) => l + ':' + x + ':' + z, side = l => CH * 2 ** l;
const away = (l, x, z) => { const s = side(l), dx = max(x * s - me.x, 0, me.x - (x + 1) * s), dz = max(z * s - me.z, 0, me.z - (z + 1) * s); return hypot(dx, dz); };
const splits = (l, x, z, slack = 1) => l > 0 && away(l, x, z) < side(l) * (l === 1 ? .6 * Q.trees : 1.1 * Q.land) * slack; // the closest squares have real trees in them
const SOON = 1.25; // what a square splits into is fetched this much before it is needed, so that it is there by then
let want = [], bareGround = 0; // and how far off the nearest square is that is not yet there as it should be, plants and all
function survey() {
  want = []; bareGround = Infinity; const isArriving = Veil.isDown, seen = new Set(), T = Q.view - 1, s = side(T), cx = floor(me.x / s), cz = floor(me.z / s), roots = [];
  const visit = (l, x, z, early = false) => { const k = nid(l, x, z); seen.add(k); const n = nodes.get(k); const d = away(l, x, z), isLeaf = !splits(l, x, z); if (isLeaf && !n?.isSet && !early) bareGround = min(bareGround, d);
    // whoever has just arrived sees no further than what has come: for them what is nearest comes first, as it is to be seen, and the wider squares that stand in for it from afar come last
    if (!n) want.push({ l, x, z, k, p: isArriving ? (isLeaf && !early ? d / 100 : 100 + d / side(l)) : d / side(l) - l * .9 + (l === 0 && d <= CH / 2 ? -9 : 0) + (early ? 2 : 0) });
    if (!isLeaf || !isArriving && splits(l, x, z, SOON)) for (let q = 0; q < 4; q++) visit(l - 1, x * 2 + (q & 1), z * 2 + (q >> 1), early || isLeaf); };
  for (let i = -1; i <= 1; i++) for (let j = -1; j <= 1; j++) { roots.push([cx + i, cz + j]); visit(T, cx + i, cz + j); }
  want.sort((a, b) => a.p - b.p);
  const up = new Set(), full = (l, x, z) => { const n = nodes.get(nid(l, x, z)); return !!(n && n.g); };
  const kids = (l, x, z, f) => { for (let q = 0; q < 4; q++) if (!f(l - 1, x * 2 + (q & 1), z * 2 + (q >> 1))) return false; return true; };
  const ready = (l, x, z) => splits(l, x, z) ? kids(l, x, z, ready) || full(l, x, z) : full(l, x, z);
  const show = (l, x, z) => { if (splits(l, x, z)) { if (kids(l, x, z, ready) || !full(l, x, z)) kids(l, x, z, (a, b, c) => (show(a, b, c), true)); else up.add(nid(l, x, z)); } else if (full(l, x, z)) up.add(nid(l, x, z)); else if (l > 0 && kids(l, x, z, full)) kids(l, x, z, (a, b, c) => (up.add(nid(a, b, c)), true)); };
  roots.forEach(([x, z]) => show(T, x, z));
  for (const [k, n] of nodes) { if (n.g && n.g.visible !== up.has(k)) { n.g.visible = !n.g.visible; for (const q of n.in) q.v.due = true; } if (!seen.has(k) && !up.has(k) && !n.busy) { fell(n); nodes.delete(k); } }
}
function fell(n) { if (!n.g) return; lies[n.l].delete(lieAt(n.x, n.z)); under = null; releasePlants(n); drop(n.g); n.g = null; if (n.l === 0) trunkDue = true; }
/** Lets go of a square's plants. */
function releasePlants(n) {
  for (const q of n.in) { q.v.of.delete(q); q.v.due = true; }
  for (const s of n.uses) { s.uses--; if (!n.l) s.near--; }
  for (const e of n.worn) e.uses--;
  Object.assign(n, { in: [], uses: [], worn: [] });
}
const surveying = every(.25);
function stream(now) { if (now) surveying.now(); if (surveying()) survey(); while (want.length && inflight < Gen.size() * 2) load(want.shift()); for (let i = now ? 9 : Veil.isDown ? 4 : 2; i-- && queue.length;) pose(queue.shift()); for (const v of groves.values()) if (v.due) sow(v); }
async function load({ l, x, z, k, p }) {
  if (nodes.has(k)) return; const n = { l, x, z, busy: true, isSet: false, p, g: null, uses: [], worn: [], in: [] }, s = side(l); nodes.set(k, n); inflight++;
  const r = await hereabouts(Gen.wish({ op: 'chunk', args: [x, z, s, CELLS, l], rank: p, home: homeOf(x * s, z * s), ofLand: true })); inflight--; n.busy = false; if (nodes.get(k) !== n) return;
  const g = landGeom(r, 3);
  const grp = new THREE.Group(), m = new THREE.Mesh(g, M.land); m.receiveShadow = l < 4; m.castShadow = l < 4; grp.add(still(m));
  if (r.pool) { const w = new THREE.BufferGeometry(), b = new THREE.InterleavedBuffer(r.water, 6); w.setAttribute('position', new THREE.InterleavedBufferAttribute(b, 3, 0)); w.setAttribute('aD', new THREE.InterleavedBufferAttribute(b, 3, 3)); w.setIndex(new THREE.BufferAttribute(r.widx, 1)); w.boundingSphere = ballOf(r.pool); const q = new THREE.Mesh(w, waterMat); q.renderOrder = 2; grp.add(still(q)); }
  n.stands = r.stands; grp.visible = false; still(put(grp, x * s, 0, z * s)); n.g = grp; lies[l].set(lieAt(x, z), { x: x * s, z: z * s, step: s / CELLS, h: r.pos, lie: r.lie, mat: r.mat }); surveying.now(); plant(n); if (l === 0) trunkDue = true;
}
/* Plants belong to the square they stand on: real trees up close, their portraits beyond. */
function kindOf(i, j, slot, one, p = -1) { const k = `${i},${j},${slot},${one}`; let s = kinds.get(k); if (!s) { kinds.set(k, s = { uses: 0, near: 0, k, i, j, slot, one, p, kin: slot < 3 ? 0 : floor(one / SHARED.EACH) }); s.ready = grown(s); } return s; }
/** Grows it with as much leaf as is asked for now. Its picture, if it has one, stays: it is the same plant. */
async function grown(s) { const share = s.share = leafShare(), r = await Gen.wish({ op: 'species', args: [s.i, s.j, s.slot, s.one, share], rank: s.p }); if (s.share !== share) return s.ready; const old = s.geo; s.geo = leafGeom(r); s.mean = r.mean; s.r = r.radius; s.bare = r.bare; s.called = r.called; s.top = r.hi[1]; if (old) { for (const v of groves.values()) if (v.s === s && v.im) { uproot(v); v.im = null; v.room = 0; v.due = true; } old.dispose(); } return s; }
/** The setting for trees has changed: those in sight are grown again, and stand as they were until they have been. */
function regrow() { surveying.now(); const share = leafShare(); for (const s of kinds.values()) if (s.slot < 5 && s.share !== share) s.ready = grown(s); }
/** Resolves when a plant can be drawn: up close with its leaves, further off as its picture. */
async function readyToDraw(s, near) {
  await s.ready;
  if (near) await s.leaf?.ready; else if (!s.pic) await posed(s);
}
const leavesOf = s => s.slot < 5 ? sheets.of(s.i, s.j, s.slot, s.kin, true, s.p) : null;
async function plant(n) {
  const { stands } = n, near = !n.l;
  const coming = stands.map(d => { // all are asked for at once
    const s = d.kind = kindOf(d.i, d.j, d.slot, d.one, n.p); s.uses++; n.uses.push(s);
    if (near) { s.near++; const leaf = s.leaf = leavesOf(s); if (leaf) { leaf.uses++; n.worn.push(leaf); } }
    return readyToDraw(s, near);
  });
  for (const [i, d] of stands.entries()) {
    await coming[i]; if (!n.g || n.stands !== stands) return; // gone, or planted again
    const s = d.kind, v = near ? nearGrove(s, n.x >> 1, n.z >> 1) : farGrove(min(n.l, 3)), q = { n, d, v }; v.of.add(q); v.due = true; n.in.push(q);
  }
  n.isSet = true; if (Veil.isDown) surveying.now();
  if (kinds.size > 130) for (const [k, s] of kinds) if (s.uses <= 0 && s.geo && !s.posing) { if (s.pic) album.free(s.pic); s.geo.dispose(); kinds.delete(k); }
}
/* Pictures wait their turn, and are taken one or two to a frame. Once taken, a plant nobody is near need not be on the card. */
const queue = [], posed = s => s.posing ||= new Promise(ok => queue.push({ s, ok }));
async function pose({ s, ok }) { let e; do { e = sheets.of(s.i, s.j, s.slot, s.kin, false, s.p); await e.ready; } while (e.layer < 0); s.pic = album.take(R, s.slot, s.geo, s.mean, e.layer); s.posing = null; if (!s.near) s.geo.dispose(); ok(); }
/* Plants of many squares are drawn with one call. Up close a grove is one kind, on the four squares that come and go together; further off it is a whole band of distance,
   pictures of every kind at once. When its squares change, a grove is sown again. */
const groves = new Map();
const groveOf = (k, make) => { let v = groves.get(k); if (!v) groves.set(k, v = { k, of: new Set(), due: true, room: 0, im: null, ...make() }); return v; };
const nearGrove = (s, x, z) => groveOf(`${s.k}|${x}|${z}`, () => ({ s, x, z }));
const farGrove = band => groveOf('far' + band, () => ({ band }));
/** Trees that far off throw shadows near enough to matter only when the light is low. */
let lowLight = false; const shade = v => { if (v.im && v.band) castsIn(v.im, ...lowLight ? [0, 1, 2] : v.band < 2 ? [1, 2] : [2]); }, dim = low => { if (low === lowLight) return; lowLight = low; groves.forEach(shade); };
function sow(v) {
  v.due = false; if (!v.of.size) { groves.delete(v.k); if (v.im) uproot(v); return; }
  let n = 0; for (const { n: q, d } of v.of) if (q.g.visible) n += d.n; if (n > v.room) widen(v, n); if (!v.im) return; v.im.visible = n > 0; if (!n) return;
  if (v.s) {
    const m = v.im.instanceMatrix, a = m.array, w = v.im.geometry.attributes.own, c = w.array, sheet = v.s.leaf ? v.s.leaf.layer : -1; let o = 0, lo = 1e9, hi = -1e9;
    for (const { n: q, d } of v.of) if (q.g.visible) { const x = q.g.position.x, z = q.g.position.z; c.set(d.own, o / 4); for (let i = o / 4 + 3, e = i + d.own.length; i < e; i += 4) c[i] = sheet; a.set(d.at, o); for (let i = o, e = o += d.at.length; i < e; i += 16) { a[i + 12] += x; a[i + 14] += z; } lo = min(lo, d.lo); hi = max(hi, d.hi + v.s.top * d.big); }
    v.im.count = n; m.clearUpdateRanges(); m.addUpdateRange(0, o); m.needsUpdate = true; w.clearUpdateRanges(); w.addUpdateRange(0, o / 4); w.needsUpdate = true; v.im.boundingSphere.center.set((v.x * 2 + 1) * CH - org.x, (lo + hi) / 2, (v.z * 2 + 1) * CH - org.z); v.im.boundingSphere.radius = hypot(CH * 1.42, (hi - lo) / 2) + 12; return;
  }
  const g = v.im.geometry, b = g.attributes.at.data, a = b.array; let o = 0;
  for (const { n: q, d } of v.of) if (q.g.visible) { const x = q.g.position.x, z = q.g.position.z, p = d.at, r = d.own, [c, w, h, y] = d.kind.pic; for (let i = 0; i < p.length; i += 4, o += 12) { a[o] = p[i] + x; a[o + 1] = p[i + 1]; a[o + 2] = p[i + 2] + z; a[o + 3] = p[i + 3]; a[o + 4] = c; a[o + 5] = w; a[o + 6] = h; a[o + 7] = y; a[o + 8] = r[i]; a[o + 9] = r[i + 1]; a[o + 10] = r[i + 2]; a[o + 11] = r[i + 3]; } }
  b.clearUpdateRanges(); b.addUpdateRange(0, o); b.needsUpdate = true; g.instanceCount = n;
}
const uproot = v => { drop(v.im); };
/** Makes room in a grove for `n` plants and some to spare. */
function widen(v, n) {
  const was = v.im; v.room = ceil(n * 1.3) + 4;
  if (v.s) { if (was) uproot(v); const im = v.im = still(new THREE.InstancedMesh(twin(v.s.geo, { own: perInstance(v.room) }), M.leaf, v.room)); im.boundingSphere = new THREE.Sphere(); im.castShadow = v.s.slot !== 4; im.receiveShadow = true; im.customDepthMaterial = M.leafShadow; thinShadow(im, v.s.geo.userData.few); if (v.s.slot > 2) castsIn(im, 0, 1); scene.add(im); return; }
  const g = twin(farQuad, fours(new Float32Array(v.room * 12), 'at', 'pic', 'own'), new THREE.InstancedBufferGeometry());
  if (was) { letGo(was.geometry); was.geometry = g; return; } const im = v.im = still(new THREE.Mesh(g, M.far)); im.customDepthMaterial = M.farShadow; im.frustumCulled = false; im.castShadow = v.band < 3; im.receiveShadow = v.band < 2; shade(v); scene.add(im);
}
function gatherTrunks() {
  const k = floor(me.x / 24) + ',' + floor(me.z / 24); if (k === trunkAt && !trunkDue) return; trunkAt = k; trunkDue = false; trunks = [];
  for (const n of nodes.values()) { if (n.l || !n.g || away(0, n.x, n.z) > 40) continue; const ox = n.x * CH, oz = n.z * CH; for (const { spots: p, slot, kind: s } of n.stands) { if (!p) continue; if (!s?.geo) { trunkDue = true; continue; } const rock = slot === 5; for (let q = 0; q < p.length; q += 4) { const x = ox + p[q], y = p[q + 1], z = oz + p[q + 2], size = p[q + 3]; if (abs(x - me.x) > 60 || abs(z - me.z) > 60 || (rock && size < .5)) continue; trunks.push(x, z, rock ? .82 * size : (s.r + .08) * size, y + (rock ? .62 * size : 9), y - (rock ? 1 : 0)); } } }
}

let patchAt = null, patchBusy = false;
const patchMoved = () => { if (patchAt) U.uPatch.value.set(patchAt.x - org.x, patchAt.z - org.z, 2, patchAt.n); };
/** What is in a part of it, `w` by `l` cells from corner `i`, `j`, put where it belongs among the `n` by `n` of the whole. */
const inlay = (to, n, from, i, j, w, l) => { for (let r = 0; r < l; r++) to.set(from.subarray(r * w * 4, (r + 1) * w * 4), ((j + r) * n + i) * 4); };
/** Keeps it about the walker. What is still of use of the last one is kept, and only what is new along two of its sides is asked for. */
async function patch() {
  const n = PN, x = floor(me.x / 2) * 2 - n, z = floor(me.z / 2) * 2 - n, last = patchAt?.n === n ? patchAt : null; if (patchBusy || (last && hypot(last.x - x, last.z - z) < 9)) return;
  const reach = told, was = last?.reach === reach ? last : null; // grass gives way to the haunted wood
  const u = was ? (x - was.x) / 2 : n, v = was ? (z - was.z) / 2 : n, w = abs(u), l = abs(v), isNew = w >= n || l >= n, a = new Float32Array(n * n * 4), b = new Float32Array(n * n * 4); patchBusy = true;
  const ask = async (i, j, w, l) => { if (!w || !l) return; const r = await Gen.wish({ op: 'patch', args: [x + i * 2, z + j * 2, 2, w, l], home: homeOf(me.x, me.z) }); inlay(a, n, r.a, i, j, w, l); inlay(b, n, r.b, i, j, w, l); };
  if (!isNew) for (const [to, from] of [[a, was.a], [b, was.b]]) for (let r = max(0, -v); r < n - max(0, v); r++) { const q = ((r + v) * n + max(0, u)) * 4; to.set(from.subarray(q, q + (n - w) * 4), (r * n + max(0, -u)) * 4); }
  await hereabouts(isNew ? ask(0, 0, n, n) : Promise.all([ask(u > 0 ? n - w : 0, 0, w, n), ask(0, v > 0 ? n - l : 0, n, l)])); patchBusy = false;
  for (const [u, a_] of [[U.uPatchA, a], [U.uPatchB, b]]) { if (u.value?.image.width !== n) { u.value?.dispose(); u.value = new THREE.DataTexture(a_, n, n, THREE.RGBAFormat, THREE.FloatType); } const t = u.value; t.image.data = a_; t.needsUpdate = true; }
  patchAt = { x, z, n, a, b, reach }; patchMoved();
}
const { LIE } = SHARED;
/* ---- What the ground is like. The squares already here know: the generator filled them in when it built them. Asking it again on this thread is for where there
   is no square yet, and is slow: it may have to found a town first. ---- */
const lies = Array.from({ length: KNOBS.view[2] }, () => new Map()), lieAt = (x, z) => x * 67108864 + z; let under = null;
/** The finest square over a spot, from level `from` to level `to`. */
const lieOf = (x, z, from, to) => { if (under && !from && x >= under.x && z >= under.z && x < under.x + CH && z < under.z + CH) return under; for (let l = from; l <= to; l++) { const s = side(l), q = lies[l].get(lieAt(floor(x / s), floor(z / s))); if (q) { if (!l) under = q; return q; } } return null; };
/** Height within a square, on the very triangles that are drawn. */
const heightIn = (q, x, z) => { const h = q.h, a = min(CELLS - 1, floor((x - q.x) / q.step)), b = min(CELLS - 1, floor((z - q.z) / q.step)), u = (x - q.x) / q.step - a, v = (z - q.z) / q.step - b, i = (a * CORNERS + b) * 3 + 1, k = h[i + CORNERS * 3], j = h[i + 3]; if (u + v < 1) { const o = h[i]; return o + u * (k - o) + v * (j - o); } const o = h[i + CORNERS * 3 + 3]; return o + (1 - u) * (j - o) + (1 - v) * (k - o); };
const hc = new Map(); const hp = (x, z) => { const k = x * 4194304 + z; let h = hc.get(k); if (h === undefined) { if (hc.size > 9000) hc.clear(); hc.set(k, h = Gen.now.height(x, z)); } return h; };
/** Height of the ground as it is drawn close by. */
function groundH(x, z) { const t = lieOf(x, z, 0, 0); if (t) return heightIn(t, x, z); const a = floor(x / 2) * 2, b = floor(z / 2) * 2, u = (x - a) / 2, v = (z - b) / 2, p = hp(a + 2, b), q = hp(a, b + 2); if (u + v < 1) { const o = hp(a, b); return o + u * (p - o) + v * (q - o); } const o = hp(a + 2, b + 2); return o + (1 - u) * (q - o) + (1 - v) * (p - o); }
/** The same from however far: as fine as what has been loaded there. */
const farH = (x, z) => { const t = lieOf(x, z, 0, Q.view - 1); return t ? heightIn(t, x, z) : Gen.now.rough(x, z); };
/** Where the water's surface is, or -999 on dry land. */
function waterH(x, z) {
  const t = lieOf(x, z, 0, 2); return t ? waterIn(t, x, z) : Gen.now.water(x, z);
}
function waterIn(t, x, z) {
  const w = t.lie, a = min(CELLS - 1, floor((x - t.x) / t.step)), b = min(CELLS - 1, floor((z - t.z) / t.step)), u = (x - t.x) / t.step - a, v = (z - t.z) / t.step - b, i = (a * CORNERS + b) * LIE.n + LIE.level, row = CORNERS * LIE.n, A = w[i], B = w[i + LIE.n], C = w[i + row], D = w[i + row + LIE.n], top = max(A, B, C, D);
  if (top < -900) return -999; let sum = 0, all = 0; const add = (l, k) => { if (l > top - 2 && (l !== 0 || top === 0)) { sum += l * k; all += k; } }; add(A, (1 - u) * (1 - v)); add(B, (1 - u) * v); add(C, u * (1 - v)); add(D, u * v); const l = all > 1e-6 ? sum / all : top; // a corner on dry land says 0, the sea's level
  return heightIn(t, x, z) < l ? l : -999;
}
/** What a spot is like, for weather and animals: height, water level, metres to water, flow, temperature, woods, slope and which way it falls. */
function spotAt(x, z) {
  const t = lieOf(x, z, 0, 2); if (!t) return Gen.now.spot(x, z); const w = t.lie, i = (round((x - t.x) / t.step) * CORNERS + round((z - t.z) / t.step)) * LIE.n, h = heightIn(t, x, z), dx = (h - farH(x + 4, z)) / 4, dz = (h - farH(x, z + 4)) / 4;
  return { h, level: w[i + LIE.level], bank: w[i + LIE.bank], fx: w[i + LIE.fx], fz: w[i + LIE.fz], temp: w[i + LIE.temp], woods: w[i + LIE.woods], hole: !!w[i + LIE.hole], slope: hypot(dx, dz), dx, dz };
}
/** Ground or water surface, whichever is higher. */
const surf = (x, z) => max(groundH(x, z), waterH(x, z));
/** Looks about a place, from `near` metres off to so many `more`, for a spot that will do: `ok` is told what the squares say of each. A few tries, and then nothing. `way` and `spread` keep to one side. */
function scout(tries, x, z, near, more, ok, way = 0, spread = 2 * PI) { while (tries--) { const a = way + (random() - .5) * spread, d = near + random() * more, u = x + sin(a) * d, v = z + cos(a) * d, q = spotAt(u, v); q.x = u; q.z = v; if (ok(q)) return q; } return null; }
/** Whether a spot is dry by so much, no steeper than so, and not in too thick a wood. */
const isOpen = (q, dry, steep, woods = 2) => q.h > q.level + dry && q.slope < steep && q.woods < woods && !q.hole;
/** Calls `f` for each trunk or boulder that a round thing at `p` has run into: the way out of it, how far, and between what heights it stands. */
function bumped(p, r, f) { for (let i = 0; i < trunks.length; i += 5) { const dx = p.x - trunks[i], most = trunks[i + 2] + r; if (dx > most || dx < -most) continue; const dz = p.z - trunks[i + 1], d = hypot(dx, dz); if (d < most && d > .001) f(dx / d, dz / d, most - d, trunks[i + 4], trunks[i + 3]); } }
onLeaving(() => { for (const n of nodes.values()) fell(n); nodes.clear(); want = []; inflight = 0; trunks = []; trunkDue = true; patchAt = null; patchBusy = false; hc.clear(); bareGround = 0; surveying.now(); }, true);
