// The stage: renderer, light rig, and the country itself, streamed in ever larger squares out to the horizon.
const $ = i => document.getElementById(i), { sin, cos, abs, min, max, hypot, PI, floor, round, atan2, exp, random, sqrt } = Math;
const clamp = (x, a, b) => min(b, max(a, x)), mix = (a, b, t) => a + (b - a) * t, smooth = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const pick = a => a[floor(random() * a.length)], angTo = (a, b) => atan2(sin(b - a), cos(b - a)), calm = matchMedia('(prefers-reduced-motion:reduce)').matches, touch = matchMedia('(pointer:coarse)').matches;
const CH = 96, CELL = 210, LEVELS = touch ? 6 : 7;
document.body.classList.toggle('touch', touch);

const cv = $('view'), R = new THREE.WebGLRenderer({ canvas: cv, antialias: false, powerPreference: 'high-performance' });
let ratio = min(devicePixelRatio || 1, touch ? 1 : 1.35);
R.shadowMap.enabled = true; R.shadowMap.type = THREE.PCFShadowMap; R.outputColorSpace = THREE.LinearSRGBColorSpace; R.info.autoReset = false;
const scene = new THREE.Scene(), cam = new THREE.PerspectiveCamera(60, 1, .12, 9000);
cam.rotation.order = 'YXZ'; scene.add(cam);
const SPAN = [26, 105, 620], lamps = SPAN.map((r, i) => { const l = new THREE.DirectionalLight(0xffffff, 1); l.castShadow = true; l.shadow.mapSize.set(2048, 2048); l.shadow.autoUpdate = false; Object.assign(l.shadow.camera, { left: -r, right: r, top: r, bottom: -r, near: 1, far: i === 2 ? 3000 : 900 }); scene.add(l, l.target); return l; });
scene.add(sky, Air.o);
const grass = [makeGrass(touch ? 18000 : 76000, 32, .5, .012, 0), makeGrass(touch ? 16000 : 80000, 88, .56, .026, 11), makeGrass(touch ? 10000 : 60000, 184, .62, .06, 34)]; scene.add(...grass);
const size = () => { const w = innerWidth, h = innerHeight; R.setPixelRatio(ratio); R.setSize(w, h, false); cam.aspect = w / h; cam.fov = w < h ? 74 : 58; cam.updateProjectionMatrix(); Film.size(w * ratio, h * ratio); const px = h * ratio * .5 / Math.tan(cam.fov * PI / 360); Air.u.uPx.value = px; puffMat.uniforms.px.value = px; };
addEventListener('resize', size); size();

/* ---- Where things are. Positions are absolute doubles; the scene is drawn relative to a moving origin so far away is as crisp as near. ---- */
const org = { x: 0, z: 0 }, placed = new Set();
const me = { x: 0, y: 20, z: 13, vx: 0, vy: 0, vz: 0, yaw: 0, pitch: .02, ground: true, sit: 0, size: 1, eye: 1.7, bob: 0, ride: null, water: false };
const put = (o, x, y, z, parent = scene) => { o.userData.a = [x, z]; o.position.set(x - org.x, y, z - org.z); placed.add(o); parent.add(o); return o; };
const shift = (o, x, z) => { o.userData.a[0] = x; o.userData.a[1] = z; o.position.x = x - org.x; o.position.z = z - org.z; };
const drop = o => { placed.delete(o); o.removeFromParent(); };
const wrapTo = (v, n) => ((v % n) + n) % n;
function rebase(x, z) { org.x = round(x / 96) * 96; org.z = round(z / 96) * 96; for (const o of placed) o.position.set(o.userData.a[0] - org.x, o.position.y, o.userData.a[1] - org.z); U.uOrg.value.set(wrapTo(org.x, 3072 * 44), wrapTo(org.z, 3072 * 44)); if (patchAt) U.uPatch.value.set(patchAt.x - org.x, patchAt.z - org.z, 2, PN); lamps.forEach(l => { l.due = true; }); }

