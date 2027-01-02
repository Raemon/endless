// What goes on whether or not anyone is there. Weather crosses the country on the wind; animals get thirsty, wary and hungry;
// lightning finds the tallest thing; stones roll downhill. Each acts on the others, so one thing leads to another.

/* ---- Weather. Fronts are places: they drift with the wind, and you can walk out from under one. ---- */
const W = { a: random() * 6.28, v: .4, cover: .35, rain: 0, snow: 0, wet: 0, frost: 0, mist: 0, here: null, sea: 0, flash: 0, dx: random() * 9e4, dz: random() * 9e4 };
const hash2 = (x, y) => { let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263); h = Math.imul(h ^ h >>> 13, 1274126177); return ((h ^ h >>> 16) >>> 0) / 4294967296; };
const vnoise = (x, y) => { const i = floor(x), j = floor(y), u = smooth(0, 1, x - i), v = smooth(0, 1, y - j); return mix(mix(hash2(i, j), hash2(i + 1, j), u), mix(hash2(i, j + 1), hash2(i + 1, j + 1), u), v); };
/** How overcast it is at a place, 0 to 1. Damp country makes its own cloud. */
const overcast = (x, z) => { const u = (x - W.dx) / 2600, v = (z - W.dz) / 2600; return clamp((vnoise(u, v) * .7 + vnoise(u * 2.3 + 9, v * 2.3) * .3 - .36 + (moodNow.m - .5) * .42) * 2.1 + .28, .04, 1); };
const looking = every(.7), hearing = every(.1), bolts = every(0, 12);
function weather() {
  if (looking()) { W.here = spotAt(me.x, me.z); let lo = W.here.h; let seas = 0; for (let i = 0; i < 6; i++) { const a = i * 1.047, q = spotAt(me.x + sin(a) * 160, me.z + cos(a) * 160); lo = min(lo, q.h); if (q.h < -1 && q.level === 0 && q.bank > 60) seas++; } W.low = lo; W.sea = seas / 6; }
  const h = W.here; W.a += dt * .012 * (vnoise(time * .02, 3) - .5) * 2; W.v = .12 + .75 * vnoise(time * .013, 8) ** 1.6 + W.rain * .3 + smooth(120, 420, me.y) * .25; const ws = (3 + W.v * 11) * (me.sit > .6 && isEldest() ? 20 : 1); W.dx += sin(W.a) * ws * dt; W.dz += cos(W.a) * ws * dt; blowTogether();
  const c = overcast(me.x, me.z), m = moodNow.m, cold = h.temp - U.uNight.value * .07, k = min(1, dt * (me.sit > .6 ? 2 : .25)); W.cover = mix(W.cover, c, k); const fall = smooth(.74, .97, W.cover) * smooth(.12, .4, m); W.rain = mix(W.rain, cold > .2 ? fall : 0, k); W.snow = mix(W.snow, cold <= .2 ? fall : 0, k);
  W.wet = clamp(W.wet + dt * (W.rain > .05 ? W.rain * .05 : -.006 * (1 + 3 * U.uDay.value * (1 - W.cover))), 0, 1); W.frost = mix(W.frost, smooth(.245, .17, cold) * (1 - U.uDay.value * .6) + W.snow * .5, min(1, dt * .1));
  const y = sunY(), dawn = smooth(-.22, -.02, y) * smooth(.34, .08, y) * (cos(angle()) > 0 ? 1 : .25) + U.uNight.value * .22; W.mist = mix(W.mist, dawn * smooth(.25, .7, m) * (1 - W.v * .7) * smooth(140, 10, h.bank + 30 * h.slope) + W.wet * .15 * U.uDay.value * smooth(.2, 0, W.rain), min(1, dt * .15));
  W.flash *= exp(-dt * 7);
  U.uWind.value.set(sin(W.a), cos(W.a)); U.uGust.value = W.v; U.uDrift.value.set(wrapTo(W.dx, 2700 * 40), wrapTo(W.dz, 2700 * 40)); U.uCover.value = W.cover; U.uRain.value = max(W.rain, W.snow * .8); U.uWet.value = W.wet; U.uFrost.value = W.frost; U.uMist.value = W.mist; U.uMistY.value = W.low + 2; U.uFlash.value = W.flash;
  U.uBow.value = mix(U.uBow.value, W.wet > .25 && W.cover < .8 && W.rain < .5 ? smooth(.02, .1, y) * smooth(.66, .45, y) * smooth(.85, .5, W.cover) * smooth(.25, .5, W.wet) : 0, min(1, dt * .4));
  const autumn = moodNow.season === 2, day = U.uDay.value; Air.set({ rain: W.rain, snow: W.snow, leaves: autumn ? smooth(.35, .8, W.v) * (.4 + h.woods) : 0, dust: m < .28 ? smooth(.45, .9, W.v) * (1 - W.wet) : 0, fly: moodNow.t > .5 && m > .4 ? U.uNight.value * smooth(90, 10, h.bank) * (1 - W.rain * 3) * smooth(.7, .3, W.v) : 0, seeds: day * smooth(.35, .7, m) * (1 - W.cover), leaf: pal[5].toArray() });
  if (hearing()) listen(h);
  if (bolts()) { bolts.after(7 + random() * 16); if (W.rain > .55 && moodNow.t > .42) lightning(); }
}
/** What is to be heard where they stand: see `ambience`. */
function listen(h) {
  const isRunning = h.fx || h.fz, near = smooth(45, 2, h.bank), cave = isUnderground() ? 1 : 0;
  Snd.ambience({
    rain: W.rain, wind: min(1, W.v), woods: clamp(h.woods, 0, 1), snow: W.snow, day: U.uDay.value, dawn: smooth(.4, .25, sunY()), night: U.uNight.value, roof: cave ? 0 : me.under || 0, cave,
    stream: isRunning ? near * near * clamp(.35 + h.slope * 1.3, 0, 1) : 0, lake: isRunning ? 0 : near, sea: smooth(0, .5, W.sea) * smooth(30, 2, me.y),
    warm: smooth(.3, .5, h.temp) * (1 - W.frost), damp: smooth(70, 10, h.bank), dread: dreadHere(),
  });
}
/** It goes for the highest thing about, wherever that is. */
function lightning() {
  const a = random() * 6.28, r = 120 + random() * 650, cx = me.x + sin(a) * r, cz = me.z + cos(a) * r; let best = null; for (let i = 0; i < 14; i++) { const x = cx + (random() - .5) * 150, z = cz + (random() - .5) * 150, q = spotAt(x, z), t = q.h + (random() < q.woods ? 16 : 0); if (!best || t > best.t) best = { x, z, t, y: q.h, tree: t > q.h + 1, level: q.level }; }
  for (const s of sites.values()) if (s.tall > 9 && !s.wait && hypot(s.x - cx, s.z - cz) < 160) { const t = s.y + s.tall; if (t > best.t) best = { x: s.x, z: s.z, t, y: s.y }; }
  boltAt(best); tell('say', 'strike', best);
}
function boltAt(best) {
  const d = hypot(best.x - me.x, best.z - me.z); W.flash = 1.6 * smooth(1400, 100, d) + .35; const n = 11, p = []; let x = best.x + (random() - .5) * 60, z = best.z + (random() - .5) * 60; for (let i = 0; i <= n; i++) { const t = i / n; p.push([mix(x, best.x, t) + (i % n ? (random() - .5) * 17 : 0), mix(best.t + 330, best.t, t), mix(z, best.z, t) + (i % n ? (random() - .5) * 17 : 0)]); }
  const pos = []; for (let i = 0; i < n; i++) for (const [ax, az] of [[.5, 0], [0, .5]]) { const [A, B] = [p[i], p[i + 1]], q = (v, s) => [v[0] - best.x + ax * s, v[1], v[2] - best.z + az * s]; pos.push(...q(A, -1), ...q(A, 1), ...q(B, 1), ...q(A, -1), ...q(B, 1), ...q(B, -1)); } const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); const mt = new THREE.MeshBasicMaterial({ color: new Color(9, 10, 14), side: 2, transparent: true }); tempAdd(new THREE.Mesh(g, mt), best.x, 0, best.z, .34, t => { mt.opacity = (sin(t.t * 90) * .5 + .5) * (1 - t.t / .34); });
  later(d / 340, () => Snd.thunder(clamp(1.1 - d / 1100, .15, 1), d, sideOf(best.x, best.z))); alarm(best.x, best.z, 260, 'thunder'); if (best.tree && best.y > best.level) later(.5, () => fire(best.x, best.z, best.y));
}
const fires = [];
/** A fire spits now and then, heard as far off as `reach`. */
function crackle(x, z, v, reach, often = 5) { const k = 1 - hypot(x - me.x, z - me.z) / reach; if (k > 0 && random() < dt * often) Snd.puff(600 + random() * 1800, v * k, .04, 5, 0, sideOf(x, z)); }
function fire(x, z, y) {
  const g = new THREE.Group(), smoke = plume(34, 1.6, 0x3a3634), glow = plume(16, 1, 0xff7a20); glow.material.blending = 2; glow.material.uniforms.c.value.setRGB(9, 3, .6); g.add(smoke, glow); const f = { x, z, y, heat: 1 }; fires.push(f);
  tempAdd(g, x, y + 1, z, 420, t => { f.heat = max(0, f.heat - dt * (.003 + W.rain * .014)); smoke.tick(75, 15, .55 * smooth(0, .25, f.heat + .1), .045); glow.tick(6 * f.heat + 1, .5, .8 * f.heat, .8); if (f.heat < .02) t.t = 999; crackle(x, z, .05, 60, 9); }).end = () => { fires.splice(fires.indexOf(f), 1); };
}

