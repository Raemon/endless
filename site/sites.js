// Places people made: what of them is solid, when they come and go, and what they do on their own.
/* ---- What is solid. Blocks near the walker are handed to the climber's world, and taken back as they fall behind. ---- */
const reach = b => hypot(max(b.at[0] + b.lo[0] - me.x, 0, me.x - b.at[0] - b.hi[0]), max(b.at[2] + b.lo[2] - me.z, 0, me.z - b.at[2] - b.hi[2]));
const harden = b => { b.boxes = ground.addBoxes(b.solid); }, soften = b => { if (b.boxes) { ground.take(b.boxes); b.boxes = null; } };
/** Whether someone could stand at a spot in a place, going by its blocks. */
const isClear = (s, x, z, r = .4) => !s.blocks?.some(({ a }) => { for (let i = 0; i < a.length; i += BLOCK.n) if (abs(a[i] - x) < a[i + BLOCK.wide] + r && abs(a[i + 2] - z) < a[i + BLOCK.deep] + r && a[i + 1] + a[i + BLOCK.high] > .3 && a[i + 1] - a[i + BLOCK.high] < 1.8 && unpack(a[i + BLOCK.kind]).solid) return true; return false; });
const settling = every(.2), SOLID = 34, SOFT = 60;
/** Chooses how much of each square of blocks to draw, and which are close enough to matter to a body. */
function settle(now) {
  Rocks.settle(now); if (now) settling.now(); if (!settling()) return; let budget = now ? 999 : 1; const lamps_ = [];
  const each = b => { const d = reach(b); const far = Q.build, k = d < 38 * far ? 0 : 1; b.mesh.geometry = b.geo[k]; b.geo[k].instanceCount = d < 60 * far ? b.all : d < 210 * far ? max(b.some, 1) : max(b.few, 1); b.mesh.castShadow = d < 420 * far;
    if (!b.boxes && d < SOLID) { if (budget-- > 0) harden(b); else settling.after(.03); } else if (d > SOFT) soften(b); };
  for (const s of sites.values()) { if (!s.blocks) continue; for (const b of s.blocks) each(b); const near = hypot(s.x - me.x, s.z - me.z) < s.r + 30; if (near) for (const l of s.lights) { const d = hypot(l[0] - me.x, l[1] - me.y, l[2] - me.z); if (d < 26 && !l.off) lamps_.push([d, l]); }
    if (!!s.stone !== near) { if (near) s.stone = ground.addBoxes(s.sol); else { ground.take(s.stone); s.stone = null; } } for (const q of s.secrets) { const by = near || hypot(s.x + q.p[0] - me.x, s.z + q.p[2] - me.z) < 30; if (!!q.near !== by) firm(s, q, by); } }
  if (hearth) { const d = hypot(hearth.x - me.x, hearth.y - me.y, hearth.z - me.z); if (d < 26) lamps_.push([d, hearth.light]); }
  lamps_.sort((a, b) => a[0] - b[0]); for (let i = 0; i < 6; i++) { const l = lamps_[i]?.[1]; lit6[i] = l || null; }
}
const lit6 = Array(6).fill(null);
function lampLight() { for (let i = 0; i < 6; i++) { const l = lit6[i], v = U.uLp.value[i]; if (!l) { v.w = 0; continue; } const d = hypot(l[0] - me.x, l[2] - me.z); v.set(l[0] - org.x, l[1], l[2] - org.z, l[4] * smooth(26, 17, d)); const f = l[5] * (1 + .12 * sin(time * 9 + i * 2) * sin(time * 5.3 + i)); U.uLc.value[i].setRGB(l[3][0] * f, l[3][1] * f, l[3][2] * f); } }