/* ---- Streaming: a square splits into four as you come near. A square stays up until what replaces it is ready. ---- */
const nodes = new Map(), kinds = new Map(); let epoch = 0, inflight = 0, loadedOnce = false, trunks = [], trunkAt = '', trunkDue = false;
const nid = (l, x, z) => l + ':' + x + ':' + z, side = l => CH * 2 ** l;
const away = (l, x, z) => { const s = side(l), dx = max(x * s - me.x, 0, me.x - (x + 1) * s), dz = max(z * s - me.z, 0, me.z - (z + 1) * s); return hypot(dx, dz); };
const splits = (l, x, z) => l > 0 && away(l, x, z) < side(l) * (l === 1 ? .6 : 1.1);
let want = [];
function survey() {
  want = []; const seen = new Set(), T = LEVELS - 1, s = side(T), cx = floor(me.x / s), cz = floor(me.z / s), roots = [];
  const visit = (l, x, z) => { const k = nid(l, x, z); seen.add(k); const n = nodes.get(k); if (!n) want.push({ l, x, z, k, p: away(l, x, z) / side(l) - l * .9 + (l === 0 && away(0, x, z) < 40 ? -9 : 0) }); if (splits(l, x, z)) for (let q = 0; q < 4; q++) visit(l - 1, x * 2 + (q & 1), z * 2 + (q >> 1)); };
  for (let i = -1; i <= 1; i++) for (let j = -1; j <= 1; j++) { roots.push([cx + i, cz + j]); visit(T, cx + i, cz + j); }
  want.sort((a, b) => a.p - b.p);
  const up = new Set(), full = (l, x, z) => { const n = nodes.get(nid(l, x, z)); return !!(n && n.g); };
  const kids = (l, x, z, f) => { for (let q = 0; q < 4; q++) if (!f(l - 1, x * 2 + (q & 1), z * 2 + (q >> 1))) return false; return true; };
  const ready = (l, x, z) => splits(l, x, z) ? kids(l, x, z, ready) || full(l, x, z) : full(l, x, z);
  const show = (l, x, z) => { if (splits(l, x, z)) { if (kids(l, x, z, ready) || !full(l, x, z)) kids(l, x, z, (a, b, c) => (show(a, b, c), true)); else up.add(nid(l, x, z)); } else if (full(l, x, z)) up.add(nid(l, x, z)); else if (l > 0 && kids(l, x, z, full)) kids(l, x, z, (a, b, c) => (up.add(nid(a, b, c)), true)); };
  roots.forEach(([x, z]) => show(T, x, z));
  for (const [k, n] of nodes) { if (n.g) n.g.visible = up.has(k); if (!seen.has(k) && !up.has(k) && !n.busy) { fell(n); nodes.delete(k); } }
}
function fell(n) { if (!n.g) return; drop(n.g); n.g.traverse(o => { if (o.isInstancedMesh) o.dispose(); else o.geometry?.dispose(); }); for (const s of n.uses || []) s.uses--; n.g = null; if (n.l === 0) trunkDue = true; }
let surveyT = 0;
function stream(now) { if (now || time > surveyT) { surveyT = time + .25; survey(); } while (want.length && inflight < Gen.size() * 2) load(want.shift()); }
async function load({ l, x, z, k }) {
  if (nodes.has(k)) return; const n = { l, x, z, busy: true, g: null }, e = epoch, s = side(l); nodes.set(k, n); inflight++;
  const r = await Gen.ask('chunk', x, z, s, 48, l); inflight--; n.busy = false; if (e !== epoch || nodes.get(k) !== n) return;
  const g = new THREE.BufferGeometry(), at = (name, a, c, o, norm) => a.setAttribute(name, new THREE.InterleavedBufferAttribute(o, 4, c, norm)), ib = new THREE.InterleavedBuffer(r.mat, 16);
  g.setAttribute('position', new THREE.BufferAttribute(r.pos, 3)); g.setAttribute('normal', new THREE.BufferAttribute(r.nor, 3)); at('aG', g, 0, ib, true); at('aR', g, 4, ib, true); at('aM', g, 8, ib, true); at('aL', g, 12, ib, true); g.setIndex(new THREE.BufferAttribute(r.idx, 1)); g.computeBoundingSphere();
  const grp = new THREE.Group(), m = new THREE.Mesh(g, M.land); m.receiveShadow = l < 4; m.castShadow = l < 4; grp.add(m);
  if (r.widx.length) { const w = new THREE.BufferGeometry(), b = new THREE.InterleavedBuffer(r.water, 6); w.setAttribute('position', new THREE.InterleavedBufferAttribute(b, 3, 0)); w.setAttribute('aD', new THREE.InterleavedBufferAttribute(b, 3, 3)); w.setIndex(new THREE.BufferAttribute(r.widx, 1)); w.computeBoundingSphere(); const q = new THREE.Mesh(w, waterMat); q.renderOrder = 2; grp.add(q); }
  n.plants = r.plants; grp.visible = false; put(grp, x * s, 0, z * s); n.g = grp; surveyT = 0; plant(n); if (l === 0) trunkDue = true;
}
/* Plants belong to the square they stand on: real trees up close, their portraits beyond. */
function kindOf(i, j, slot) { const k = `${i},${j},${slot}`; let s = kinds.get(k); if (!s) { kinds.set(k, s = { uses: 0, k, slot }); s.ready = Gen.ask('species', i, j, slot).then(r => { s.geo = geomLeaf(r.mesh); s.r = r.radius; s.top = s.geo.boundingBox.max.y; return s; }); } return s; }
async function plant(n) {
  const p = n.plants, by = new Map(); for (let q = 0; q < p.length; q += 8) { const k = p[q + 6] + ',' + p[q + 7] + ',' + p[q + 5]; let l = by.get(k); if (!l) by.set(k, l = []); l.push(q); }
  n.uses = [];
  for (const [k, l] of by) { const [i, j, slot] = k.split(',').map(Number), s = kindOf(i, j, slot); s.uses++; n.uses.push(s); await s.ready; if (!n.g) return; const far = n.l > 0; if (far && !s.far) s.far = photograph(R, s.geo);
    const im = new THREE.InstancedMesh(far ? farQuad : s.geo, far ? s.far.mat : M.leaf, l.length), a = im.instanceMatrix.array; let top = 0, lo = 1e9; l.forEach((q, i) => { const m = i * 16, c = cos(p[q + 3]) * p[q + 4], t = sin(p[q + 3]) * p[q + 4]; a[m] = c; a[m + 2] = -t; a[m + 5] = p[q + 4]; a[m + 8] = t; a[m + 10] = c; a[m + 12] = p[q]; a[m + 13] = p[q + 1]; a[m + 14] = p[q + 2]; a[m + 15] = 1; top = max(top, p[q + 1] + s.top * p[q + 4]); lo = min(lo, p[q + 1]); });
    const h = side(n.l) / 2; im.boundingSphere = new THREE.Sphere(new Vector3(h, (top + lo) / 2, h), hypot(h * 1.42, (top - lo) / 2) + 12); im.computeBoundingSphere = () => {}; im.castShadow = far ? n.l < 3 : slot !== 4; im.receiveShadow = n.l < 2; im.customDepthMaterial = far ? s.far.shade : M.leafShadow; if (slot > 2) im.userData.small = 1; n.g.add(im); }
  if (kinds.size > 90) for (const [k, s] of kinds) if (s.uses <= 0 && s.geo) { s.far?.free(); s.geo.dispose(); kinds.delete(k); }
}
function gatherTrunks() { const k = floor(me.x / 24) + ',' + floor(me.z / 24); if (k === trunkAt && !trunkDue) return; trunkAt = k; trunkDue = false; trunks = []; for (const n of nodes.values()) { if (n.l || !n.plants || !n.g || away(0, n.x, n.z) > 40) continue; const p = n.plants, ox = n.x * CH, oz = n.z * CH; for (let q = 0; q < p.length; q += 8) { const slot = p[q + 5]; if (slot === 3 || slot === 4) continue; const x = ox + p[q], z = oz + p[q + 2]; if (abs(x - me.x) > 60 || abs(z - me.z) > 60) continue; const s = kinds.get(p[q + 6] + ',' + p[q + 7] + ',' + slot); if (!s?.geo) { trunkDue = true; continue; } const rock = slot === 5; if (rock && p[q + 4] < .5) continue; trunks.push(x, z, rock ? .82 * p[q + 4] : (s.r + .08) * p[q + 4], p[q + 1] + (rock ? .62 * p[q + 4] : 9), p[q + 1] - (rock ? 1 : 0)); } } }

