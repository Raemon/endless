// The line in the corner: what the middle of the view rests on. Ten times a second a ray is run against what is already here (the squares of ground,
// the blocks, the plants, whatever moves), nearest first, so that each kind only has to look as far as the last thing found. It makes next to nothing new.
const ray = { x: 0, y: 0, z: 0, dx: 0, dy: 0, dz: 0, t: 0, a: '', b: '', c: '', site: null, block: null, at: 0 };
const found = (t, a, b = '', c = '', site = null) => { ray.t = t; ray.a = a; ray.b = b; ray.c = c; ray.site = site; ray.block = null; };
const MATTER = ['rock', 'stone', 'brick', 'plaster', 'wood', 'tile', 'thatch', 'metal', 'cloth', 'glass', 'earth', 'rubble', 'maker stone', 'cut stone'];
const PART = { gift: ['tool'], carrier: ['bag'], door: ['door'], slab: ['stone', 'wall'], latch: ['wood', 'bar'], lid: ['stone', 'cover'], cairn: ['stone', 'cairn'], heap: ['earth', 'mound'], late: ['stone'], early: ['stone'], later: ['wood'], earlier: ['wood'], mark: ['stone', 'mark'], dial: ['stone', 'wheel'], bar: ['metal', 'bar'], tile: ['stone', 'tile'], sign: ['stone', 'carving'], bell: ['metal', 'bell'], plate: ['stone', 'plate'], pip: ['stone', 'mark'], crank: ['metal', 'crank'], beam: ['wood', 'balance'], needle: ['metal', 'needle'], pan: ['metal', 'pan'], stone: ['stone', 'weight'], ring: ['stone', 'wall'], sunmark: ['stone', 'disc'], mirror: ['glass', 'mirror'], bulb: ['glass', 'lamp'], prism: ['crystal'], gate: ['wood', 'gate'], lever: ['wood', 'lever'], wheel: ['wood', 'wheel'], post: ['stone', 'post'], parcel: ['wood', 'parcel'], flame: ['fire'], lamp: ['glass', 'lamp'], table: ['stone', 'table'], mound: ['stone', 'ring'], run: ['stone', 'channel'], stream: ['water', 'channel'], vent: ['stone', 'vent'] };
/** The six ways tools::parcel wraps things. */
const PARCEL = [['paper', 'parcel'], ['wood', 'chest'], ['clay', 'jar'], ['cloth', 'sack'], ['wicker', 'basket'], ['cloth', 'roll']];
/** What a hand is laid on, for each kind of working. */
const KNOB = { wheels: PART.dial, figure: PART.tile, rings: PART.lever, mirrors: PART.mirror, flow: PART.gate, bells: PART.bell, tally: PART.crank, scales: PART.stone, push: PART.slab, latch: PART.latch, cairn: PART.cairn, slab: PART.lid, earth: PART.heap };