/* ---- Sites ---- */
const { CELL, SPAN, BLOCK, KIND } = SHARED, sites = new Map(), opened = new Set(), siting = every(.25), domains = new Map(); let siteBusy = 0;
/** How far off whatever stands in a cell begins, at the nearest. */
const farOfCell = (a, b) => max(0, hypot(a * CELL - me.x, b * CELL - me.z) - 120);
/** What stands in a cell, or nothing yet if a worker has still to say. */
function kindAt(a, b) { const i = floor(a / SPAN), j = floor(b / SPAN), k = i + ',' + j, q = domains.get(k); if (q) return q[(b - j * SPAN) * SPAN + a - i * SPAN]; if (q === undefined) { if (domains.size > 400) domains.clear(); domains.set(k, null); Gen.from(farOfCell(a, b)).ask('kinds', i, j).then(r => { domains.set(k, r.kinds); siting.now(); }); } }
const IN_SIGHT = 8, isWanted = (kd, r) => kd && (r <= 2 || kd === KIND.Landmark || kd === KIND.Town); // how many cells off the tallest places are seen; most are only near by
/** How far off the nearest place is that should stand and does not. */
function sitesMissing() {
  const ci = round(me.x / CELL), cj = round(me.z / CELL); let least = Infinity;
  for (let i = -IN_SIGHT; i <= IN_SIGHT; i++) for (let j = -IN_SIGHT; j <= IN_SIGHT; j++) { const a = ci + i, b = cj + j, d = farOfCell(a, b); if (d >= least || hypot(i, j) > IN_SIGHT) continue; const kd = kindAt(a, b); if (kd === undefined || isWanted(kd, max(abs(i), abs(j))) && !sites.get(a + ',' + b)?.grp) least = d; }
  return least;
}
function siteStream() {
  if (!siting()) return; const most = Mist.isUp ? 5 : 2, ci = round(me.x / CELL), cj = round(me.z / CELL);
  for (const [k, s] of sites) if (hypot(s.i - me.x / CELL, s.j - me.z / CELL) > (s.wait || s.kind === 'Landmark' || s.kind === 'Town' ? 9 : 3.8)) { killSite(s); sites.delete(k); }
  for (let r = 0; r <= IN_SIGHT && siteBusy < most; r++) for (let i = -r; i <= r; i++) for (let j = -r; j <= r; j++) { if (max(abs(i), abs(j)) !== r || siteBusy >= most || hypot(i, j) > IN_SIGHT) continue; const a = ci + i, b = cj + j, kd = kindAt(a, b); if (!isWanted(kd, r)) continue; const k = a + ',' + b; if (!sites.has(k)) loadSite(a, b, k); }
}
/** Parts that look like stonework close to. */
const WALLED = new Set(['run', 'dial', 'slab', 'ring', 'lid', 'post', 'late', 'early']);
/** Parts too small to throw a shadow worth drawing, or to be seen from far off. */
const FIDDLY = new Set(['dial', 'bar', 'tile', 'sign', 'plate', 'pip', 'crank', 'needle', 'latch', 'bell', 'bulb', 'prism', 'sunmark', 'stone', 'pan', 'beam']);
async function loadSite(i, j, k) {
  siteBusy++; const s = { i, j, wait: true, x: i * CELL, z: j * CELL }; sites.set(k, s); const r = await here(Gen.from(farOfCell(i, j)).ask('site', i, j)); siteBusy--; siting.now();
  if (sites.get(k) !== s) return;
  Object.assign(s, r.json, { wait: false, sent: opened.has(k + 'sent') || job?.from === k, key: k, t: 0, hots: r.json.hots.filter(h => h.act in ACT) });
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
  setup(s); if (s.sent) sentOff(s);
}
function killSite(s) { if (!s.grp) return; for (const b of s.blocks) { soften(b); b.geo.forEach(letGo); } if (s.stone) ground.take(s.stone); for (const q of s.secrets) firm(s, q, false); s.stone = s.blocks = null; drop(s.grp); s.grp = null; }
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

/* ---- What places do on their own ---- */
let dayT = 0;
function places() {
  let near = 0, pan = 0; const half = floor(wrapTo(day, 1) / .66), rung = half !== dayT; dayT = half; // town bells mark the ends of the day
  for (const s of sites.values()) { if (!s.grp) continue; const dx = me.x - s.x, dz = me.z - s.z, d = hypot(dx, dz), n = s.named; if (d > 700) continue;
    s.stacks.forEach((m, i) => m.tick(d < 500 ? 9 : 0, 2.2, d < 500 ? .22 + .05 * sin(i) : 0, .07)); if (d > 260) continue;
    if (rung && s.kind === 'Town' && s.alive) Snd.toll(); if (s.maker && d < 70) { near = max(near, .1 * (1 - d / 70) ** 2); pan = clamp((-dx * cos(me.yaw) + dz * sin(me.yaw)) / max(d, 1), -1, 1); }
    if (d < s.r && (s.kind === 'Town' || s.kind === 'Camp') && limb.onGround && limb.mode === 'loco') restAt(s.x, s.z);
    if (!s.tidied) { s.tidied = true; for (const h of [...s.hots]) if (['take', 'wear'].includes(h.act) && opened.has(mark(h))) gone(h); }
    n.gift?.forEach((m, i) => { m.rotation.y += dt * .7; m.position.y = m.userData.p.p[1] + sin(time * 1.5 + i) * .05; });
    n.flame?.forEach(m => { m.scale.set(1 + .12 * sin(time * 11), 1 + .16 * sin(time * 9.1), 1 + .12 * cos(time * 13)); m.rotation.y = time * 2; }); if (s.smoke) s.smoke.tick(14, 2.6, .3, .1); if (n.traveller) { n.traveller[0].rotation.z = sin(time * .8) * .02; if (d < 12 && random() < dt * 5) Snd.puff(1200 + random() * 2500, .03, .03, 6); }
    for (const q of s.people) { const x = s.x + q.m.position.x, z = s.z + q.m.position.z, e = hypot(me.x - x, me.z - z), to = e < 6 ? atan2(me.x - x, me.z - z) : q.ry + sin(time * .13 + q.ry * 9) * .7; q.m.rotation.y += angTo(q.m.rotation.y, to) * min(1, dt * 2.5); q.m.rotation.z = sin(time * .9 + q.ry * 5) * .015; }
    secretsLook(s, d);
  }
  Snd.hum(near, pan);
}