const PN = 96; let patchAt = null, patchBusy = false;
async function patch() {
  const x = floor(me.x / 2) * 2 - PN, z = floor(me.z / 2) * 2 - PN; if (patchBusy || (patchAt && hypot(patchAt.x - x, patchAt.z - z) < 9)) return;
  patchBusy = true; const e = epoch, r = await Gen.ask('patch', x, z, 2, PN); patchBusy = false; if (e !== epoch) return;
  for (const [u, a] of [[U.uPatchA, r.a], [U.uPatchB, r.b]]) { u.value?.dispose(); const t = u.value = new THREE.DataTexture(a, PN, PN, THREE.RGBAFormat, THREE.FloatType); t.needsUpdate = true; }
  patchAt = { x, z }; U.uPatch.value.set(x - org.x, z - org.z, 2, PN);
}
/** Height of the drawn ground: the same triangles as the near mesh. */
const hc = new Map(); const hp = (x, z) => { const k = x * 4194304 + z; let h = hc.get(k); if (h === undefined) { if (hc.size > 9000) hc.clear(); hc.set(k, h = Gen.height(x, z)); } return h; };
function groundH(x, z) { const a = floor(x / 2) * 2, b = floor(z / 2) * 2, u = (x - a) / 2, v = (z - b) / 2, p = hp(a + 2, b), q = hp(a, b + 2); if (u + v < 1) { const o = hp(a, b); return o + u * (p - o) + v * (q - o); } const o = hp(a + 2, b + 2); return o + (1 - u) * (q - o) + (1 - v) * (p - o); }
const groundC = (x, z) => hp(round(x / 2) * 2, round(z / 2) * 2);
/** Ground or water surface, whichever is higher. */
const surf = (x, z) => max(groundH(x, z), Gen.water(x, z));