/** Along the ground, in steps that lengthen, then closing in on where it went under. */
function rayGround() {
  const T = Q.view - 1; let l = 0, q = null, was = 0, wet = false; const start = lieOf(ray.x, ray.z, 0, T); if (start && start.lie.length) wet = waterIn(start, ray.x, ray.z) > ray.y;
  const over = (t, x = ray.x + ray.dx * t, z = ray.z + ray.dz * t) => { const y = ray.y + ray.dy * t; return y - (wet || !q.lie.length ? heightIn(q, x, z) : max(heightIn(q, x, z), waterIn(q, x, z))); };
  for (let t = .3; t < 2e4; t += max(.4, t * .04)) {
    const x = ray.x + ray.dx * t, z = ray.z + ray.dz * t; if (ray.dy > 0 && ray.y + ray.dy * t > 2500) return;
    while (l < T && t > side(l + 1) * (l ? 1.1 * Q.land : .6 * Q.trees) + side(l + 1) * 1.5) l++; // no finer square is kept this far off
    if (!q || q.step !== side(l) / 48 || x < q.x || z < q.z || x >= q.x + q.step * 48 || z >= q.z + q.step * 48) q = lieOf(x, z, l, T); if (!q) return;
    if (over(t) > 0) { was = t; continue; }
    let a = was, b = t; for (let i = 0; i < 9; i++) { const m = (a + b) / 2, mx = ray.x + ray.dx * m, mz = ray.z + ray.dz * m; if (mx < q.x || mz < q.z || mx >= q.x + q.step * 48 || mz >= q.z + q.step * 48) { a = m; continue; } if (over(m) > 0) a = m; else b = m; }
    ray.lie = q; ray.wet = wet; found(b, 'ground'); return;
  }
}
/** What kind of ground: read off the same numbers the shader paints it with. */
function nameGround() {
  const q = ray.lie, x = ray.x + ray.dx * ray.t, z = ray.z + ray.dz * ray.t, h = heightIn(q, x, z), lv = q.lie.length && !ray.wet ? waterIn(q, x, z) : -999, a = clamp(round((x - q.x) / q.step), 0, 48), b = clamp(round((z - q.z) / q.step), 0, 48), i = a * 49 + b;
  if (lv > h) { ray.a = 'water'; ray.b = q.lie[i * 6] === 0 ? 'sea' : hypot(q.lie[i * 6 + 2], q.lie[i * 6 + 3]) > .05 ? 'river' : 'lake'; ray.c = (lv - h).toFixed(1) + ' m deep'; return; }
  const A = min(a, 47), B = min(b, 47), k = (A * 49 + B) * 3 + 1, deg = round(Math.atan(hypot(q.h[k + 147] - q.h[k], q.h[k + 3] - q.h[k]) / q.step) * 180 / PI), m = q.mat, o = i * 16, loose = max(m[o + 3], m[o + 7]) > 128;
  ray.a = m[o + 8] > 115 || W.frost > .6 && !loose ? 'snow' : deg > 43 ? 'rock' : loose ? m[o + 7] > 115 ? 'sand' : m[o + 10] > 150 ? 'mud' : 'soil' : m[o + 9] > 100 ? 'leaf litter' : 'grass'; ray.b = 'ground'; ray.c = deg + '°';
}

/** Where a line first crosses the span -h to h, for each of three sides. */
const slab = (x, y, z, dx, dy, dz, hx, hy, hz) => {
  let a = 0, b = ray.t; for (let k = 0; k < 3; k++) { const p = k ? k > 1 ? z : y : x, d = k ? k > 1 ? dz : dy : dx, h = k ? k > 1 ? hz : hy : hx; if (abs(d) < 1e-9) { if (abs(p) > h) return -1; continue; } const u = (-h - p) / d, v = (h - p) / d; a = max(a, min(u, v)); b = min(b, max(u, v)); if (a > b) return -1; }
  return a;
};
function rayBlocks(b, site) {
  const ox = ray.x - b.at[0], oy = ray.y - b.at[1], oz = ray.z - b.at[2], { lo, hi, a } = b, { dx, dy, dz } = ray;
  if (slab(ox - (lo[0] + hi[0]) / 2, oy - (lo[1] + hi[1]) / 2, oz - (lo[2] + hi[2]) / 2, dx, dy, dz, (hi[0] - lo[0]) / 2, (hi[1] - lo[1]) / 2, (hi[2] - lo[2]) / 2) < 0) return;
  for (let i = 0, n = b.mesh.geometry.instanceCount * 12; i < n; i += 12) {
    const x = ox - a[i], y = oy - a[i + 1], z = oz - a[i + 2], hx = a[i + 4], hy = a[i + 5], hz = a[i + 6], turn = a[i + 3]; let t;
    { const far = x * x + y * y + z * z, on = -(x * dx + y * dy + z * dz); if (far - on * on > hx * hx + hy * hy + hz * hz) continue; }
    if (!turn) t = slab(x, y, z, dx, dy, dz, hx, hy, hz); // turned ones are turned back, as `spin` in look.js turned them
    else { const c = cos(turn), s = sin(turn), ax = floor(a[i + 7] % 128 / 32); t = ax < 1 ? slab(x * c - z * s, y, x * s + z * c, dx * c - dz * s, dy, dx * s + dz * c, hx, hy, hz) : ax < 2 ? slab(x, y * c + z * s, z * c - y * s, dx, dy * c + dz * s, dz * c - dy * s, hx, hy, hz) : slab(x * c + y * s, y * c - x * s, z, dx * c + dy * s, dy * c - dx * s, dz, hx, hy, hz); }
    if (t > 0) { found(t, 'block', '', '', site); ray.block = b; ray.at = i; }
  }
}
/** The generator says which piece of what a block is, as a path from the whole to the part. Where it does not, its shape is a fair guess. */
function nameBlock() {
  const a = ray.block.a, i = ray.at, { mat, piece } = kindOfBlock(a[i + 7]), path = ray.site?.pieces?.[piece]; ray.a = MATTER[mat] || 'stone';
  if (!ray.site) { ray.b = 'cliff'; if (a[i + 11] > 1) ray.c = 'snow'; return; }
  if (piece && path) { const p = path.split('/'); ray.b = p.length > 2 ? p[p.length - 1] + ' · ' + p[p.length - 2] : p[p.length - 1]; ray.c = p.length > 1 ? p[0] : ''; return; }
  const [x, y, z] = [a[i + 4], a[i + 5], a[i + 6]], long = max(x, z), thin = min(x, z); ray.b = y > .5 && long > .6 && thin < .5 ? 'wall' : y > thin * 3 && long < .5 ? 'post' : long > thin * 4 && y < .4 ? 'beam' : long > 1 && y < .4 ? 'floor' : 'block'; ray.c = placeOf(ray.site);
}
/** Only what can be seen: what a place is for is not to be read off a label. */
const placeOf = s => s.form || (['Town', 'Farm', 'Camp', 'Beacon'].includes(s.kind) ? s.kind.toLowerCase() : 'works');