/* ---- Birds: some wheel over the dead, some sit in the trees until something crashes about below ---- */
let flocks = []; const m4 = new THREE.Matrix4(), q4 = new THREE.Quaternion(), e4 = new THREE.Euler(), v4 = new Vector3(), s4 = new Vector3();
M.bird = made('bird', 0, '1.', '.2'); { const f = M.bird.onBeforeCompile; M.bird.onBeforeCompile = s => { f(s); s.vertexShader = s.vertexShader.replace('vO=position;', 'vO=position; { float ph=float(gl_InstanceID)*1.7; float g=smoothstep(-.35,.35,sin(uT*.8+ph)); transformed.y+=abs(position.x)*(sin(uT*10.+ph)*.75*g+.12); }').replace('attribute vec3 color3;', 'attribute vec3 color3; uniform float uT;'); s.uniforms.uT = U.uTime; }; }
function flock(o) { const f = { a: random() * 6, n: 12, r: 8, speed: .35, tilt: .35, ...o, kill() { if (f.im) drop(f.im); f.dead = true; } }; flocks.push(f); creature(3, f.dark ? 1 : 2).then(([g]) => { if (f.dead) return; f.im = new THREE.InstancedMesh(g, M.bird, f.n); f.im.frustumCulled = false; f.im.castShadow = f.y - me.y < 30; scene.add(f.im); }); return f; }
function birds() {
  for (const f of flocks) { if (!f.im) continue; f.a += dt * f.speed; if (f.go) { f.x += f.go[0] * dt; f.z += f.go[1] * dt; f.y += f.go[2] * dt; f.go[2] *= exp(-dt * .25); f.r += dt * 1.2; if (hypot(f.x - me.x, f.z - me.z) > 600) { f.kill(); continue; } }
    for (let i = 0; i < f.n; i++) { const a = f.a + i * 6.28 / f.n + sin(i * 7) * .35, r = f.r * (.6 + .5 * sin(i * 3.7 + time * .13)); v4.set(f.x - org.x + cos(a) * r, f.y + sin(i * 2.3 + time * .5) * (1.2 + f.r * .12), f.z - org.z + sin(a) * r); q4.setFromEuler(e4.set(0, f.go ? atan2(f.go[0], f.go[1]) + sin(i + time) * .3 : -a, f.go ? 0 : f.tilt)); m4.compose(v4, q4, s4.setScalar((f.big || .55) * (.86 + .28 * (i * .618 % 1)))); f.im.setMatrixAt(i, m4); } f.im.instanceMatrix.needsUpdate = true; }
  flocks = flocks.filter(f => !f.dead); roosts();
}
const roost = [], roosting = every(3, 4);
function roosts() { // flushed by whatever passes: you, a hunter, a stampede, a stone
  if (roosting()) { for (let i = roost.length; i--;) if (hypot(roost[i].x - me.x, roost[i].z - me.z) > 190) roost.splice(i, 1); if (roost.length < 6 && U.uNight.value < .5) { const q = scout(1, me.x, me.z, 45, 110, q => q.woods > .3); if (q) roost.push({ x: q.x, z: q.z, y: q.h }); } }
  for (let i = roost.length; i--;) { const r = roost[i]; let by = hypot(r.x - me.x, r.z - me.z) < 13 && hypot(me.vx, me.vz) > 3 ? me : null; if (!by) for (const b of beasts) if (b.sp > b.f.walk * 1.7 && hypot(b.x - r.x, b.z - r.z) < 12) { by = b; break; } if (by) { roost.splice(i, 1); startle(r.x, r.y + 8, r.z, by); } }
}
function startle(x, y, z, by, n = 14) { const a = atan2(x - by.x, z - by.z) + (random() - .5); flock({ x, y, z, n, r: 3, go: [sin(a) * 10, cos(a) * 10, 5], speed: .15 }); const d = hypot(x - me.x, z - me.z); for (let i = 0; i < 7; i++) later(i * .065, () => Snd.puff(700 + random() * 500, .07 * smooth(160, 10, d), .07, 2, 0, sideOf(x, z))); }