/* ---- Sites ---- */
const sites = new Map(), opened = new Set(); let siteBusy = 0;
function siteStream() {
  const ci = round(me.x / CELL), cj = round(me.z / CELL);
  for (const [k, s] of sites) if (hypot(s.i - me.x / CELL, s.j - me.z / CELL) > (s.kind === 'Landmark' ? 9 : 3.4)) { if (s.grp) killSite(s); sites.delete(k); }
  for (let r = 0; r <= 8 && siteBusy < 2; r++) for (let i = -r; i <= r; i++) for (let j = -r; j <= r; j++) { if (max(abs(i), abs(j)) !== r || siteBusy > 1 || hypot(i, j) > 8) continue; const a = ci + i, b = cj + j, k = a + ',' + b; if (sites.has(k)) continue; if (r > 2 && known.get(k) === 0) continue; const kd = Gen.kind(a, b); known.set(k, kd === 1 ? 1 : 0); if (!kd || (r > 2 && kd !== 1)) continue; loadSite(a, b, k); }
  if (known.size > 4000) known.clear();
}
const known = new Map();
async function loadSite(i, j, k) {
  siteBusy++; const e = epoch, s = { i, j, wait: true, x: i * CELL, z: j * CELL }; sites.set(k, s); const r = await Gen.ask('site', i, j); siteBusy--;
  if (e !== epoch || sites.get(k) !== s) return;
  Object.assign(s, r.json, { wait: false, done: opened.has(k), key: k, t: 0 });
  const grp = put(new THREE.Group(), s.x, s.y, s.z); s.grp = grp; s.named = {};
  for (const p of s.parts) { const g = geom7(r.mesh.slice(p.o * 7, (p.o + p.c) * 7)); let mat = ['wall', 'rubble', 'run', 'legs', 'spring', 'arch', 'tower', 'vault'].includes(p.n) ? M.wall : M.thing; if (p.n === 'portal') mat = portalMat(s.doors[(s.named.portal || []).length]);
    if (p.n === 'stream') { const n = g.attributes.position.count, d = new Float32Array(n * 3); for (let q = 0; q < n; q++) { d[q * 3] = .7; d[q * 3 + 1] = sin(p.ry); d[q * 3 + 2] = cos(p.ry); } g.setAttribute('aD', new THREE.BufferAttribute(d, 3)); mat = waterMat; }
    const m = new THREE.Mesh(g, mat); m.position.set(...p.p); m.rotation.y = p.ry; m.castShadow = !['portal', 'flame', 'veil', 'stream'].includes(p.n); m.receiveShadow = true; m.userData.p = p; grp.add(m); (s.named[p.n] ||= []).push(m); }
  for (const h of s.hots) { h.site = s; h.x = s.x + h.p[0]; h.z = s.z + h.p[2]; h.y = s.y + h.p[1]; }
  s.sol = s.solids.map(q => ({ box: q[0], x: s.x + q[1], z: s.z + q[2], a: q[3], b: q[4], ry: q[5], y0: s.y + q[6], y1: s.y + q[7] }));
  setup(s);
}
function killSite(s) { s.grp.traverse(o => { if (o.geometry) o.geometry.dispose(); }); drop(s.grp); }
function setup(s) {
  const n = s.named;
  if (s.kind === 'Odd' && s.odd === 2) n.odd[0].castShadow = false;
  if (s.kind === 'Riddle') n.veil.forEach(v => { v.visible = false; });
  if (s.kind === 'Landmark' && s.sub === 5) { const g = new THREE.CylinderGeometry(.5, 11, 150, 16, 1, true); g.translate(0, -75, 0); g.rotateX(-PI / 2); s.beam = new THREE.Mesh(g, beamMat(0xffe9b0, .3)); s.beam.position.copy(n.lamp[0].position); s.beam.scale.z = -1; s.grp.add(s.beam); }
  if (s.kind === 'Geyser') { s.jets = s.vents.map(v => { const m = plume(26, 1.2, 0xffffff); m.position.set(v[0], 0, v[1]); s.grp.add(m); return m; }); }
  if (s.flame === undefined && n.flame) { s.smoke = plume(16, .5, 0x9a9690); s.smoke.position.set(0, 1, 0); s.grp.add(s.smoke); }
  if (s.done) finishLook(s);
}
function finishLook(s) { const n = s.named; for (const p of ['mound', 'hum']) n[p]?.forEach(m => { m.visible = false; }); if (s.kind === 'Riddle') n.veil[s.riddle.way].visible = true; }
/** A column of soft puffs. Set .tick(height, spread, opacity, lean) every frame. */
function plume(n, w, c) {
  const g = new THREE.BufferGeometry(), p = new Float32Array(n * 3), s = new Float32Array(n * 2), k = Array.from({ length: n }, () => [random(), random() * 6.28, random()]); g.setAttribute('position', new THREE.BufferAttribute(p, 3)); g.setAttribute('s', new THREE.BufferAttribute(s, 2));
  const m = newPuff(); Object.assign(m.uniforms, { c: { value: new Color(c) }, o: { value: .5 }, px: puffMat.uniforms.px }); const o = new THREE.Points(g, m); o.frustumCulled = false; o.renderOrder = 4;
  o.tick = (high, spread, op, sp = .12) => { o.visible = op > .01; if (!o.visible) return; const wx = U.uWind.value.x * U.uGust.value, wz = U.uWind.value.y * U.uGust.value; m.uniforms.o.value = op; for (let i = 0; i < n; i++) { const t = (k[i][0] + time * sp) % 1, q = w + spread * t; p[i * 3] = cos(k[i][1]) * q * .5 + wx * high * t * t * .8; p[i * 3 + 1] = high * t; p[i * 3 + 2] = sin(k[i][1]) * q * .5 + wz * high * t * t * .8; s[i * 2] = q * 1.7; s[i * 2 + 1] = min(1, t * 8) * (1 - t); } g.attributes.position.needsUpdate = g.attributes.s.needsUpdate = true; };
  return o;
}
