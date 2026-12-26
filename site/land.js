// The stage: renderer, light rig, and the country itself, streamed in ever larger squares out to the horizon.
const $ = i => document.getElementById(i), { sin, cos, abs, min, max, hypot, PI, floor, round, atan2, exp, random, sqrt, ceil } = Math;
const clamp = (x, a, b) => min(b, max(a, x)), mix = (a, b, t) => a + (b - a) * t, smooth = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const pick = a => a[floor(random() * a.length)], angTo = (a, b) => atan2(sin(b - a), cos(b - a)), calm = matchMedia('(prefers-reduced-motion:reduce)').matches;
const CH = 96, CELL = 210;
document.body.classList.toggle('touch', touch);

const cv = $('view'), R = new THREE.WebGLRenderer({ canvas: cv, antialias: false, powerPreference: 'high-performance' });
R.shadowMap.enabled = true; R.shadowMap.type = THREE.PCFShadowMap; R.outputColorSpace = THREE.LinearSRGBColorSpace; R.info.autoReset = false;
const scene = new THREE.Scene(), cam = new THREE.PerspectiveCamera(60, 1, .07, 9000);
cam.rotation.order = 'YXZ'; scene.add(cam);
const span = [0, 0, 0], lamps = span.map((_, i) => { const l = new THREE.DirectionalLight(0xffffff, 1); l.castShadow = true; l.shadow.autoUpdate = false; Object.assign(l.shadow.camera, { near: 1, far: i === 2 ? 3000 : 900 }); scene.add(l, l.target); return l; });
function shades() {
  const n = min([1024, 2048, 4096, 4096][Q.shadow], R.capabilities.maxTextureSize); U.uTexel.value = 1 / n; U.uSoft.value = Q.shadow > 2 ? 2 : 1;
  lamps.forEach((l, i) => { const r = span[i] = [26, 105, 620][i] * Q.shade, s = l.shadow; Object.assign(s.camera, { left: -r, right: r, top: r, bottom: -r }).updateProjectionMatrix(); if (s.mapSize.x !== n) { s.mapSize.set(n, n); s.map?.dispose(); s.map = null; } l.due = s.needsUpdate = true; });
}
shades();
/* Which of the three shadow maps a thing is drawn into. Unless told, all of them; the widest shows nothing smaller than a tree. */
const SEEN = 32, castsIn = (o, ...maps) => { o.layers.mask = maps.reduce((m, i) => m | 2 << i, SEEN); return o; }; cam.layers.mask = 1 | SEEN;
{ const draw = R.shadowMap.render; R.shadowMap.render = (lights, sc, c) => { const was = c.layers.mask; for (const l of lights) if (l.shadow.needsUpdate) { c.layers.mask = 1 | 2 << lamps.indexOf(l); draw.call(R.shadowMap, [l], sc, c); } c.layers.mask = was; }; }
/** For what never moves within its parent: three.js need not work out its place again every frame. */
const still = o => { o.updateMatrix(); o.matrixAutoUpdate = false; return o; };
scene.add(sky, Air.o);
const PLOTS = [[76000, 32, 0], [80000, 88, 11], [60000, 184, 34]], grass = [makeGrass(.5, .012), makeGrass(.56, .026), makeGrass(.62, .06)]; scene.add(...grass); // blades, metres across, and the hole for the ring inside
let PN = 96; // the grass's map of the ground is this many cells across, two metres each
const mow = () => { const d = Q.meadow; PLOTS.forEach(([n, L, hole], i) => grass[i].mow(round(n * Q.grass * d * d), L * d, hole * d)); PN = d > 1 ? 2 * ceil(d * 46 + 2) : 96; }; mow();
let lens = 58; // the field of view up and down, before running widens it
/** As sharp as asked for, short of what would fill a graphics card. */
const size = () => { const w = innerWidth, h = innerHeight, ratio = min(Q.scale * (devicePixelRatio || 1), sqrt((touch ? 6e6 : 17e6) / (w * h)), R.capabilities.maxTextureSize / max(w, h)); R.setPixelRatio(ratio); R.setSize(w, h, false); cam.aspect = w / h; cam.fov = lens = Q.fov + (w < h ? 16 : 0); cam.updateProjectionMatrix(); Film.size(w * ratio, h * ratio); const px = h * ratio * .5 / Math.tan(cam.fov * PI / 360); Air.u.uPx.value = px; puffMat.uniforms.px.value = px; };
addEventListener('resize', () => due.add(redraw)); size();
/** How far the eye can see: past the last squares. */
const horizon = () => { cam.far = 9000 * 2 ** max(-1, Q.view - 7); cam.updateProjectionMatrix(); }; horizon();