/* ---- Animals. Grazers eat, drink at dawn and dusk, rest at noon, and watch for trouble. Hunters watch them. ---- */
const beasts = [], herds = [], herding = every(4, 3);
const bestiary = keep(16, async (i, j, role, kin) => { const r = await Gen.ask('fauna', i, j, role, kin); return { ...r.json, geo: r.parts.map(p => p && madeGeom(p)) }; }), fauna = (id, role, kin) => bestiary(...id.split(',').map(Number), role, kin);
const legIK = (b, l, hx, hy, hz, fx, fy, fz) => { const dx = fx - hx, dy = fy - hy, dz = fz - hz, L = b.L, d = min(hypot(dx, dy, dz), L * 1.995), yaw = atan2(dx, dz + 1e-6), flat = hypot(dx, dz), base = atan2(flat, -dy), k = Math.acos(clamp(d / (2 * L), -1, 1)) * (l.z > 0 ? 1 : -1); l.up.position.set(hx, hy, hz); l.up.rotation.set(-(base + k), yaw, 0); const kx = hx + sin(yaw) * sin(base + k) * L, ky = hy - cos(base + k) * L, kz = hz + cos(yaw) * sin(base + k) * L; l.lo.position.set(kx, ky, kz); l.lo.rotation.set(-(base - k), yaw, 0); };
const newHerd = (f, tag, from, x, z, more) => { const h = { f, tag, from, x, z, all: [], mode: 'graze', goal: { x, z }, t: 5, thirst: random() * .7, tired: 0, fright: null, dir: 0, id: random(), ...more }; herds.push(h); return h; };
async function gatherHerds() {
  if (!playing || travelling || Mist.far < 260 || !herding()) return; // the mist still hides where they would be
  for (let i = herds.length; i--;) { const h = herds[i]; if (hypot(h.x - me.x, h.z - me.z) > 420) { h.all.forEach(b => { drop(b.g); beasts.splice(beasts.indexOf(b), 1); }); h.gone = true; herds.splice(i, 1); } }
  const id = moodNow.id, role = herds.filter(h => !h.f.role).length < 2 ? 0 : herds.some(h => h.f.role) ? -1 : 1; if (role < 0) return; const from = [id, role, role ? 0 : floor(random() * 3)], f = await here(fauna(...from));
  const spot = scout(14, me.x, me.z, 95, 150, q => isOpen(q, .6, .4, role ? 2 : .5) && q.temp > .1, me.yaw + PI, herds.length ? 2 * PI : 2); if (!spot) return; // the first of all are where the eye is
  const h = newHerd(f, floor(random() * 4e9), from, spot.x, spot.z, { mode: f.role ? 'move' : 'graze', goal: { x: spot.x + 30, z: spot.z + 30 }, t: 5 + random() * 15, dir: random() * 6.28 });
  for (let i = 0; i < f.count; i++) { const a = random() * 6.28, d = sqrt(random()) * (4 + f.size * 2.2) * sqrt(f.count / 4); h.all.push(beast(f, h, spot.x + sin(a) * d, spot.z + cos(a) * d, i)); }
}
/** The same numbers in the same order for the same `seed`, wherever they are drawn. */
const diceOf = seed => { let n = 0; return () => hash2(seed | 0, ++n); };
function beast(f, h, x, z, i) {
  const own = oneAnimal(f, i, diceOf(h.tag + i * 7919)), k = f.size * own.k, node = (order = 'YXZ') => { const o = new THREE.Object3D(); o.rotation.order = order; return o; }, g = node(), body = node(), head = node(), crown = node(), L = f.leg * k * .515 * own.leg, legs = []; g.matrixWorldAutoUpdate = false;
  body.scale.set(k * own.wide, k * own.deep, k * own.long); head.scale.setScalar(k * own.head); crown.scale.setScalar(own.horn); crown.position.set(0, f.crown[0], f.crown[1]); head.add(crown); g.add(body, head);
  for (const [hx, hz, ph] of f.hips) { const up = node(), lo = node(); up.scale.set(k * own.stout, L, k * own.stout); lo.scale.copy(up.scale); g.add(up, lo); legs.push({ up, lo, hx: hx * k * own.wide, hz: hz * k * own.long, ph, z: hz }); }
  put(g, x, 0, z); const pieces = [[body], legs.map(l => l.up), legs.map(l => l.lo), [head], f.horned && own.horn > .01 ? [crown] : []];
  pieces.forEach((of, p) => of.forEach(o => { o.geometry = f.geo[p]; })); // not drawn, but there for label.js to hit
  const b = { f, h, k, g, body, head, legs, pieces, L, own, H: f.leg * k * own.leg * .97, x, z, y: farH(x, z), dir: random() * 6.28, sp: 0, gait: random(), nod: 0, look: 0, crouch: 0, t: random() * 9, ox: x - h.x, oz: z - h.z, r: max(.5, f.wide * k * 1.4), top: f.back * k * own.deep, surf: -99, up: 0, wait: random() * 4 }; beasts.push(b); return b;
}
/** Something happened over there. Everything with ears reacts according to how near it was. */
function alarm(x, z, r, why, by) { for (const h of herds) { if (h.by) continue; const d = hypot(h.x - x, h.z - z); if (d < r * .55) flee(h, x, z, why, by); else if (d < r) heed(h, x, z, why, by); } if (why === 'stone') for (let i = roost.length; i--;) if (hypot(roost[i].x - x, roost[i].z - z) < r * .6) startle(roost[i].x, roost[i].y + 8, roost.splice(i, 1)[0].z, { x, z }); }
const heed = (h, x, z, why, by) => { if (h.mode === 'flee') return; if (h.mode !== 'alert') { h.back = h.mode; h.mode = 'alert'; h.t = 2.5 + random() * 3; } h.fright = { x, z, why, by }; }, flee = (h, x, z, why, by) => { h.mode = 'flee'; h.t = 6 + random() * 4; h.fright = { x, z, why, by }; const a = atan2(h.x - x, h.z - z); h.dir = a + (random() - .5) * .5; };
function findWater(h) { let best = null; for (let i = 0; i < 16; i++) { const a = i * .3927 + h.id, s = spotAt(h.x, h.z); if (s.bank < 4) return { x: h.x, z: h.z }; for (const d of [30, 60, 100, 150, 220, 300]) { const x = h.x + sin(a) * d, z = h.z + cos(a) * d, q = spotAt(x, z); if (q.bank < 5 || q.h < q.level + .3) { if (!best || d < best.d) best = { x: h.x + sin(a) * (d - 6), z: h.z + cos(a) * (d - 6), d }; break; } } } return best; }
const loudness = w => { const v = hypot(w.vx, w.vz); return w.sit > .5 ? .35 : v < .5 ? .6 : v > 7 ? 1.7 : 1; };
/** Which walker troubles a herd most, and how far off that is, as if they walked: nearer if they run, further if they sit. */
const scariest = h => { let who = me, least = Infinity; const skirt = h.f.role ? 0 : h.f.size; for (const w of walkers()) { if (w.away) continue; const d = (hypot(h.x - w.x, h.z - w.z) - skirt) / loudness(w); if (d < least) { least = d; who = w; } } return [who, least]; };
function mind(h) { // one decision for the group
  h.t -= dt; const f = h.f, y = sunY(), lead = h.all.find(b => !b.dead); if (!lead) return; let cx = 0, cz = 0, n = 0; for (const b of h.all) if (!b.dead) { cx += b.x; cz += b.z; n++; } h.x = cx / n; h.z = cz / n; if (h.by) return; const [who, dm] = scariest(h);
  h.thirst += dt * (1 / 260) * (1 + U.uDay.value * moodNow.t);
  if (!f.role) {
    if (h.mode !== 'flee') { let near = null, nd = 1e9; for (const o of herds) if (o.f.role) for (const b of o.all) { const d = hypot(b.x - h.x, b.z - h.z) * (o.mode === 'stalk' ? 1.7 : 1); if (d < nd) { nd = d; near = b; } } const big = f.size > 5 ? .3 : 1; if (nd < 17 * big) flee(h, near.x, near.z, 'hunter', near); else if (nd < 34 * big) heed(h, near.x, near.z, 'hunter', near); else if (dm < 9 * big) flee(h, who.x, who.z, 'you'); else if (dm < 21 * big) heed(h, who.x, who.z, 'you'); for (const q of fires) if (hypot(q.x - h.x, q.z - h.z) < 45) flee(h, q.x, q.z, 'fire'); }
    if (h.t < 0) { if (h.mode === 'flee') { h.mode = 'alert'; h.back = 'graze'; h.t = 4; } else if (h.mode === 'alert') { h.mode = h.back === 'water' || h.back === 'drink' ? 'graze' : h.back || 'graze'; h.t = 6; } else if (h.thirst > (y < .32 ? .55 : 1.1) && h.mode !== 'water' && h.mode !== 'drink') { const w = findWater(h); if (w) { h.mode = 'water'; h.goal = w; h.t = 200; } else { h.thirst = .2; h.t = 20; } } else if (h.mode === 'water') { h.mode = 'graze'; h.t = 15; } else if (h.mode === 'drink') { h.thirst = 0; h.mode = 'move'; h.goal = open(h); h.t = 60; } else if (U.uNight.value > .7 || (y > .78 && moodNow.t > .6) || W.rain > .7) { h.mode = 'rest'; h.t = 25 + random() * 30; } else if (random() < .4) { h.mode = 'move'; h.goal = open(h); h.t = 40; } else { h.mode = 'graze'; h.t = 14 + random() * 22; } }
    if (h.mode === 'water' && hypot(h.goal.x - lead.x, h.goal.z - lead.z) < 5) { h.mode = 'drink'; h.t = 16 + random() * 10; } if (h.mode === 'move' && hypot(h.goal.x - lead.x, h.goal.z - lead.z) < 6) { h.mode = 'graze'; h.t = 18; }
  } else {
    h.tired = max(0, h.tired - dt / 110); if (h.mode !== 'flee' && dm < 15) { flee(h, who.x, who.z, 'you'); h.t = 4; }
    if (h.mode === 'stalk') { const p = h.prey; if (!p || p.gone || hypot(p.x - h.x, p.z - h.z) > 330) { h.mode = 'rest'; h.t = 15; } else { const d = hypot(p.x - h.x, p.z - h.z); if (d < 26 || p.mode === 'flee') { h.mode = 'chase'; h.t = 11; h.mark = p.all.filter(b => !b.dead).sort((a, b) => a.k * 9 + hypot(a.x - h.x, a.z - h.z) - b.k * 9 - hypot(b.x - h.x, b.z - h.z))[0]; if (d < 45) flee(p, h.x, h.z, 'hunter', lead); } } }
    if (h.mode === 'chase') { const m = h.mark; if (!m || m.dead) { h.mode = 'rest'; h.t = 20; } else for (const b of h.all) if (hypot(b.x - m.x, b.z - m.z) < 1.3 + m.k * .5) { kill(m, h); break; } if (h.t < 0) { h.tired = 1; h.mode = 'rest'; h.t = 30; } }
    if (h.t < 0) { if (h.mode === 'eat') { h.tired = 1; h.mode = 'rest'; h.t = 60; } else if (h.mode === 'flee') { h.mode = 'rest'; h.t = 10; } else if (h.mode === 'rest' || h.mode === 'move') { const p = herds.filter(o => !o.f.role && o.f.size < 5 && !o.gone).sort((a, b) => hypot(a.x - h.x, a.z - h.z) - hypot(b.x - h.x, b.z - h.z))[0]; if (p && h.tired < .3 && hypot(p.x - h.x, p.z - h.z) < 260) { h.mode = 'stalk'; h.prey = p; h.t = 400; } else { h.mode = 'move'; h.goal = open(h, 90); h.t = 40; } } }
  }
}
const open = (h, r = 70) => { const { x, z } = scout(10, h.x, h.z, 25, r, q => isOpen(q, .5, .45, .55), h.dir, 4) || h; return { x, z }; };
const dead = [];
function kill(b, h) { if (b.h.by) tell('say', 'kill', b.h.tag, b.h.all.indexOf(b)); h.mode = 'eat'; h.t = 75; h.goal = { x: b.x, z: b.z }; fall(b); }
/** It is dead, and the crows see it. */
function fall(b) { b.dead = true; const f = flock({ x: b.x, y: b.y + 34, z: b.z, n: 7, r: 13, speed: .22, dark: 1, big: 1.25 }); dead.push({ x: b.x, z: b.z, y: b.y + 32, f, until: time + 300 }); for (let i = 0; i < 3; i++) Snd.note(-6 + i, .05, 0, 0, i * .2); }
function animals() {
  shareHerds(); gatherHerds(); for (const h of herds) mind(h); for (let i = dead.length; i--;) if (dead[i].until < time || dead[i].f.dead) { dead[i].f.kill(); dead.splice(i, 1); }
  for (const b of beasts) { const px = b.x, pz = b.z, pd = b.dir; move(b); if (me.ride === b) { const da = b.dir - pd, rx = me.x - px, rz = me.z - pz; me.x = b.x + rx * cos(da) + rz * sin(da); me.z = b.z - rx * sin(da) + rz * cos(da); me.yaw += da; } }
  drawHerds();
}
/** How they hold themselves, whoever minds them. */
const HOLDS = { flee: { up: .1 }, chase: { up: -.35 }, stalk: { up: -.45, crouch: .3 }, alert: { up: .22 }, rest: { crouch: .6 }, eat: { nod: 1 }, drink: { nod: 1 }, graze: { nod: 1 } };
function move(b) {
  const f = b.f, h = b.h, k = b.k; b.t += dt; const dx = me.x - b.x, dz = me.z - b.z, d = hypot(dx, dz);
  if (b.dead) { b.fallen = min(1, (b.fallen || 0) + dt * 2.2); b.sp = 0; b.g.rotation.set(0, b.dir, b.fallen * 1.45, 'YXZ'); b.g.position.y = b.y + b.r * .5 * b.fallen; return; }
  const m = h.mode; let w = b.dir, v = 0, nod = 0, { up = 0, crouch = 0 } = HOLDS[m] || {}; const tx = h.x + b.ox * .8, tz = h.z + b.oz * .8;
  if (h.by) ({ w, v, nod } = ledBy(b)); else
  if (m === 'flee') { w = h.dir + sin(b.t * 1.3 + b.ox) * .22; v = f.run * (.88 + .14 * sin(b.ox * 7)) * min(1, k / f.size + .25); } else if (m === 'chase' && h.mark) { w = atan2(h.mark.x - b.x, h.mark.z - b.z); v = f.run * smooth(-1, 3, h.t); } else if (m === 'stalk') { w = atan2(h.prey.x - b.x + b.ox, h.prey.z - b.z + b.oz); v = f.walk * .75; } else if (m === 'eat') { const e = hypot(h.goal.x - b.x, h.goal.z - b.z); w = atan2(h.goal.x - b.x, h.goal.z - b.z); v = e > 1.3 ? f.walk : 0; nod = e < 1.8 ? 1 : 0; }
  else if (m === 'alert') { const q = h.fright; w = atan2(q.x - b.x, q.z - b.z); if (abs(angTo(b.dir, w)) < 1.1) w = b.dir; } else if (m === 'water' || m === 'move') { const gx = h.goal.x + b.ox * .45, gz = h.goal.z + b.oz * .45, e = hypot(gx - b.x, gz - b.z); if (e > 2) { w = atan2(gx - b.x, gz - b.z) + sin(b.t * .4 + b.ox) * .25; v = f.walk * (1.05 + min(.6, e * .01)); } } else if (m === 'drink') { const s = b.t % 9; nod = s < 6.5 ? 1 : 0; } else if (m === 'rest') { crouch = f.role || U.uNight.value > .5 ? .62 : .5 * (b.ox > 0 ? 1 : 0); }
  else { b.wait -= dt; if (b.wait < 0) { b.wait = 3 + random() * 7; b.go = random() < .45; b.aim = atan2(tx + (random() - .5) * 12 - b.x, tz + (random() - .5) * 12 - b.z); } if (b.go) { w = b.aim; v = f.walk * .5; } nod = !b.go || sin(b.t) > -.2 ? 1 : 0; if (b.t % 17 < 2) nod = 0; }
  if (m === 'alert') b.look = clamp(angTo(b.dir, atan2(h.fright.x - b.x, h.fright.z - b.z)), -1.2, 1.2); else b.look *= exp(-dt * 3);
  if (v > .1) { for (const o of h.all) if (o !== b && !o.dead) { const ex = b.x - o.x, ez = b.z - o.z, e = hypot(ex, ez), s = (k + o.k) * .75; if (e < s && e > .01) w += clamp(angTo(w, atan2(ex, ez)), -1, 1) * (1 - e / s) * .8; } const ax = b.x + sin(b.dir) * (k + 3), az = b.z + cos(b.dir) * (k + 3); if ((b.probe = (b.probe || 0) - dt) < 0) { b.probe = .25; const q = spotAt(ax, az); b.bar = q.h < q.level - .3 || q.slope > 1.1 || q.hole; if (b.bar && m === 'flee') h.dir += .8; } if (b.bar) { w = b.dir + 1.6 * dt * 40 * .1 + .9; v *= .55; } }
  const turnK = (k > 4 ? .7 : 2.6) * (v > 4 ? 1.3 : 1); if (v > .05 || m === 'alert') b.dir += clamp(angTo(b.dir, w), -1, 1) * dt * turnK; b.sp = mix(b.sp, v, min(1, dt * (v > b.sp ? 2.6 : 1.7))); b.x += sin(b.dir) * b.sp * dt; b.z += cos(b.dir) * b.sp * dt;
  const near = d < 70, g0 = near ? groundH(b.x, b.z) : farH(b.x, b.z); b.y = mix(b.y, g0, min(1, dt * (k > 4 ? 2.5 : 9))); b.crouch = mix(b.crouch, crouch, min(1, dt * 1.6)); b.nod = mix(b.nod, nod, min(1, dt * 2.2)); b.up = mix(b.up, up, min(1, dt * 4));
  const gallop = smooth(f.walk * 2, f.run * .6, b.sp), S = b.L * mix(2.1, 5.2, gallop), am = min(1, b.sp / (f.walk * .5)), was = b.gait; b.gait += b.sp * dt / S; const G = b.gait * 2 * PI, by = b.H * (1 - b.crouch * .62) + gallop * sin(G) * .07 * k + am * (1 - gallop) * abs(sin(G)) * .012 * k + sin(b.t * 1.5) * .004 * k;
  if (d > 380) return; const fx = sin(b.dir), fz = cos(b.dir), slope = near ? (groundH(b.x + fx * k * .4, b.z + fz * k * .4) - groundH(b.x - fx * k * .4, b.z - fz * k * .4)) / (k * .8) : 0; b.tilt = mix(b.tilt || 0, clamp(Math.atan(slope), -.6, .6), min(1, dt * 6)); const pitch = -b.tilt + gallop * sin(G + .9) * .1;
  shift(b.g, b.x, b.z); b.g.position.y = 0; b.g.rotation.y = b.dir; const Y = b.y + by; b.body.position.set(0, Y, 0); b.body.rotation.set(pitch, 0, am * (1 - gallop) * sin(G) * .02); const ny = f.neck[0] * b.own.deep, nz = f.neck[1] * b.own.long; b.head.position.set(0, Y + (ny * cos(pitch) - nz * sin(pitch)) * k, (ny * sin(pitch) + nz * cos(pitch)) * k); b.head.rotation.set(pitch * .5 + b.nod * (f.down + b.tilt - b.crouch * .5) - b.up + sin(G) * .05 * am + b.nod * sin(b.t * 3) * .03, b.look, 0); b.surf = k > 2.6 ? Y + b.top : -99;
  if (d > 220 && b.t % .1 > dt) return; for (const l of b.legs) { const ph = gallop > .5 ? (l.z > 0 ? .5 : 0) + (l.hx > 0 ? .09 : 0) : l.ph, c = wrapTo(b.gait + ph, 1), st = mix(.62, .32, gallop), RR = S * st * am; let z, lift = 0; if (c < st) z = RR * (.5 - c / st); else { const q = (c - st) / (1 - st); z = RR * (-.5 + smooth(0, 1, q)); lift = sin(q * PI) * b.L * mix(.3, .62, gallop) * am; } const lx = l.hx, lz = l.hz + z + (b.crouch > .3 ? .12 * k * (l.z > 0 ? 1 : -1) * b.crouch : 0), wx = b.x + cos(b.dir) * lx + fx * lz, wz = b.z - sin(b.dir) * lx + fz * lz, hy = Y - l.hz * sin(pitch); legIK(b, l, l.hx, hy, l.hz * cos(pitch), lx, (near ? groundH(wx, wz) : b.y) + lift, lz); }
  if (gallop > .5 && floor(b.gait * 2) !== floor(was * 2) && d < 120) Snd.puff(k > 4 ? 60 : 110, (k > 4 ? .3 : .06) * (1 - d / 120), k > 4 ? .35 : .09, .9, 0, sideOf(b.x, b.z)); if (k > 4 && b.sp > .3 && floor(b.gait * 2) !== floor(was * 2)) thud(b);
}
/** What it is doing, in a word. */
const DOING = { graze: 'grazing', move: 'walking', water: 'walking', drink: 'drinking', rest: 'resting', alert: 'alert', flee: 'fleeing', stalk: 'stalking', chase: 'chasing', eat: 'eating' };
const doing = b => b.dead ? 'dead' : DOING[b.h.mode];