/** What people build, as it is drawn: blocks, and the parts that no block could make or that move, but for what is no wall to anyone. */
const Masonry = {
  squares: () => [...sites.values()].flatMap(s => s.blocks || []),
  /** The blocks within `r` of a spot but for cloth and flames, each with its middle counted from there, and whether it stops a body. */
  blocks(x, y, z, r) {
    const all = []; for (const { a, at, lo, hi } of Masonry.squares()) {
      const p = [x - at[0], y - at[1], z - at[2]]; if (p.some((v, k) => v < lo[k] - r || v > hi[k] + r)) continue;
      for (let i = 0; i < a.length; i += BLOCK.n) {
        const far = r + hypot(a[i + BLOCK.wide], a[i + BLOCK.high], a[i + BLOCK.deep]), dx = a[i] - p[0], dy = a[i + 1] - p[1], dz = a[i + 2] - p[2]; if (dx * dx + dy * dy + dz * dz > far * far) continue;
        const { isOpen, solid, h, ways } = drawn(a, i); if (!isOpen) all.push({ p: [dx, dy, dz], h, ways, stops: solid % 2 > 0 });
      }
    }
    return all;
  },
  /** The triangles of parts within `r` of a spot, as `Rocks.about` gives those of stones. */
  parts(x, y, z, r) {
    const all = []; for (const s of sites.values()) {
      if (!s.grp || hypot(s.x - x, s.z - z) > s.r + 40) continue;
      for (const n in s.named) if (!LOOSE.has(n)) for (const m of s.named[n]) { const ball = m.geometry.boundingSphere; if (!ball || !m.visible || isGoing(s, n, m)) continue; const { center, radius } = ball, { x: a, y: b, z: c } = m.position; if (hypot(s.x + a - x, s.y + b - y, s.z + c - z) > center.length() + radius + r) continue; const p = stoodUp(m, s.y); all.push({ p, s: 1, t: { x: s.x, z: s.z }, I: closeTo(p, x - s.x, y, z - s.z, r) }); }
    }
    return all;
  },
};
/** What shuts the way to a secret is passed from the moment that is done, though it takes a while to go. */
const GOING = new Set(['door', 'slab', 'lid', 'cairn', 'heap', 'latch', 'early', 'earlier']), isGoing = (s, n, m) => GOING.has(n) && !!s.secrets[m.userData.p.s]?.done;
/** Parts that a head may be in, or that are in nobody's way. */
const LOOSE = new Set(['flame', 'stream', 'gift', 'carrier', 'parcel', 'traveller', ...FIDDLY]);
/** The corners of a part where it is now in its place, and how high up in the world. */
const corner = new Vector3(); function stoodUp(m, y) {
  m.updateMatrix(); const where = m.matrix.elements.join(), { array } = m.geometry.attributes.position; if (m.userData.stood?.where === where) return m.userData.stood.p;
  const p = new Float32Array(array.length); for (let i = 0; i < p.length; i += 3) { corner.fromArray(array, i).applyMatrix4(m.matrix).toArray(p, i); p[i + 1] += y; } m.userData.stood = { where, p }; return p;
}
/** Which triangles are within `r` of a spot, by where each corner begins. */
function closeTo(p, x, y, z, r) { const I = [], o = [x, y, z]; for (let i = 0; i < p.length; i += 9) if (o.every((v, k) => min(p[i + k], p[i + 3 + k], p[i + 6 + k]) < v + r && max(p[i + k], p[i + 3 + k], p[i + 6 + k]) > v - r)) I.push(i, i + 3, i + 6); return I; }
onLeaving(() => { Gen.forget('site'); sites.forEach(killSite); sites.clear(); siteBusy = 0; siting.now(); });