/* ---- Where things are. Positions are absolute doubles; the scene is drawn relative to a moving origin so far away is as crisp as near. ---- */
const org = { x: 0, z: 0 }, placed = new Set(), slid = new Matrix4();
const me = { x: 0, y: 20, z: 13, vx: 0, vy: 0, vz: 0, yaw: 0, pitch: .02, ground: true, sit: 0, size: 1, eye: 1.7, bob: 0, ride: null, water: false };
const put = (o, x, y, z, parent = scene) => { o.userData.a = [x, z]; o.position.set(x - org.x, y, z - org.z); placed.add(o); parent.add(o); return o; };
const shift = (o, x, z) => { o.userData.a[0] = x; o.userData.a[1] = z; o.position.x = x - org.x; o.position.z = z - org.z; };
const drop = o => { placed.delete(o); o.removeFromParent(); };
const wrapTo = (v, n) => ((v % n) + n) % n;
/** Moves the origin of the scene. Someone who only `walked` over the line should not notice. */
function rebase(x, z, walked) {
  const wasX = org.x, wasZ = org.z; org.x = round(x / 96) * 96; org.z = round(z / 96) * 96; const dx = wasX - org.x, dz = wasZ - org.z;
  for (const o of placed) { o.position.set(o.userData.a[0] - org.x, o.position.y, o.userData.a[1] - org.z); if (!o.matrixAutoUpdate) o.updateMatrix(); }
  U.uOrg.value.set(wrapTo(org.x, 3072 * 44), wrapTo(org.z, 3072 * 44)); if (patchAt) U.uPatch.value.set(patchAt.x - org.x, patchAt.z - org.z, 2, patchAt.n); for (const v of groves.values()) v.due = true;
  lamps.forEach(l => { if (!walked) l.due = true; l.shadow.matrix.multiply(slid.makeTranslation(-dx, 0, -dz)); }); // the shadows already drawn are still right, only somewhere else
}