/* ---- Stones that a push would settle. Nothing decides where they go but the hill. ---- */
const boulders = [], loosening = every(2.5, 2);
async function boulder(x, z) {
  const rock = await here(Gen.ask('buried', x, z)); loosening.after(2.5); if (rock.is) return; // under a cliff, and never to be seen
  standStone([...moodNow.id.split(',').map(Number), floor(random() * 1e9)], x, z, .75 + random() * .8);
}
/** `of`: whose country it is from, and its number. */
async function standStone(of, x, z, r) {
  const stone = await here(Gen.ask('cobble', ...of)), m = new THREE.Mesh(madeGeom(stone.mesh), M.thing), y = farH(x, z);
  m.scale.setScalar(r); m.castShadow = m.receiveShadow = true; put(m, x, y + r * .82, z); const b = { m, of, x, z, y: y + r * .82, r, vx: 0, vz: 0, vy: 0 }; b.hot = { act: 'push', r: 2.2 + r, x, y: y + r, z, b }; boulders.push(b); return b;
}
const shove = b => { const a = atan2(b.x - me.x, b.z - me.z); b.go = true; b.t = 0; b.vx = sin(a) * 1.7; b.vz = cos(a) * 1.7; Snd.puff(120, .3, .5, 1, 0, sideOf(b.x, b.z)); };
function stones() {
  if (loosening()) { for (let i = boulders.length; i--;) if (hypot(boulders[i].x - me.x, boulders[i].z - me.z) > 330) { drop(boulders[i].m); boulders.splice(i, 1); }
    const q = boulders.length < 3 && scout(5, me.x, me.z, 50, 130, q => q.slope >= .16 && isOpen(q, 2, .5, .55) && q.h - farH(q.x + q.dx / q.slope * 70, q.z + q.dz / q.slope * 70) >= 14); if (q) { loosening.after(9); boulder(q.x, q.z); } }
  for (const b of boulders) { if (!b.go) continue; const v = hypot(b.vx, b.vz), e = 1.2, gx = (farH(b.x + e, b.z) - farH(b.x - e, b.z)) / (2 * e), gz = (farH(b.x, b.z + e) - farH(b.x, b.z - e)) / (2 * e), g = farH(b.x, b.z) + b.r * .82, air = b.y > g + .1; if (!air) { b.vx -= gx * 8.5 * dt; b.vz -= gz * 8.5 * dt; const fr = exp(-dt * (.12 + (v < 1.5 ? .5 : 0))); b.vx *= fr; b.vz *= fr; }
    b.x += b.vx * dt; b.z += b.vz * dt; b.vy -= 12 * dt; b.y += b.vy * dt; const lv = waterH(b.x, b.z); if (lv > b.y) { b.vx *= exp(-dt * 3); b.vz *= exp(-dt * 3); if (!b.splash) { b.splash = 1; Snd.puff(700, .5 * smooth(200, 10, hypot(b.x - me.x, b.z - me.z)), 1.1, .6, 200, sideOf(b.x, b.z)); const p = plume(20, 1.5, 0xffffff); tempAdd(p, b.x, lv, b.z, 1.4, t => p.tick(5 * sin(t.t / 1.4 * PI) + .1, 3, .8 * (1 - t.t / 1.4), .9)); } }
    const g1 = farH(b.x, b.z) + b.r * .82; if (b.y < g1) { if (b.vy < -3 && v > 3) { Snd.puff(70, min(.6, -b.vy * .06) * smooth(200, 10, hypot(b.x - me.x, b.z - me.z)), .4, .8, 0, sideOf(b.x, b.z)); quake = max(quake, .4 * smooth(50, 5, hypot(b.x - me.x, b.z - me.z))); } b.y = g1; b.vy = max(b.vy, 0) + (v > 6 && random() < dt * 2.5 ? 2.5 : 0); }
    bumped(b, b.r * .8, (nx, nz) => { const n = b.vx * nx + b.vz * nz; if (n < 0) { b.vx -= 1.4 * n * nx; b.vz -= 1.4 * n * nz; Snd.puff(160, min(.5, -n * .05) * smooth(200, 10, hypot(b.x - me.x, b.z - me.z)), .2, 1.5, 0, sideOf(b.x, b.z)); } });
    if (v > .05) { const ax = v4.set(b.vz / v, 0, -b.vx / v); b.m.quaternion.premultiply(q4.setFromAxisAngle(ax, v * dt / b.r)); } shift(b.m, b.x, b.z); b.m.position.y = b.y; if (v > 3 && (b.cry = (b.cry || 0) - dt) < 0) { b.cry = .5; alarm(b.x, b.z, 75, 'stone'); tell('say', 'alarm', b.x, b.z, 75, 'stone'); } if (v < .15 && b.t > 2 && !air) b.go = false; b.t = (b.t || 0) + dt; Object.assign(b.hot, { x: b.x, y: b.y, z: b.z, off: b.go }); }
}
onLeaving(() => { beasts.forEach(b => drop(b.g)); boulders.forEach(b => drop(b.m)); flocks.forEach(f => f.kill()); flocks = []; for (const all of [beasts, herds, boulders, roost, dead, fires]) all.length = 0; looking.now(); herding.after(2); });