const back = new Matrix4(), from = new Vector3(), along = new Vector3(), mid = new Vector3();
/** How far along the ray passes within `r` of a spot, or -1. */
const near = (x, y, z, r) => { const px = x - ray.x, py = y - ray.y, pz = z - ray.z, t = px * ray.dx + py * ray.dy + pz * ray.dz; return t > 0 && t - r < ray.t && px * px + py * py + pz * pz - t * t < r * r ? t : -1; };
/** Where the ray meets something made of triangles, or -1. */
function rayMesh(o) {
  const g = o.geometry, ball = g?.boundingSphere, p = g?.attributes.position?.array; if (!o.visible || !p || !ball) return -1; const e = o.matrixWorld.elements; mid.copy(ball.center).applyMatrix4(o.matrixWorld); if (near(mid.x + org.x, mid.y, mid.z + org.z, ball.radius * hypot(e[0], e[1], e[2]) * 1.02) < 0 && hypot(mid.x + org.x - ray.x, mid.y - ray.y, mid.z + org.z - ray.z) > ball.radius) return -1;
  from.set(ray.x - org.x, ray.y, ray.z - org.z).applyMatrix4(back.copy(o.matrixWorld).invert()); along.set(ray.dx, ray.dy, ray.dz); const m = back.elements, { x: vx, y: vy, z: vz } = along, dx = m[0] * vx + m[4] * vy + m[8] * vz, dy = m[1] * vx + m[5] * vy + m[9] * vz, dz = m[2] * vx + m[6] * vy + m[10] * vz; let best = -1;
  for (let i = 0; i < p.length; i += 9) {
    const ax = p[i], ay = p[i + 1], az = p[i + 2], ex = p[i + 3] - ax, ey = p[i + 4] - ay, ez = p[i + 5] - az, fx = p[i + 6] - ax, fy = p[i + 7] - ay, fz = p[i + 8] - az, hx = dy * fz - dz * fy, hy = dz * fx - dx * fz, hz = dx * fy - dy * fx, det = ex * hx + ey * hy + ez * hz; if (abs(det) < 1e-12) continue;
    const sx = from.x - ax, sy = from.y - ay, sz = from.z - az, u = (sx * hx + sy * hy + sz * hz) / det; if (u < 0 || u > 1) continue; const qx = sy * ez - sz * ey, qy = sz * ex - sx * ez, qz = sx * ey - sy * ex, v = (dx * qx + dy * qy + dz * qz) / det; if (v < 0 || u + v > 1) continue; const t = (fx * qx + fy * qy + fz * qz) / det; if (t > 0 && t < (best < 0 ? ray.t : best)) best = t;
  }
  return best;
}
function raySites() {
  for (const s of sites.values()) {
    if (!s.grp) continue; for (const b of s.blocks) rayBlocks(b, s); if (near(s.x, s.y + 5, s.z, s.r + 40) < 0 && hypot(s.x - ray.x, s.z - ray.z) > s.r + 40) continue;
    for (const n in s.named) for (const m of s.named[n]) { const t = rayMesh(m); if (t < 0) continue; const [a, b] = n === 'parcel' ? PARCEL[parcelOf({ site: s })[0] % 6] : PART[n] || [n]; found(t, a, b || '', '', s); if (n === 'gift' || n === 'carrier') { const h = s.hots.find(h => h.act === (n === 'gift' ? 'take' : 'wear') && abs(h.p[0] - m.position.x) + abs(h.p[2] - m.position.z) < 1); if (h) ray.a = (n === 'gift' ? GIFT : WEAR)[h.d][0]; } }
    for (const q of s.people) { const t = rayMesh(q.m); if (t > 0) found(t, 'person', '', '', s); }
  }
}
function rayMoving() {
  for (const b of beasts) { const t0 = near(b.x, b.y + b.H, b.z, b.k * 1.5 + b.H * .6); if (t0 < 0) continue; let t = t0 > 50 ? near(b.x, b.y + b.H * 1.1, b.z, b.k * .6 + t0 * .004) : -1; if (t < 0) for (const of of b.pieces) for (const o of of) { const q = rayMesh(o); if (q > 0 && (t < 0 || q < t)) t = q; } if (t > 0) found(t, b.f.name, b.f.role ? 'hunter' : 'grazer', doing(b)); }
  for (const b of boulders) { const t = near(b.x, b.y, b.z, b.r); if (t > 0) found(max(.1, t - b.r), 'stone', 'boulder', b.go ? 'rolling' : ''); }
  for (const t of temp) if (t.what) { let q = rayMesh(t.o); for (const o of t.o.children) q = max(q, rayMesh(o)); if (q > 0) found(q, t.what[0], t.what[1], t.what[2]); }
  for (const f of fires) { const t = near(f.x, f.y + 3, f.z, 4); if (t > 0) found(t, 'fire'); else { const h = hypot(ray.dx, ray.dz), px = f.x - ray.x, pz = f.z - ray.z, u = (px * ray.dx + pz * ray.dz) / max(h * h, 1e-6), y = ray.y + ray.dy * u - f.y; if (u > 0 && u < ray.t && y > 0 && y < 75 && hypot(px - ray.dx * u, pz - ray.dz * u) < 2 + y * .12) found(u, 'smoke'); } }
  for (const f of flocks) if (f.im && near(f.x, f.y, f.z, f.r * 1.3 + 6) > 0) { const m = f.im.instanceMatrix.array; for (let i = 0; i < f.n * 16; i += 16) { const x = m[i + 12] + org.x, y = m[i + 13], z = m[i + 14] + org.z, t = near(x, y, z, .5 + .012 * hypot(x - ray.x, y - ray.y, z - ray.z)); if (t > 0) found(t, 'bird', f.go ? 'flying' : 'circling'); } }
}
/** Plants, each taken for a stem with a rounded crown on it. */
function rayPlants() {
  const flat = hypot(ray.dx, ray.dz); if (flat < .02) return; const ux = ray.dx / flat, uz = ray.dz / flat, up = ray.dy / flat;
  for (const n of nodes.values()) {
    if (!n.g?.visible || !n.stands.length) continue; const s = side(n.l), ox = ray.x - n.x * s, oz = ray.z - n.z * s; let a = 0, b = ray.t * flat; // the stretch of the ray, on the map, that is over this square
    if (abs(ux) > 1e-9) { const p = (-8 - ox) / ux, q = (s + 8 - ox) / ux; a = max(a, min(p, q)); b = min(b, max(p, q)); } else if (ox < -8 || ox > s + 8) continue; if (abs(uz) > 1e-9) { const p = (-8 - oz) / uz, q = (s + 8 - oz) / uz; a = max(a, min(p, q)); b = min(b, max(p, q)); } else if (oz < -8 || oz > s + 8) continue; if (a > b || a > 3000) continue;
    for (const d of n.stands) {
      const k = d.kind; if (!k?.geo) continue; const y0 = ray.y + up * a, y1 = ray.y + up * b; if (max(y0, y1) < d.lo - 1 || min(y0, y1) > d.hi + k.top * d.big) continue; const at = d.at, step = n.l ? 4 : 16, box = k.geo.boundingBox, wide = (box.max.x - box.min.x + box.max.z - box.min.z) / 4, rock = d.slot === 5;
      for (let i = 0; i < at.length; i += step) {
        let px = (n.l ? at[i] : at[i + 12]) - ox, pz = (n.l ? at[i + 2] : at[i + 14]) - oz, t = px * ux + pz * uz, off = abs(px * uz - pz * ux); if (t < .2 || t / flat > ray.t + 9) continue; const o = i / step * 4, own = d.own, tall = n.l ? at[i + 3] : at[i + 5], w = tall * own[o + 3], r = wide * w * .85, high = k.top * tall; if (off > r + high * .3) continue;
        if (!rock) { const [lx, lz] = leanOf(own[o], own[o + 2]), up_ = clamp(ray.y + up * t - (n.l ? at[i + 1] : at[i + 13]), 0, high); px += lx * up_; pz += lz * up_; t = px * ux + pz * uz; off = abs(px * uz - pz * ux); if (off > r || t < .2) continue; } if (t / flat > ray.t) continue; // where it leans to at that height
        const f = (ray.y + up * t - (n.l ? at[i + 1] : at[i + 13])) / high; if (f < -.05 || f > 1) continue;
        if (rock) { if (off < r * .9) found(max(.1, t - r * .6) / flat, 'stone', 'boulder'); continue; } const [m1, stem, m2, crown, kind] = k.called, tree = d.slot < 3, low = tree ? (k.bare + 1) / 2 : .4, e = (f - low) / (1 - low), wideHere = r * sqrt(max(0, 1 - e * e)) * (!tree || f > k.bare * .85 ? 1 : 0);
        if (tree && f < .6 && off < k.r * w * 1.2) found(t / flat, m1, stem, kind); else if (off < wideHere) found(max(.1, t - sqrt(wideHere * wideHere - off * off) * .7) / flat, m2, crown || kind, crown && kind);
      }
    }
  }
}
function nameSky() {
  const { dx, dy, dz } = ray, on = v => dx * v.x + dy * v.y + dz * v.z, c = W.cover; if (c < .85 && on(U.uSun.value) > .9994) ray.a = 'sun'; else if (c < .85 && on(U.uMoon.value) > .9994) ray.a = 'moon'; else ray.a = 'sky';
  ray.b = W.snow > .1 ? 'snow' : W.rain > .1 ? 'rain' : c > .75 ? 'overcast' : c > .4 ? 'cloud' : U.uNight.value > .7 ? 'stars' : 'clear';
}
function pickOut() {
  const p = cam.position; Object.assign(ray, { x: p.x + org.x, y: p.y, z: p.z + org.z, dx: dir.x, dy: dir.y, dz: dir.z, t: Infinity, a: '', b: '', c: '', site: null, block: null, lie: null });
  rayGround(); for (const n of nodes.values()) if (n.blocks.length && n.g?.visible) for (const b of n.blocks) rayBlocks(b, null); raySites(); rayMoving(); rayPlants();
  if (ray.t === Infinity) nameSky(); else if (ray.block) nameBlock(); else if (ray.a === 'ground') nameGround();
}
/** What it is called when there is something to do with it, which reaches a little wider than the ray does. */
const HOT = { rest: ['seat'], hear: PART.sign, view: ['metal', 'glass'], push: ['stone', 'boulder'], deliver: ['person', 'waiting'] };
let labelT = 0, line1 = '', line2 = '', verb = null; const isName = n => n && n[0] !== n[0].toLowerCase(); // `an old camp` is a description, not a name
function label() {
  if ((labelT -= dt) > 0) return; labelT = .1; pickOut(); const v = hot ? verbOf(hot) : '';
  if (hot) { const [a, b = ''] = hot.act === 'take' ? GIFT[hot.d] : hot.act === 'wear' ? [WEAR[hot.d][0]] : hot.act === 'errand' ? PARCEL[parcelOf(hot)[0] % 6] : hot.act === 'work' ? KNOB[hot.site.secrets[hot.s].how] : HOT[hot.act]; found(hypot(hot.x - ray.x, hot.y - ray.y, hot.z - ray.z), a, b === true ? '' : b, '', hot.site); }
  const { t, a, b, c } = ray; let site = ray.site; if (!site && t < 1e4) { const x = ray.x + ray.dx * t, z = ray.z + ray.dz * t; for (const s of sites.values()) if (s.grp && hypot(s.x - x, s.z - z) < s.r) site = s; }
  const name = site ? site.name : t < 500 ? moodNow.name : '', far = t === Infinity ? '' : t < 10 ? t.toFixed(1) + ' m' : t < 1000 ? round(t) + ' m' : (t / 1000).toFixed(1) + ' km', one = a + (b && ' · ' + b) + (c && ' · ' + c), two = far + (isName(name) ? ' · ' + name : '');
  const [e1, e2, e3] = $('label').children; if (one !== line1) e1.textContent = line1 = one; if (two !== line2) e2.textContent = line2 = two; if (v !== verb) { verb = v; e3.textContent = v && (touch ? 'tap ' : 'e ') + v; $('dot').classList.toggle('near', !!v && v !== 'full'); }
}