/* ---- Streaming: a square splits into four as you come near. A square stays up until what replaces it is ready. ---- */
const nodes = new Map(), kinds = new Map(); let epoch = 0, inflight = 0, trunks = [], trunkAt = '', trunkDue = false;
const nid = (l, x, z) => l + ':' + x + ':' + z, side = l => CH * 2 ** l;
const away = (l, x, z) => { const s = side(l), dx = max(x * s - me.x, 0, me.x - (x + 1) * s), dz = max(z * s - me.z, 0, me.z - (z + 1) * s); return hypot(dx, dz); };
const splits = (l, x, z) => l > 0 && away(l, x, z) < side(l) * (l === 1 ? .6 * Q.trees : 1.1 * Q.land); // the closest squares have real trees in them
let want = [];
function survey() {
  want = []; const seen = new Set(), T = Q.view - 1, s = side(T), cx = floor(me.x / s), cz = floor(me.z / s), roots = [];
  const visit = (l, x, z) => { const k = nid(l, x, z); seen.add(k); const n = nodes.get(k); if (!n) want.push({ l, x, z, k, p: away(l, x, z) / side(l) - l * .9 + (l === 0 && away(0, x, z) < 40 ? -9 : 0) }); if (splits(l, x, z)) for (let q = 0; q < 4; q++) visit(l - 1, x * 2 + (q & 1), z * 2 + (q >> 1)); };
  for (let i = -1; i <= 1; i++) for (let j = -1; j <= 1; j++) { roots.push([cx + i, cz + j]); visit(T, cx + i, cz + j); }
  want.sort((a, b) => a.p - b.p);
  const up = new Set(), full = (l, x, z) => { const n = nodes.get(nid(l, x, z)); return !!(n && n.g); };
  const kids = (l, x, z, f) => { for (let q = 0; q < 4; q++) if (!f(l - 1, x * 2 + (q & 1), z * 2 + (q >> 1))) return false; return true; };
  const ready = (l, x, z) => splits(l, x, z) ? kids(l, x, z, ready) || full(l, x, z) : full(l, x, z);
  const show = (l, x, z) => { if (splits(l, x, z)) { if (kids(l, x, z, ready) || !full(l, x, z)) kids(l, x, z, (a, b, c) => (show(a, b, c), true)); else up.add(nid(l, x, z)); } else if (full(l, x, z)) up.add(nid(l, x, z)); else if (l > 0 && kids(l, x, z, full)) kids(l, x, z, (a, b, c) => (up.add(nid(a, b, c)), true)); };
  roots.forEach(([x, z]) => show(T, x, z));
  for (const [k, n] of nodes) { if (n.g && n.g.visible !== up.has(k)) { n.g.visible = !n.g.visible; for (const q of n.in) q.v.due = true; } if (!seen.has(k) && !up.has(k) && !n.busy) { fell(n); nodes.delete(k); } }
}
function fell(n) { if (!n.g) return; lies[n.l].delete(lieAt(n.x, n.z)); here = null; for (const q of n.in) { q.v.of.delete(q); q.v.due = true; } n.in = []; for (const b of n.blocks) { b.mesh.removeFromParent(); softly(b); } n.blocks = []; drop(n.g); n.g.traverse(o => o.geometry?.dispose()); for (const s of n.uses) { s.uses--; if (!n.l) s.near--; } for (const e of n.worn) e.uses--; n.uses = []; n.worn = []; n.g = null; if (n.l === 0) trunkDue = true; }
let surveyT = 0;
function stream(now) { if (now || time > surveyT) { surveyT = time + .25; survey(); } while (want.length && inflight < Gen.size() * 2) load(want.shift()); for (let i = now ? 9 : 2; i-- && queue.length;) pose(queue.shift()); for (const v of groves.values()) if (v.due) sow(v); }
async function load({ l, x, z, k }) {
  if (nodes.has(k)) return; const n = { l, x, z, busy: true, g: null, uses: [], worn: [], in: [], blocks: [] }, e = epoch, s = side(l); nodes.set(k, n); inflight++;
  const r = await Gen.ask('chunk', x, z, s, 48, l); inflight--; n.busy = false; if (e !== epoch || nodes.get(k) !== n) return;
  const g = new THREE.BufferGeometry(), at = (name, a, c, o, norm) => a.setAttribute(name, new THREE.InterleavedBufferAttribute(o, 4, c, norm)), ib = new THREE.InterleavedBuffer(r.mat, 16);
  g.setAttribute('position', new THREE.BufferAttribute(r.pos, 3)); g.setAttribute('normal', new THREE.BufferAttribute(r.nor, 3)); at('aG', g, 0, ib, true); at('aR', g, 4, ib, true); at('aM', g, 8, ib, true); at('aL', g, 12, ib, true); g.setIndex(new THREE.BufferAttribute(r.idx, 1)); g.boundingSphere = ballOf(r.ball);
  const grp = new THREE.Group(), m = new THREE.Mesh(g, M.land); m.receiveShadow = l < 4; m.castShadow = l < 4; grp.add(still(m));
  if (r.pool) { const w = new THREE.BufferGeometry(), b = new THREE.InterleavedBuffer(r.water, 6); w.setAttribute('position', new THREE.InterleavedBufferAttribute(b, 3, 0)); w.setAttribute('aD', new THREE.InterleavedBufferAttribute(b, 3, 3)); w.setIndex(new THREE.BufferAttribute(r.widx, 1)); w.boundingSphere = ballOf(r.pool); const q = new THREE.Mesh(w, waterMat); q.renderOrder = 2; grp.add(still(q)); }
  n.blocks = r.blocks.map(blockMesh); for (const b of n.blocks) { b.mesh.castShadow = l === 0; b.rock = true; grp.add(still(b.mesh)); }
  n.stands = r.stands; grp.visible = false; still(put(grp, x * s, 0, z * s)); n.g = grp; lies[l].set(lieAt(x, z), { x: x * s, z: z * s, step: s / 48, h: r.pos, lie: r.lie, mat: r.mat }); surveyT = 0; plant(n); if (l === 0) trunkDue = true;
}
/* Plants belong to the square they stand on: real trees up close, their portraits beyond. */
function kindOf(i, j, slot, one) { const k = `${i},${j},${slot},${one}`; let s = kinds.get(k); if (!s) { kinds.set(k, s = { uses: 0, near: 0, k, i, j, slot, one, kin: slot < 3 ? 0 : one >> 1 }); s.ready = grown(s); } return s; }
/** Grows it with as much leaf as is asked for now. Its picture, if it has one, stays: it is the same plant. */
async function grown(s) { const share = s.share = leafShare(), r = await Gen.ask('species', s.i, s.j, s.slot, s.one, share); if (s.share !== share) return s.ready; const old = s.geo; s.geo = leafGeom(r); s.mean = r.mean; s.r = r.radius; s.bare = r.bare; s.called = r.called; s.top = r.hi[1]; if (old) { for (const v of groves.values()) if (v.s === s && v.im) { uproot(v); v.im = null; v.room = 0; v.due = true; } old.dispose(); } return s; }
/** The setting for trees has changed: those in sight are grown again, and stand as they were until they have been. */
function regrow() { surveyT = 0; const share = leafShare(); for (const s of kinds.values()) if (s.slot < 5 && s.share !== share) s.ready = grown(s); }
async function plant(n) {
  for (const d of n.stands) {
    const s = d.kind = kindOf(d.i, d.j, d.slot, d.one), near = !n.l; s.uses++; n.uses.push(s); let leaf = null;
    if (near) { s.near++; if (s.slot < 5) { s.leaf = leaf = sheets.of(s.i, s.j, s.slot, s.kin, true); leaf.uses++; n.worn.push(leaf); } } await s.ready; if (!n.g) return;
    if (near) { await leaf?.ready; if (!n.g) return; } else if (!s.pic) { await posed(s); if (!n.g) return; }
    const v = near ? nearGrove(s, n.x >> 1, n.z >> 1) : farGrove(min(n.l, 3)), q = { n, d, v }; v.of.add(q); v.due = true; n.in.push(q);
  }
  if (kinds.size > 130) for (const [k, s] of kinds) if (s.uses <= 0 && s.geo && !s.posing) { if (s.pic) album.free(s.pic); s.geo.dispose(); kinds.delete(k); }
}
/* Pictures wait their turn, and are taken one or two to a frame. Once taken, a plant nobody is near need not be on the card. */
const queue = [], posed = s => s.posing ||= new Promise(ok => queue.push({ s, ok }));
async function pose({ s, ok }) { let e; do { e = sheets.of(s.i, s.j, s.slot, s.kin, false); await e.ready; } while (e.layer < 0); s.pic = album.take(R, s.slot, s.geo, s.mean, e.layer); s.posing = null; if (!s.near) s.geo.dispose(); ok(); }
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
const uproot = ({ s, im }) => { im.removeFromParent(); if (s) { retire(im.geometry, 'own'); im.dispose(); } else retire(im.geometry, 'at', 'pic', 'own'); };
/** Makes room in a grove for `n` plants and some to spare. */
function widen(v, n) {
  const was = v.im; v.room = ceil(n * 1.3) + 4;
  if (v.s) { if (was) uproot(v); const im = v.im = still(new THREE.InstancedMesh(twin(v.s.geo), M.leaf, v.room)); im.geometry.setAttribute('own', new THREE.InstancedBufferAttribute(new Float32Array(v.room * 4), 4)); im.boundingSphere = new THREE.Sphere(); im.castShadow = v.s.slot !== 4; im.receiveShadow = true; im.customDepthMaterial = M.leafShadow; thinShadow(im, v.s.geo.userData.few); if (v.s.slot > 2) castsIn(im, 0, 1); scene.add(im); return; }
  const g = new THREE.InstancedBufferGeometry(), b = new THREE.InstancedInterleavedBuffer(new Float32Array(v.room * 12), 12); g.setAttribute('position', farQuad.attributes.position); g.setAttribute('normal', farQuad.attributes.normal); g.setAttribute('at', new THREE.InterleavedBufferAttribute(b, 4, 0)); g.setAttribute('pic', new THREE.InterleavedBufferAttribute(b, 4, 4)); g.setAttribute('own', new THREE.InterleavedBufferAttribute(b, 4, 8));
  if (was) { retire(was.geometry, 'at', 'pic', 'own'); was.geometry = g; return; } const im = v.im = still(new THREE.Mesh(g, M.far)); im.customDepthMaterial = M.farShadow; im.frustumCulled = false; im.castShadow = v.band < 3; im.receiveShadow = v.band < 2; shade(v); scene.add(im);
}
function gatherTrunks() {
  const k = floor(me.x / 24) + ',' + floor(me.z / 24); if (k === trunkAt && !trunkDue) return; trunkAt = k; trunkDue = false; trunks = [];
  for (const n of nodes.values()) { if (n.l || !n.g || away(0, n.x, n.z) > 40) continue; const ox = n.x * CH, oz = n.z * CH; for (const { spots: p, slot, kind: s } of n.stands) { if (!p) continue; if (!s?.geo) { trunkDue = true; continue; } const rock = slot === 5; for (let q = 0; q < p.length; q += 4) { const x = ox + p[q], y = p[q + 1], z = oz + p[q + 2], size = p[q + 3]; if (abs(x - me.x) > 60 || abs(z - me.z) > 60 || (rock && size < .5)) continue; trunks.push(x, z, rock ? .82 * size : (s.r + .08) * size, y + (rock ? .62 * size : 9), y - (rock ? 1 : 0)); } } }
}

let patchAt = null, patchBusy = false;
async function patch() {
  const n = PN, x = floor(me.x / 2) * 2 - n, z = floor(me.z / 2) * 2 - n; if (patchBusy || (patchAt?.n === n && hypot(patchAt.x - x, patchAt.z - z) < 9)) return;
  patchBusy = true; const e = epoch, r = await Gen.ask('patch', x, z, 2, n); patchBusy = false; if (e !== epoch) return;
  for (const [u, a] of [[U.uPatchA, r.a], [U.uPatchB, r.b]]) { if (u.value?.image.width !== n) { u.value?.dispose(); u.value = new THREE.DataTexture(a, n, n, THREE.RGBAFormat, THREE.FloatType); } const t = u.value; t.image.data = a; t.needsUpdate = true; }
  patchAt = { x, z, n }; U.uPatch.value.set(x - org.x, z - org.z, 2, n);
}
/* ---- What the ground is like. The squares already here know: the generator filled them in when it built them. Asking it again on this thread is for where there
   is no square yet, and is slow: it may have to found a town first. ---- */
const lies = Array.from({ length: KNOBS.view[2] }, () => new Map()), lieAt = (x, z) => x * 67108864 + z; let here = null;
/** The finest square over a spot, from level `from` to level `to`. */
const lieOf = (x, z, from, to) => { if (here && !from && x >= here.x && z >= here.z && x < here.x + CH && z < here.z + CH) return here; for (let l = from; l <= to; l++) { const s = side(l), q = lies[l].get(lieAt(floor(x / s), floor(z / s))); if (q) { if (!l) here = q; return q; } } return null; };
/** Height within a square, on the very triangles that are drawn. */
const heightIn = (q, x, z) => { const h = q.h, a = min(47, floor((x - q.x) / q.step)), b = min(47, floor((z - q.z) / q.step)), u = (x - q.x) / q.step - a, v = (z - q.z) / q.step - b, i = (a * 49 + b) * 3 + 1, k = h[i + 147], j = h[i + 3]; if (u + v < 1) { const o = h[i]; return o + u * (k - o) + v * (j - o); } const o = h[i + 150]; return o + (1 - u) * (j - o) + (1 - v) * (k - o); };
const hc = new Map(); const hp = (x, z) => { const k = x * 4194304 + z; let h = hc.get(k); if (h === undefined) { if (hc.size > 9000) hc.clear(); hc.set(k, h = Gen.height(x, z)); } return h; };
/** Height of the ground as it is drawn close by. */
function groundH(x, z) { const t = lieOf(x, z, 0, 0); if (t) return heightIn(t, x, z); const a = floor(x / 2) * 2, b = floor(z / 2) * 2, u = (x - a) / 2, v = (z - b) / 2, p = hp(a + 2, b), q = hp(a, b + 2); if (u + v < 1) { const o = hp(a, b); return o + u * (p - o) + v * (q - o); } const o = hp(a + 2, b + 2); return o + (1 - u) * (q - o) + (1 - v) * (p - o); }
/** The same from however far: as fine as what has been loaded there. */
const farH = (x, z) => { const t = lieOf(x, z, 0, Q.view - 1); return t ? heightIn(t, x, z) : Gen.rough(x, z); };
/** Where the water's surface is, or -999 on dry land. */
function waterH(x, z) {
  const t = lieOf(x, z, 0, 2); return t ? waterIn(t, x, z) : Gen.water(x, z);
}
function waterIn(t, x, z) {
  const w = t.lie, a = min(47, floor((x - t.x) / t.step)), b = min(47, floor((z - t.z) / t.step)), u = (x - t.x) / t.step - a, v = (z - t.z) / t.step - b, i = (a * 49 + b) * 6, A = w[i], B = w[i + 6], C = w[i + 294], D = w[i + 300], top = max(A, B, C, D);
  if (top < -900) return -999; let sum = 0, all = 0; const add = (l, k) => { if (l > top - 2 && (l !== 0 || top === 0)) { sum += l * k; all += k; } }; add(A, (1 - u) * (1 - v)); add(B, (1 - u) * v); add(C, u * (1 - v)); add(D, u * v); const l = all > 1e-6 ? sum / all : top; // a corner on dry land says 0, the sea's level
  return heightIn(t, x, z) < l ? l : -999;
}
/** What a spot is like, for weather and animals: height, water level, metres to water, flow, temperature, woods, slope and which way it falls. */
function spotAt(x, z) {
  const t = lieOf(x, z, 0, 2); if (!t) return Gen.spot(x, z); const w = t.lie, i = (round((x - t.x) / t.step) * 49 + round((z - t.z) / t.step)) * 6, h = heightIn(t, x, z), dx = (h - farH(x + 4, z)) / 4, dz = (h - farH(x, z + 4)) / 4;
  return { h, level: w[i], bank: w[i + 1], fx: w[i + 2], fz: w[i + 3], temp: w[i + 4], woods: w[i + 5], slope: hypot(dx, dz), dx, dz };
}
/** Ground or water surface, whichever is higher. */
const surf = (x, z) => max(groundH(x, z), waterH(x, z));

/* ---- What is solid. Blocks near the walker are handed to the climber's world, and taken back as they fall behind. ---- */
const softly = b => { if (b.boxes) { ground.take(b.boxes); b.boxes = null; } b.geo.forEach(g => retire(g, 'iP', 'iS', 'iC')); };
const reach = b => hypot(max(b.at[0] + b.lo[0] - me.x, 0, me.x - b.at[0] - b.hi[0]), max(b.at[2] + b.lo[2] - me.z, 0, me.z - b.at[2] - b.hi[2]));
const harden = b => { b.boxes = ground.addBoxes(b.solid); };
/** Whether someone could stand at a spot in a place, going by its blocks. */
const isClear = (s, x, z, r = .4) => !s.blocks?.some(({ a }) => { for (let i = 0; i < a.length; i += 12) if (abs(a[i] - x) < a[i + 4] + r && abs(a[i + 2] - z) < a[i + 6] + r && a[i + 1] + a[i + 5] > .3 && a[i + 1] - a[i + 5] < 1.8 && kindOfBlock(a[i + 7]).solid) return true; return false; });
let settleT = 0; const SOLID = 34, SOFT = 60;
/** Chooses how much of each square of blocks to draw, and which are close enough to matter to a body. */
function settle(now) {
  if (!now && time < settleT) return; settleT = time + .2; let budget = now ? 999 : 1; const lamps_ = [];
  const each = (b, shown) => { const d = reach(b); if (shown) { const far = Q.build, k = d < (b.rock ? 26 : 38) * far ? 0 : 1; b.mesh.geometry = b.geo[k]; b.geo[k].instanceCount = b.rock || d < 60 * far ? b.all : d < 210 * far ? max(b.some, 1) : max(b.few, 1); if (!b.rock) b.mesh.castShadow = d < 420 * far; }
    if (!b.boxes && d < SOLID) { if (budget-- > 0) harden(b); else settleT = time + .03; } else if (b.boxes && d > SOFT) { ground.take(b.boxes); b.boxes = null; } };
  for (const n of nodes.values()) if (n.l === 0) for (const b of n.blocks) each(b, n.g?.visible);
  for (const s of sites.values()) { if (!s.blocks) continue; for (const b of s.blocks) each(b, true); const near = hypot(s.x - me.x, s.z - me.z) < s.r + 30; if (near) for (const l of s.lights) { const d = hypot(l[0] - me.x, l[1] - me.y, l[2] - me.z); if (d < 26 && !l.off) lamps_.push([d, l]); }
    if (!!s.stone !== near) { if (near) s.stone = ground.addBoxes(s.sol); else { ground.take(s.stone); s.stone = null; } } for (const q of s.secrets) if (!!q.near !== near) firm(s, q, near); }
  lamps_.sort((a, b) => a[0] - b[0]); for (let i = 0; i < 6; i++) { const l = lamps_[i]?.[1]; lit6[i] = l || null; }
}
const lit6 = Array(6).fill(null);
function lampLight() { for (let i = 0; i < 6; i++) { const l = lit6[i], v = U.uLp.value[i]; if (!l) { v.w = 0; continue; } const d = hypot(l[0] - me.x, l[2] - me.z); v.set(l[0] - org.x, l[1], l[2] - org.z, l[4] * smooth(26, 17, d)); const f = l[5] * (1 + .12 * sin(time * 9 + i * 2) * sin(time * 5.3 + i)); U.uLc.value[i].setRGB(l[3][0] * f, l[3][1] * f, l[3][2] * f); } }

/* ---- Sites ---- */
const sites = new Map(), opened = new Set(); let siteBusy = 0;
const DOMAIN = 5, domains = new Map(); let siteT = 0; // cells along the side of a domain, as people::SPAN
/** What stands in a cell, or nothing yet if a worker has still to say. */
function kindAt(a, b) { const i = floor(a / DOMAIN), j = floor(b / DOMAIN), k = i + ',' + j, q = domains.get(k); if (q) return q[(b - j * DOMAIN) * DOMAIN + a - i * DOMAIN]; if (q === undefined) { if (domains.size > 400) domains.clear(); domains.set(k, null); Gen.ask('kinds', i, j).then(r => { domains.set(k, r.kinds); siteT = 0; }); } }
function siteStream() {
  if (time < siteT) return; siteT = time + .25; const ci = round(me.x / CELL), cj = round(me.z / CELL);
  for (const [k, s] of sites) if (hypot(s.i - me.x / CELL, s.j - me.z / CELL) > (s.kind === 'Landmark' || s.kind === 'Town' ? 9 : 3.8)) { if (s.grp) killSite(s); sites.delete(k); }
  for (let r = 0; r <= 8 && siteBusy < 2; r++) for (let i = -r; i <= r; i++) for (let j = -r; j <= r; j++) { if (max(abs(i), abs(j)) !== r || siteBusy > 1 || hypot(i, j) > 8) continue; const a = ci + i, b = cj + j, kd = kindAt(a, b); if (!kd || (r > 2 && kd !== 1 && kd !== 2)) continue; const k = a + ',' + b; if (!sites.has(k)) loadSite(a, b, k); }
}
/** Parts that look like stonework close to. */
const WALLED = new Set(['run', 'dial', 'slab', 'ring', 'lid', 'post', 'late', 'early']);
/** Parts too small to throw a shadow worth drawing, or to be seen from far off. */
const FIDDLY = new Set(['dial', 'bar', 'tile', 'sign', 'plate', 'pip', 'crank', 'needle', 'latch', 'bell', 'bulb', 'prism', 'sunmark', 'stone', 'pan', 'beam']);
async function loadSite(i, j, k) {
  siteBusy++; const e = epoch, s = { i, j, wait: true, x: i * CELL, z: j * CELL }; sites.set(k, s); const r = await Gen.ask('site', i, j); siteBusy--; siteT = 0;
  if (e !== epoch || sites.get(k) !== s) return;
  Object.assign(s, r.json, { wait: false, sent: opened.has(k + 'sent') || job?.from === k, key: k, t: 0, hots: r.json.hots.filter(h => h.act in VERB) });
  const grp = put(new THREE.Group(), s.x, s.y, s.z); s.grp = grp; s.named = {};
  for (const [i, p] of s.parts.entries()) { const g = madeGeom(r.parts[i]); let mat = WALLED.has(p.n) ? M.wall : M.thing;
    if (p.n === 'stream') { const n = g.attributes.position.count, d = new Float32Array(n * 3); for (let q = 0; q < n; q++) { d[q * 3] = .7; d[q * 3 + 1] = sin(p.ry); d[q * 3 + 2] = cos(p.ry); } g.setAttribute('aD', new THREE.BufferAttribute(d, 3)); mat = waterMat; }
    const m = new THREE.Mesh(g, mat); m.position.set(...p.p); m.rotation.y = p.ry; m.castShadow = !['flame', 'stream'].includes(p.n) && !FIDDLY.has(p.n); m.receiveShadow = true; m.userData.p = p; if (mat === M.thing) castsIn(m, 0, 1); grp.add(m); (s.named[p.n] ||= []).push(m); }
  for (const h of s.hots) { h.site = s; h.x = s.x + h.p[0]; h.z = s.z + h.p[2]; h.y = s.y + h.p[1]; }
  s.blocks = r.blocks.map(blockMesh); for (const b of s.blocks) grp.add(still(b.mesh));
  // cylinders, each as three crossed boxes
  const o = []; for (const q of s.solids) { const [x, z, a, y0, y1] = q; for (const [i, j] of [[a * .95, a * .38], [a * .72, a * .72], [a * .38, a * .95]]) o.push(s.x + x - i, s.y + y0, s.z + z - j, s.x + x + i, s.y + y1, s.z + z + j, 1); } s.sol = new Float64Array(o);
  s.lights = []; const L = (x, y, z, c, r, k) => s.lights.push([s.x + x, s.y + y, s.z + z, c, r, k]); for (const [x, y, z, ...c] of r.panes) L(x, y + .15, z, c, 8, 1.5); for (const m of s.named.flame || []) L(m.position.x, m.position.y + .7, m.position.z, [1, .42, .12], 13, 3.4); if (s.maker) L(0, 3, 0, s.maker, 12, 1.1);
  startSecrets(s); if (s.lamps) { const [k, ...at] = s.lamps, q = s.secrets[k]; q.lights = at.map(([x, y, z]) => { const l = [s.x + x, s.y + y, s.z + z, [1, .7, .36], 9, 1.8]; l.off = !q.done; s.lights.push(l); return l; }); }
  s.people = []; for (const [x, z, ry, sd, y = 0] of s.folk) somebody(s.i, s.j, sd).then(g => { if (!s.grp) return; const m = new THREE.Mesh(g, M.thing); castsIn(m, 0, 1).castShadow = m.receiveShadow = true; m.position.set(x, y, z); m.rotation.y = ry; grp.add(m); s.people.push({ m, ry }); });
  setup(s); if (s.sent) s.named.parcel?.forEach(m => { m.visible = false; });
}
function killSite(s) { s.blocks?.forEach(b => { b.mesh.removeFromParent(); softly(b); }); if (s.stone) ground.take(s.stone); for (const q of s.secrets) firm(s, q, false); s.stone = s.blocks = null; s.grp.traverse(o => { if (o.geometry) o.geometry.dispose(); }); drop(s.grp); s.grp = null; }
function setup(s) {
  const n = s.named;
  if (s.kind === 'Geyser') { s.jets = s.vents.map(v => { const m = plume(26, 1.2, 0xffffff); m.position.set(v[0], 0, v[1]); s.grp.add(m); return m; }); }
  s.stacks = s.smokes.slice(0, 5).map(q => { const m = plume(12, .35, 0x8f8b86); m.position.set(...q); s.grp.add(m); return m; });
  if (n.flame) { s.smoke = plume(16, .5, 0x9a9690); s.smoke.position.set(n.flame[0].position.x, n.flame[0].position.y + .8, n.flame[0].position.z); s.grp.add(s.smoke); }
}
/** A column of soft puffs. Set .tick(height, spread, opacity, lean) every frame. */
function plume(n, w, c) {
  const g = new THREE.BufferGeometry(), p = new Float32Array(n * 3), s = new Float32Array(n * 2), k = Array.from({ length: n }, () => [random(), random() * 6.28, random()]); g.setAttribute('position', new THREE.BufferAttribute(p, 3)); g.setAttribute('s', new THREE.BufferAttribute(s, 2));
  const m = newPuff(); Object.assign(m.uniforms, { c: { value: new Color(c) }, o: { value: .5 }, px: puffMat.uniforms.px }); const o = new THREE.Points(g, m); o.frustumCulled = false; o.renderOrder = 4;
  o.tick = (high, spread, op, sp = .12) => { o.visible = op > .01; if (!o.visible) return; const wx = U.uWind.value.x * U.uGust.value, wz = U.uWind.value.y * U.uGust.value; m.uniforms.o.value = op; for (let i = 0; i < n; i++) { const t = (k[i][0] + time * sp) % 1, q = w + spread * t; p[i * 3] = cos(k[i][1]) * q * .5 + wx * high * t * t * .8; p[i * 3 + 1] = high * t; p[i * 3 + 2] = sin(k[i][1]) * q * .5 + wz * high * t * t * .8; s[i * 2] = q * 1.7; s[i * 2 + 1] = min(1, t * 8) * (1 - t); } g.attributes.position.needsUpdate = g.attributes.s.needsUpdate = true; };
  return o;
}
