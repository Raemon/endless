// The walk: moving, looking, carrying, and what the made things do when you touch them.
let pal = Array.from({ length: 13 }, () => new Color(.5, .5, .5)), moodNow = null, moodAt = 0;
/* ---- Things that are only here for now: fallen gifts, stalks, lights, animals ---- */
const temp = []; const tempAdd = (o, x, y, z, life, tick) => { put(o, x, y, z); const t = { o, x, y, z, t: 0, life, tick }; temp.push(t); return t; };
const tempKill = t => { drop(t.o); t.dead = true; t.end?.(); };
const cache = new Map(); const creature = (kind, seed) => { const id = moodNow ? moodNow.id : '0,0', k = kind + '|' + seed + '|' + id; if (!cache.has(k)) { if (cache.size > 60) cache.clear(); const [i, j] = id.split(',').map(Number); cache.set(k, Gen.ask('creature', kind, seed, i, j).then(r => r.parts.map(p => p.length ? geom7(p) : null))); } return cache.get(k); };
const giftGeo = Array(8).fill(null); const giftMesh = async id => new THREE.Mesh(giftGeo[id] ||= geom7((await Gen.ask('gift', id)).mesh), M.thing);

/* ---- Two hands ---- */
const GIFT = [
  ['a feather', 'Hold Space in the air and you fall slowly', 'Feather', 'hold Space to glide'], ['reed boots', 'You can walk on water', 'Reed boots', 'walk on water'],
  ["a hare's foot", 'You run very fast', "Hare's foot", 'run faster'], ['a cricket', 'One enormous leap, any time', 'Cricket', 'leap'],
  ['a bag of beans', 'Drop one and it grows under you', 'Beans', 'grow a stalk'], ['an hourglass', 'Hold it to hurry the sun', 'Hourglass', 'hold to hurry time'],
  ['a small bell', 'Ring it and hidden places answer', 'Bell', 'ring for hidden places'], ['a paper bird', 'Throw it and see what it sees', 'Paper bird', 'fly it ahead']];
const hands = [null, null], held = [null, null], cool = [0, 0]; const has = id => hands.includes(id);
async function hold(side, id) { hands[side] = id; if (held[side]) { held[side].removeFromParent(); held[side] = null; } if (id !== null) { const m = await giftMesh(id); if (hands[side] !== id) return; m.scale.setScalar(.26); m.userData.k = 0; cam.add(m); held[side] = m; } labels(); }
function labels() { ['lh', 'rh'].forEach((e, i) => { const g = hands[i] === null ? null : GIFT[hands[i]]; $(e).replaceChildren(); if (g) { const b = document.createElement('b'); b.textContent = (i ? 'R ' : 'Q ') + g[2]; $(e).append(b, document.createElement('br'), g[3]); } }); $('pq').textContent = hands[0] === null ? 'Left hand' : GIFT[hands[0]][2]; $('pr').textContent = hands[1] === null ? 'Right hand' : GIFT[hands[1]][2]; }
async function layDown(id, x, y, z, far) { const m = await giftMesh(id); const h = { act: 'take', d: id, r: 3.4, x, y: y + .9, z }; const t = tempAdd(m, x, y + .9, z, 600, t => { m.rotation.y += dt * .8; m.position.y = y + .9 + sin(time * 1.6) * .08; }); t.hot = h; h.temp = t; return t; }
function take(h, side) {
  const old = hands[side]; hold(side, h.d); Snd.note(5, .2, side ? .4 : -.4, 1); Snd.note(9, .16, side ? .4 : -.4, 1, .1);
  if (h.temp) tempKill(h.temp); else { const s = h.site; s.taken = h.d; opened.add(s.key); s.hots = s.hots.filter(q => q.act !== 'take'); s.sinking = 0; }
  if (old !== null) layDown(old, h.x + sin(me.yaw) * .4, h.y - 1, h.z + cos(me.yaw) * .4);
  caption(GIFT[h.d][1] + '.', 4);
}
const pulse = [false, false];
function useHand(i, down) {
  pulse[i] = down; if (!down || cool[i] > time) return; const id = hands[i]; if (id === null) return; cool[i] = time + [0, 0, 0, .4, 2.2, 0, 5, 1][id];
  if (held[i]) held[i].userData.k = 1;
  if (id === 3) { if (me.ground || me.ride || me.water) { me.vy = 17.5; me.vx += -sin(me.yaw) * 9; me.vz += -cos(me.yaw) * 9; me.ground = false; me.ride = null; me.sit = 0; Snd.puff(300, .2, .4, 1, 1500); Snd.note(7, .1); } else cool[i] = 0; }
  if (id === 4) stalk();
  if (id === 6) { Snd.note(9, .26, 0, 1); Snd.note(12, .12, 0, 1, .3); wave(me.x, me.z, .5); let n = 0; for (const s of sites.values()) if (!s.wait && !s.done && secret(s) && hypot(s.x - me.x, s.z - me.z) < 420) { n++; const [x, z] = secretAt(s); pillar(x, z, 9); Snd.note(5 + n * 2, .06, clamp((x - me.x) / 100, -1, 1), 1, .5 + n * .22); } if (!n) caption('Nothing answers. That is an answer too.', 3); }
  if (id === 7) fly();
  if ([0, 1, 2].includes(id)) caption(GIFT[id][1] + '.', 2.5);
}
const secret = s => ['Figure', 'Riddle', 'Chimes', 'Odd', 'Map', 'Sundial', 'Hum', 'Works'].includes(s.kind); const secretAt = s => s.kind === 'Map' ? [s.x + s.treasure[0], s.z + s.treasure[2]] : s.kind === 'Hum' ? [s.hots[0].x, s.hots[0].z] : [s.x, s.z];
function pillar(x, z, life, c = 0xffe6a0) { const g = new THREE.CylinderGeometry(.7, .7, 90, 10, 1, true); g.translate(0, 45, 0); const m = new THREE.Mesh(g, beamMat(c, 0)); tempAdd(m, x, surf(x, z), z, life, t => { m.material.uniforms.o.value = .55 * min(1, t.t * 2) * smooth(life, life - 2, t.t); }); }
let stalks = [];
async function stalk() {
  const [a, b] = await creature(7, 1), g = new THREE.Group(), stem = new THREE.Mesh(a, M.thing), leaf = new THREE.Mesh(b, M.thing); stem.castShadow = leaf.castShadow = true; g.add(stem, leaf);
  const x = me.x, z = me.z, y0 = groundH(x, z) - .5, from = max(me.y - y0, .6), top = from + 24, sol = { box: 0, x, z, a: 2.2, y0: 0, y1: y0 + from, vy: 0 };
  Snd.puff(180, .25, 2.4, 2, 700); for (let i = 0; i < 9; i++) Snd.note(i, .08, 0, 0, i * .22); me.sit = 0;
  const t = tempAdd(g, x, y0, z, 240, t => { const k = smooth(0, 2.6, t.t), end = smooth(236, 240, t.t), h = mix(from, top, k) * (1 - end), was = sol.y1; stem.scale.set(1, h, 1); leaf.position.y = h; leaf.rotation.y = k * 3; sol.y1 = y0 + h; sol.y0 = sol.y1 - .5; sol.vy = dt ? (sol.y1 - was) / dt : 0; });
  t.sol = sol; stalks.push(t); if (stalks.length > 4) { stalks[0].t = 236; stalks.shift(); } if (me.y < sol.y1) me.y = sol.y1; me.ground = true;
}
let bird = null;
async function fly() { if (bird) { bird.t = 99; return; } const m = await giftMesh(7), d = { x: -sin(me.yaw), z: -cos(me.yaw) }; m.scale.setScalar(1); Snd.puff(700, .1, 1.2, 1, 2000); bird = { x: me.x, y: me.y + 2, z: me.z, yaw: me.yaw, t: 0, d, m: put(m, me.x, me.y + 2, me.z) }; caption(touch ? 'Drag to steer.' : 'Look to steer. Press again to come back.', 3); }



let waveNow = null; function wave(x, z, s) { waveNow = { x, z, t: 0, s }; }
function solve(s, x, z, note) { if (s.done) return; s.done = true; opened.add(s.key); Snd.chord(); wave(x, z, .8); s.solvedAt = time; const free = GIFT.map((_, i) => i).filter(i => !has(i)), a = me.yaw, y = max(groundH(x, z), s.y > groundH(x, z) + 8 ? s.y : -1e3); layDown(pick(free), x + sin(a) * 1.6, y, z + cos(a) * 1.6); if (note) caption(note, 5); finishLook(s); }

/* ---- Errands ---- */
let job = null, person = null; const PACE = .75, WAY = ['east', 'south-east', 'south', 'south-west', 'west', 'north-west', 'north', 'north-east'];
const toward = (x, z) => WAY[((round(atan2(z - me.z, x - me.x) / (PI / 4)) % 8) + 8) % 8], pacesTo = (x, z) => round(hypot(x - me.x, z - me.z) / PACE / 50) * 50; let jobT = 0;
function errandOf(h) { return h.e === undefined ? h.e = Gen.errand(h.i ?? h.site.i, h.j ?? h.site.j, h.sd ?? h.site.seed, h.turn || 0) : h.e; }
function errands() {
  if ((jobT -= dt) < 0) { jobT = .5; const s = job && sites.get(job.i + ',' + job.j), x = s && !s.wait ? s.x : job && job.i * CELL, z = s && !s.wait ? s.z : job && job.j * CELL; const t = job ? `Carrying ${job.what} for ${job.who}. ${s && !s.wait && hypot(x - me.x, z - me.z) < 45 ? 'They should be right here.' : `About ${pacesTo(x, z)} paces ${toward(x, z)}.`}` : ''; if ($('job').textContent !== t) $('job').textContent = t;
    if (job && s && !s.wait && !job.met) { job.met = true; waitHere(s, job); } }
}
async function waitHere(s, j) {
  const [g] = await creature(9, floor(abs(s.seed) % 1e6)); const m = new THREE.Mesh(g, M.thing); m.castShadow = true; const a = atan2(me.x - s.x, me.z - s.z) + .5, x = s.x + sin(a) * s.r * .92, z = s.z + cos(a) * s.r * .92, y = surf(x, z);
  const t = tempAdd(m, x, y, z, 1e9, t => { m.rotation.y = atan2(me.x - x, me.z - z); m.position.y = y + abs(sin(time * 5)) * .12 * smooth(26, 8, hypot(me.x - x, me.z - z)) * (j.done ? 0 : 1); if (j.done && hypot(me.x - x, me.z - z) > 160) t.t = 2e9; }); t.end = () => { if (!j.done) j.met = false; if (person === t) person = null; }; t.name = j.who[0].toUpperCase() + j.who.slice(1) + ', waiting.'; person = t; t.hot = { act: 'deliver', label: 'Hand it over', r: 3.6, x, y: y + 1.3, z, temp: t, s, job: j };
}
async function deliver(h) {
  const j = h.job, t = h.temp; j.done = true; if (job === j) job = null; jobT = 0; Snd.chord(1); wave(h.x, h.z, .6); caption(j.thanks, 7); const a = me.yaw; const free = GIFT.map((_, i) => i).filter(i => !has(i)); layDown(pick(free), h.x - cos(a) * 3, h.y - 1.3, h.z + sin(a) * 3);
  t.hot = { act: 'talk', label: 'Talk', r: 3.6, x: h.x, y: h.y, z: h.z, d: ['There are two more, if your hands are free. They go different ways. So do most things.', j.thanks, 'You look like someone who has seen ' + pick([...sites.values()].filter(q => q.name).map(q => q.name)) + '.'] };
  const box = (await creature(10, 1))[0]; for (const turn of [0, 1]) { const m = new THREE.Mesh(box, M.thing), sd = (turn ? 1 : -1), x = h.x + cos(a) * sd * 1.5 - sin(a) * .9, z = h.z - sin(a) * sd * 1.5 - cos(a) * .9, y = surf(x, z); m.castShadow = true; m.rotation.y = random() * 3; const b = tempAdd(m, x, y, z, 900, () => {}); b.hot = { act: 'errand', label: 'Take this one', r: 3, x, y: y + .4, z, i: h.s.i, j: h.s.j, sd: abs(h.s.seed + 77) % 4e9, turn, temp: b }; }
}


/* ---- Time and light ---- */
let day = .12; const angle = () => { const t = ((day % 1) + 1) % 1; return t < .66 ? t / .66 * PI : PI + (t - .66) / .34 * PI; }, sunY = () => U.uSun.value.y;
function readMood(now) { if (!now && time < moodAt) return; moodAt = time + .4; const m = Gen.mood(me.x, me.z), first = !moodNow; m.pal.forEach((c, i) => { const p = pal[i], k = now || first ? 1 : .1; p.r = mix(p.r, c[0], k); p.g = mix(p.g, c[1], k); p.b = mix(p.b, c[2], k); }); if (!moodNow || moodNow.id !== m.id) { if (m.w > .6 || first || now) { moodNow = m; Snd.region(m.seed); if (playing) title(m.name); } } else { moodNow.t = m.t; moodNow.m = m.m; } }
const rgb = (r, g, b) => new Color(r, g, b), zen = rgb(), hor = rgb(), lit_ = rgb(), ca = rgb(), low = rgb(1, .4, .13), rose = rgb(.95, .42, .3); let shadeT = 0, lampDir = new Vector3(0, 1, 0);
function light_() {
  let rate = 1 / 840; if (me.sit > .6) rate = 1 / 34; if (pulse[0] && hands[0] === 5 || pulse[1] && hands[1] === 5) { rate = 1 / 13; if (random() < dt * 9) Snd.note(floor(day * 60) % 12, .04, 0, 3); }
  if (rate > 1 / 200) for (const s of sites.values()) if (s.hour && !s.done && hypot(s.x - me.x, s.z - me.z) < 26 && abs(angle() - s.hour) < .2) rate = min(rate, 1 / 70);
  day += dt * rate; const a = angle(), S = U.uSun.value.set(cos(a), .9 * sin(a), .45).normalize(), y = S.y, up = smooth(-.12, .3, y), sun = smooth(-.035, .06, y), night = 1 - smooth(-.24, .02, y), dusk = smooth(-.24, -.02, y) * smooth(.34, .04, y); U.uNight.value = night; U.uDay.value = smooth(-.1, .12, y);
  zen.copy(pal[9]).multiplyScalar(.82 * up).add(ca.setRGB(.035, .06, .16).multiplyScalar(dusk * .9)).add(ca.setRGB(.0022, .0042, .0125).multiplyScalar(night)); hor.copy(pal[10]).multiplyScalar(.95 * up).lerp(ca.copy(rose).lerp(pal[10], .3).multiplyScalar(.62), dusk * .72 * (1 - night)).add(ca.setRGB(.009, .014, .03).multiplyScalar(night));
  const c = W.cover, grey = (zen.r + zen.g + zen.b) * .22 + (hor.r + hor.g + hor.b) * .17; zen.lerp(ca.setRGB(grey * .92, grey * .97, grey * 1.05), smooth(.45, .95, c) * .9); hor.lerp(ca.setRGB(grey, grey, grey * 1.02), smooth(.5, 1, c) * .75); const dark = 1 - .45 * W.rain; zen.multiplyScalar(dark); hor.multiplyScalar(dark);
  U.uSkyZ.value.copy(zen); U.uSkyH.value.copy(hor); lit_.copy(pal[11]).lerp(low, smooth(.32, -.02, y) * .92).multiplyScalar(sun * (1 - .5 * smooth(.3, .02, y)) * (1 - .93 * smooth(.62, 1, c))); U.uSunC.value.copy(lit_);
  U.uMoon.value.set(-cos(a), .9 * -sin(a), .3).normalize(); const byMoon = y < -.03, my = U.uMoon.value.y, L = byMoon ? U.uMoon.value : S; if (byMoon) lit_.setRGB(.13, .17, .27).multiplyScalar(smooth(.03, .2, my) * smooth(-.03, -.12, y) * (1 - .8 * c)); else lit_.multiplyScalar(3.5); U.uLit.value.copy(lit_);
  U.uAmbU.value.copy(zen).multiplyScalar(.85).add(ca.copy(hor).multiplyScalar(.62)).add(ca.setRGB(.006, .008, .014)).multiplyScalar(1 + .55 * smooth(.6, 1, c)); U.uAmbD.value.copy(pal[0]).lerp(pal[2], .5).multiplyScalar(.9).multiply(ca.copy(U.uAmbU.value).add(lit_.multiplyScalar(.22))); U.uWater.value.copy(pal[12]);
  Film.uC.ex.value = mix(mix(1.05, 1.22, smooth(.5, 1, c)), 4.1, night) * (1 + .35 * dusk); Film.uC.tint.value.set(1 + .02 * dusk, 1, 1 - .02 * dusk + .06 * night); U.uFog.value = 1 / mix(5200, 3300, smooth(.2, .9, moodNow.m)) * (1 + .7 * smooth(.6, 1, c));
  // near shadows move with you every frame; the wide ones are redrawn now and then
  shadeT++; lamps.forEach((l, i) => { if (!l.due && shadeT % [1, 4, 20][i] !== [0, 1, 7][i]) return; l.due = false; const r = SPAN[i], tx = r * 2 / 2048, d = v4.copy(L).setY(max(L.y, .07)).normalize(), fw = i === 2 ? 180 : r * .55; const px = me.x - org.x - sin(me.yaw) * fw, pz = me.z - org.z - cos(me.yaw) * fw, q = max(tx * 8, .5); l.target.position.set(round(px / q) * q, round(me.y / q) * q, round(pz / q) * q); l.position.copy(l.target.position).addScaledVector(d, i === 2 ? 1700 : 480); l.target.updateMatrixWorld(); l.shadow.needsUpdate = true; if (!i) lampDir.copy(L); }); U.uLamp.value.copy(lampDir).setY(max(lampDir.y, .07)).normalize();
}

/* ---- Walking ---- */
const key = {}, stick = { x: 0, y: 0 }; let quake = 0, stepD = 0, footN = 0;
function solidsNear() { const o = []; for (const s of sites.values()) if (s.sol && hypot(s.x - me.x, s.z - me.z) < 60) o.push(...s.sol); for (const t of temp) if (t.sol) o.push(t.sol); return o; }
function stride() {
  const sz = me.size;
  let fx = (key.KeyD || key.ArrowRight ? 1 : 0) - (key.KeyA || key.ArrowLeft ? 1 : 0) + stick.x, fz = (key.KeyS || key.ArrowDown ? 1 : 0) - (key.KeyW || key.ArrowUp ? 1 : 0) + stick.y; const l = hypot(fx, fz); if (l > 1) { fx /= l; fz /= l; } if (l > .15 && me.sit) me.sit = 0;
  const run = key.ShiftLeft || key.ShiftRight || hypot(stick.x, stick.y) > .93, glide = !me.ground && has(0) && key.Space && me.vy < 1; let sp = run ? (has(2) ? 23 : 9.5) : 4.8; { const e = .8, up = l > .1 ? (groundH(me.x + me.vx * .12, me.z + me.vz * .12) - groundH(me.x, me.z)) : 0; if (up > .25) sp *= max(.45, 1.12 - up * .55); } if (me.wade) sp *= .75; if (me.water) sp *= .62; if (glide) sp = max(sp, 14);
  const s = sin(me.yaw), c = cos(me.yaw), wx = (fx * c + fz * s) * sp, wz = (-fx * s + fz * c) * sp, k = 1 - exp(-dt * (me.ground || me.water ? 11 : glide ? 1.4 : l > .1 ? 2.2 : .5)); me.vx = mix(me.vx, wx, k); me.vz = mix(me.vz, wz, k);
  const step = .68 * max(sz, .45), px = me.x, pz = me.z; me.x += me.vx * dt; me.z += me.vz * dt;
  const near = solidsNear(), body = .34 * sz, tall = 1.6 * sz; let floor_ = groundH(me.x, me.z), under = null;
  const lake = Gen.water(me.x, me.z); if (has(1) && lake > floor_ && me.y > lake - .4) floor_ = lake + .02; me.lake = lake;
  for (const o of near) { const dx = me.x - o.x, dz = me.z - o.z; if (o.box) { const cr = cos(o.ry), sr = sin(o.ry), u = dx * cr - dz * sr, v = dx * sr + dz * cr, ex = o.a + body, ez = o.b + body; if (abs(u) > ex || abs(v) > ez) continue; if (o.y1 <= me.y + step) { if (abs(u) < o.a + .1 && abs(v) < o.b + .1 && o.y1 > floor_) { floor_ = o.y1; under = o; } } else if (o.y0 < me.y + tall) { let nu = u, nv = v; if (ex - abs(u) < ez - abs(v)) nu = ex * Math.sign(u || 1); else nv = ez * Math.sign(v || 1); me.x = o.x + nu * cr + nv * sr; me.z = o.z - nu * sr + nv * cr; } }
    else { const d = hypot(dx, dz); if (d > o.a + body) continue; if (o.y1 <= me.y + step) { if (d < o.a + .12 && o.y1 > floor_) { floor_ = o.y1; under = o; } } else if (o.y0 < me.y + tall && d > .001) { me.x = o.x + dx / d * (o.a + body); me.z = o.z + dz / d * (o.a + body); } } }
  if (sz < 3) for (let i = 0; i < trunks.length; i += 5) { const dx = me.x - trunks[i]; if (dx > 4 || dx < -4) continue; const dz = me.z - trunks[i + 1], r = trunks[i + 2] + body, d = hypot(dx, dz); if (d < r && d > .001) { if (trunks[i + 3] < me.y + step) floor_ = max(floor_, trunks[i + 3]); else if (me.y < trunks[i + 3] && me.y + tall > trunks[i + 4]) { me.x = trunks[i] + dx / d * r; me.z = trunks[i + 1] + dz / d * r; } } }
  let ride = null; for (const b of beasts) { const d = hypot(b.x - me.x, b.z - me.z); if (d < b.r && me.y > b.surf - 1.6 && me.vy <= .5 && b.surf > floor_) { floor_ = b.surf; ride = b; } }
  const g = 17; me.vy -= g * dt; if (glide) me.vy = max(me.vy, -2.3);
  const wasG = me.ground, fall = me.vy; me.water = false;
  const sticky = wasG && me.vy <= 0 && me.y - floor_ < step; me.y += me.vy * dt;
  if (me.y <= floor_ || sticky) { if (!wasG && fall < -5) { Snd.puff(140, min(.3, -fall * .014), .25); me.bobV = max(-.55, fall * .03); } me.y = under?.vy > 0 || ride ? floor_ : mix(me.y, floor_, me.y < floor_ - .001 ? 1 - exp(-dt * 16) : 1); if (me.y < floor_ - step * 1.5) me.y = floor_; me.vy = 0; me.ground = true; me.ride = ride; if (ride && ride !== me.was) caption('It has not noticed, or does not mind.', 4); me.was = ride; if (key.Space && !me.jumped) { me.vy = 6.6 * Math.sqrt(sz < 1 ? sz * 1.3 : 1 + (sz - 1) * .35) + (under?.vy > 0 ? under.vy : 0); me.ground = false; me.ride = null; me.jumped = true; me.sit = 0; } } else { me.ground = false; if (me.y > floor_ + 1.5) me.ride = null; }
  if (!key.Space) me.jumped = false;
  if (!has(1) && lake > floor_ + .95 && me.y < lake - .9) { me.y = mix(me.y, lake - .95, min(1, dt * 9)); me.vy = max(me.vy, 0); me.water = true; me.ground = true; } me.wade = lake > me.y + .05; if (lake > me.y + .3 && W.here) { const q = min(1, (lake - me.y) * 1.1) * 2.6; me.x += W.here.fx * q * dt; me.z += W.here.fz * q * dt; }
  const mv = hypot(me.x - px, me.z - pz); if (me.ground && l > .1 && !me.ride) { stepD += mv; if (stepD > (run ? 2.7 : 1.75) * Math.pow(sz, .8)) { stepD = 0; footN++; footfall(); } } me.bob = mix(me.bob, me.ground && l > .1 && !me.water ? 1 : 0, dt * 6);
  // geysers
  for (const s of sites.values()) if (s.jets) s.jets.forEach((j, i) => { const v = s.vents[i], c = (time + i * 2.7) % v[3], up = c < 1.3 ? sin(c / 1.3 * PI) : 0, h = up * v[2] * .75; j.tick(max(.1, h), 2.2, up * .8, 1.1); const d = hypot(s.x + v[0] - me.x, s.z + v[1] - me.z); if (c < dt * 1.5 && d < 90) Snd.puff(500, .3 * (1 - d / 90), 1.3, .5, 1800); if (c < .5 && d < 1.3 && me.y < s.y + 1.5) { me.vy = v[2]; me.ground = false; me.sit = 0; } });
}
function footfall() { const h = W.here; Snd.step(me.wade || me.water, 0, W.frost > .5 || (h && h.temp < .12) ? 'snow' : pal[4].r > .4 && moodNow.m < .2 ? 'sand' : h && h.slope > .7 ? 'rock' : 'grass'); }

/* ---- Looking ---- */
let gaze = null, hot = null, capT = 0; const dir = new Vector3();
let capAt = 0; function caption(t, s = 4) { capText = t; capT = time + s; capAt = time; } let capText = '', shown = '', nameT = 0;
function title(t) { $('place').textContent = t; $('place').classList.add('on1'); nameT = time + 4.5; }
const TOP = { Landmark: [12, 22, 14, 24, 7, 18, 16, 12, 7] };
function look() {
  const ex = me.x, ey = me.y + me.eye * me.size, ez = me.z; let best = null, bs = .2;
  const hots = []; for (const s of sites.values()) if (s.hots && hypot(s.x - ex, s.z - ez) < 110) for (const h of s.hots) if (!h.off) hots.push(h); for (const t of temp) if (t.hot) hots.push(t.hot); for (const b of boulders) if (b.hot && !b.hot.off) hots.push(b.hot);
  for (const h of hots) { const dx = h.x - ex, dy = h.y - ey, dz = h.z - ez, d = hypot(dx, dy, dz); if (d > h.r * max(1, me.size * .6) + .4) continue; const off = Math.acos(clamp((dx * dir.x + dy * dir.y + dz * dir.z) / d, -1, 1)), sc = off - min(.5, .55 / d); if (sc < bs) { bs = sc; best = h; } }
  if (best !== hot) { hot = best; if (hot && playing) Snd.puff(1500, .012, .05, 4); }
  let t = '', a = ''; const E = touch ? 'Touch: ' : 'E  ';
  if (hot) { const s = hot.site;
    if (hot.act === 'take') { const g = GIFT[hot.d]; if (has(hot.d)) { t = 'You already have one of these.'; } else { t = g[1] + '.'; a = hands.includes(null) ? E + 'Take ' + g[0] : touch ? `Left hand: swap for ${g[0]}. Right hand: swap` : `Q  Swap the ${GIFT[hands[0]][2].toLowerCase()}     R  Swap the ${GIFT[hands[1]][2].toLowerCase()}`; } }
    else if (hot.act === 'read') { if (hot.label && !hot.open) a = E + hot.label; else t = hot.d; } else if (hot.act === 'peer') t = hot.label; else if (hot.act === 'sleeper') { if (s.awake > .8) t = hot.d; }
    else if (hot.act === 'errand') { const e = errandOf(hot); if (e && !(s && s.sent)) { t = e.ask; a = E + (job ? 'Swap it for what you are carrying' : hot.label); } } else if (hot.act === 'deliver') { t = hot.temp.name; if (job === hot.job) a = E + hot.label; }
    else if (!(s && s.done && ['chime', 'odd', 'dig', 'hum'].includes(hot.act))) a = E + hot.label; }
  if (!t && !(hot && hot.act !== 'chime' && hot.act !== 'push')) { // long looks at far places
    let g = null, gs = .07; const far = [...sites.values()]; for (const b of beasts) far.push(Object.assign(b.r0 ||= {}, { b, name: b.f.name, x: b.x, z: b.z, y: b.y + b.H - 2.5, r: 0, life: 1, big: b.k, reach: 55 + b.k * 45 })); if (person && !person.dead) far.push(Object.assign(person.r0 ||= {}, { say: person.name, name: person.name, x: person.x, z: person.z, y: person.y - 1.2, r: 1, life: 1, big: 1, reach: 90 })); for (const b of boulders) far.push(Object.assign(b.r0 ||= {}, { name: b.name, hint: b.hint, x: b.x, z: b.z, y: b.y - 2.5, r: 0, reach: 150, big: 1.5, life: 0, small: 1 })); for (const f of fires) far.push(Object.assign(f.r0 ||= {}, { name: f.name, hint: f.hint, x: f.x, z: f.z, y: f.y + 25, r: 0, reach: 1500, wide: 24 })); for (const f of dead) far.push(Object.assign(f.r0 ||= {}, { name: f.name, hint: f.hint, x: f.x, z: f.z, y: f.y - 2.5, r: 0, reach: 600, wide: 12 }));
    for (const s of far) { if (!s.name || s.wait) continue; const dx = s.x - ex, dz = s.z - ez, d = hypot(dx, dz); if (d < (s.r || 0) * .8 || d > (s.reach || (s.kind === 'Landmark' ? 1700 : 800))) continue; const hgt = s.y + (s.kind === 'Landmark' ? (s.tall ? min(s.tall * .5, 18) : TOP.Landmark[s.sub]) : 2.5), dy = hgt - ey, D = hypot(d, dy), off = Math.acos(clamp((dx * dir.x + dy * dir.y + dz * dir.z) / D, -1, 1)) - min(.3, (s.wide || (s.kind === 'Landmark' ? 14 : s.big ? .5 + s.big * .55 : 6)) / D); if (off < gs && off + d * .00004 < gs) { let ok = true; const near = d < 160; for (let i = 1; i < 14 && ok; i++) { const k = i / 14; if ((near ? groundC : Gen.rough)(ex + dx * k, ez + dz * k) > ey + dy * k + 1.5) ok = false; } if (ok) { gs = off + d * .00004; g = s; } } }
    if (g !== gaze?.s) gaze = g && { s: g, t: 0 }; else if (gaze) gaze.t += dt; if (gaze && gaze.t > .7) { const d = round(hypot(gaze.s.x - ex, gaze.s.z - ez) / .75 / 10) * 10; t = gaze.s.b ? doing(gaze.s.b) : gaze.s.life ? gaze.s.say : gaze.s.name[0].toUpperCase() + gaze.s.name.slice(1) + (d > 60 ? `, ${d} paces off.` : '.'); if (gaze.t > 2.6 && gaze.s.hint) t += ' ' + gaze.s.hint; } } else gaze = null;
  if (capT > time && !(t && hot && time > capAt + 1.6)) t = capText; if (t !== shown) { shown = t; if (t) $('text').textContent = t; $('text').classList.toggle('on1', !!t); } if ($('act').textContent !== a) $('act').textContent = a; $('dot').classList.toggle('near', !!a); if (nameT && nameT < time) { nameT = 0; $('place').classList.remove('on1'); }
}
const ODD = ['It was not that one. It is being very nice about it.', 'Not me, says the way it stands.', 'It shakes its whole body, since it has no neck.', 'Wrong one. Look at all of them at once.'];

function act() {
  if (bird) { bird.t = 99; return; } const h = hot; if (!h) return; const s = h.site, n = s?.named;
  switch (h.act) {
    case 'take': { if (has(h.d)) return; const i = hands[0] === null ? 0 : hands[1] === null ? 1 : -1; if (i >= 0) take(h, i); break; }
    case 'read': if (h.label) { h.open = true; Snd.puff(2000, .06, .12, 2); } break;
    case 'errand': { const e = errandOf(h); if (!e || s?.sent) break; job = { ...e }; jobT = 0; Snd.note(4, .15, 0, 0); Snd.note(8, .12, 0, 0, .12); caption('You have it. ' + (job.what.includes('warm') ? 'It is warm.' : 'It is heavier than it looks, then lighter.'), 4); if (s) { s.sent = true; n.parcel.forEach(m => { m.visible = false; }); } else { const o = temp.filter(t => t.hot?.act === 'errand'); o.forEach(tempKill); } break; }
    case 'deliver': if (job === h.job) deliver(h); break;
    case 'push': { const b = h.b, a = atan2(b.x - me.x, b.z - me.z); b.go = true; b.t = 0; b.vx = sin(a) * 1.7; b.vz = cos(a) * 1.7; Snd.puff(120, .3, .5, 1); break; }
    case 'gate': { const w = s.works; w.set[h.d] ^= 1; Snd.puff(240, .3, .25, 4); setTimeout(() => Snd.puff(500, .22, .9, .6), 220); s.since = time; break; }
    case 'toll': s.swing = time; Snd.toll(); quake = .5; alarm(s.x, s.z, 420, 'bell'); for (let i = 0; i < 3; i++) startle(s.x + (random() - .5) * 60, s.y + 9, s.z + (random() - .5) * 60, me, 10); break;
    case 'strike': Snd.toll(); s.struck = time; s.secs.forEach((q, i) => Snd.note(2 + i * 2 + s.seed % 3, .22, 0, 1, .5 + i * .42)); alarm(s.x, s.z, 160, 'bell'); break;
    case 'piano': [0, 2, 4, 7, 6, 4, 5, 2].forEach((k, i) => Snd.note(k + floor(random() * 3) + 2, .17, (i - 4) * .1, 0, i * .23)); break;
    case 'tea': Snd.puff(900, .08, .6, 2, 400); caption('Still warm. So somebody was here a few minutes ago.', 5); break;
    case 'knock': Snd.puff(700, .2, .06, 5); setTimeout(() => Snd.puff(700, .2, .06, 5), 150); setTimeout(() => caption('Something small stops what it was doing, and waits for you to go.', 5), 900); break;
    case 'duck': s.sq = (s.sq || 0) + 1; Snd.quack(1 + s.sq * .05); alarm(s.x, s.z, 40, 'bell'); break;
    case 'rainy': caption(W.rain > .1 ? 'Much better under here.' : W.ahead > .75 ? 'There is weather coming. These may be about to make sense.' : 'Not a cloud that means it. Somebody was very sure, though.', 5); break;
    case 'letter': caption(h.d, 9); Snd.puff(2600, .06, .25, 1); tempKill(h.temp); break;
    case 'talk': { s.line = ((s.line ?? -1) + 1) % h.d.length; caption(h.d[s.line], 9); h.label = 'Go on'; for (let i = 0; i < 5; i++) Snd.note(-3 + floor(random() * 4), .05, 0, 3, i * .11); break; }
    case 'chime': { const i = n.chime[s.hots.filter(q => q.act === 'chime').indexOf(h)]; i.userData.k = 1; Snd.note(4 + 2 * (4 - h.d), .24, 0, 1); if (s.done) break; s.heard = [...(s.heard || []), h.d].slice(-s.tune.length); if (s.heard.join() === s.tune.join()) setTimeout(() => solve(s, s.x, s.z, 'That was it. The stones have been waiting to hear it.'), 500); break; }
    case 'odd': { if (s.done) break; const list = s.hots.filter(q => q.act === 'odd'), all = n.fig.concat(n.odd), m = all.find(o => hypot(o.position.x - h.p[0], o.position.z - h.p[2]) < .1); if (h.d) solve(s, h.x, h.z, ['It was awake the whole time. It winks.', 'It had only been looking at the view.', 'It has no shadow. It never mentioned it.', 'It was watching you too.', 'It is smaller than the rest, and had hoped nobody would mind.', 'It leans. It says the others are crooked.', 'It is wearing the wrong colour on purpose.', 'It is standing on its toes.'][s.odd]); else { m.userData.k = 1; Snd.no(); caption(pick(ODD), 3); } break; }
    case 'dig': if (!s.done) { Snd.puff(300, .25, .5); solve(s, h.x, h.z, 'Just where the table said.'); h.off = true; } break;
    case 'hum': if (!s.done) { solve(s, h.x, h.z, 'It stops, looks at you as well as an egg can, and lets go of the tune.'); h.off = true; } break;
    case 'lamp': { Snd.puff(200, .3, .12, 3); setTimeout(() => Snd.puff(200, .3, .12, 3), 180); let g = null, gd = 1e9; for (const q of sites.values()) if (q !== s && !q.wait && !q.done && q.name) { const d = hypot(q.x - s.x, q.z - s.z); if (d < gd && d > 40) { gd = d; g = q; } } if (g) { s.point = atan2(g.x - s.x, g.z - s.z); caption('Nobody opens. The lamp turns, thinks, and stops: ' + g.name + '.', 5); pillar(g.x, g.z, 14); } break; }
    case 'village': for (let i = 0; i < 16; i++) Snd.note(12 + [0, 2, 1, 3, 4, 2, 0, 1][i % 8], .05, 0, 1, i * .19); caption(pick(['Somebody in there is learning the violin.', 'They are arguing about whether you are weather.', 'A very small dog is very brave about you.', 'It is market day. Nobody can find the cheese.']), 5); break;
  }
}

/* ---- What places do on their own ---- */
function places() {
  let hum = 0, hp_ = 0; const cx = cos(me.yaw), sx = sin(me.yaw);
  for (const s of sites.values()) { if (!s.grp) continue; const dx = me.x - s.x, dz = me.z - s.z, d = hypot(dx, dz), n = s.named; if (d > 260 && s.kind !== 'Landmark') continue;
    n.gift?.forEach((m, i) => { m.rotation.y += dt * .7; m.position.y = m.userData.p.p[1] + sin(time * 1.5 + i) * .07; if (opened.has(s.key)) m.visible = false; });
    if (n.plinth && s.sinking !== undefined && s.sinking < 2) { s.sinking += dt; n.plinth.forEach(m => { m.position.y -= dt * .35; }); }
    n.flame?.forEach(m => { m.scale.set(1 + .12 * sin(time * 11), 1 + .16 * sin(time * 9.1), 1 + .12 * cos(time * 13)); m.rotation.y = time * 2; }); if (s.smoke) s.smoke.tick(14, 2.6, .3, .1); if (n.traveller) { n.traveller[0].rotation.z = sin(time * .8) * .02; if (d < 12 && random() < dt * 5) Snd.puff(1200 + random() * 2500, .03, .03, 6); }
    if (n.chime) n.chime.forEach(m => { const k = m.userData.k = max(0, (m.userData.k || 0) - dt * 1.4); m.scale.setScalar(1 + .06 * k * sin(time * 40)); m.position.y = m.userData.p.p[1] + (s.done ? .25 + .2 * sin(time + m.position.x) : 0); }); if (n.chime && W.v > .3 && d < 90 && random() < dt * (W.v - .25) * 1.6) { const h = pick(s.hots.filter(q => q.act === 'chime')), i = s.hots.filter(q => q.act === 'chime').indexOf(h); n.chime[i].userData.k = .6; Snd.note(4 + 2 * (4 - h.d), .13 * smooth(90, 5, d), clamp(((h.x - me.x) * cx - (h.z - me.z) * sx) / 12, -1, 1), 1); }
    if (s.kind === 'Odd') { for (const m of n.fig) { const k = m.userData.k = max(0, (m.userData.k || 0) - dt * 1.3); m.rotation.y = m.userData.p.ry + sin(time * 26) * .3 * k; } const o = n.odd[0]; if (s.odd === 3 && !s.done && d < 40) { const w = atan2(me.x - s.x - o.position.x, me.z - s.z - o.position.z); let e = w - o.rotation.y; e = atan2(sin(e), cos(e)); o.rotation.y += e * dt * 1.2; } if (s.done) { o.position.y = abs(sin(time * 4)) * .5; o.rotation.y += dt * 2; } }
    if (s.kind === 'Hum' && !s.done) { const h = s.hots[0], q = hypot(h.x - me.x, h.z - me.z); if (q < 75) { hum = max(hum, .16 * (1 - q / 75) ** 2); hp_ = ((h.x - me.x) * cx - (h.z - me.z) * sx) / max(q, 1); } n.hum[0].position.y = abs(sin(time * 9)) * .02; }
    if (s.figure && !s.done) { const f = s.figure, ed = hypot(s.x + f.eye[0] - me.x, s.z + f.eye[2] - me.z), v = v4.set(...f.look).normalize(); if (ed < .75 && me.y < s.y + 1 && dir.dot(v) > .955 && me.size > .7 && me.size < 1.5) { s.t += dt; if (s.t > .55) solve(s, s.x, s.z, `From here it is ${f.what}. It always was.`); } else s.t = 0; } if (s.figure && s.done && s.solvedAt) n.lines[0].scale.setScalar(1 + .02 * sin(time * 2) * smooth(4, 6, time - s.solvedAt));
    if (s.hour && !s.done && d < 26 && sunY() > .1 && W.cover < .85 && abs(angle() - s.hour) < .055) solve(s, s.x + n.slab[0].position.x, s.z + n.slab[0].position.z, 'The shadow lands on the slab, and the slab opens its eye.');
    if (s.riddle && d < 16) { const c = cos(s.riddle.ry), q = sin(s.riddle.ry), zc = dx * q + dz * c, xc = dx * c - dz * q; if (s.lz !== undefined && s.lz * zc < 0 && abs(zc) < 1.5 && me.y < s.y + 3.5) for (let i = 0; i < 3; i++) if (abs(xc - (i - 1) * 6.4) < 1.3 && !s.done) { if (i === s.riddle.way) solve(s, me.x, me.z, 'This was the way. The other two look embarrassed.'); else { const a = random() * 6.28, r = 700 + random() * 1200; travel(me.x + cos(a) * r, me.z + sin(a) * r, 'That was not the way. It was, however, a way.'); return; } } s.lz = zc; }
    if (s.doors && d < 16) for (const o of s.doors) { const ox = dx - o.p[0], oz = dz - o.p[1], c = cos(o.ry), q = sin(o.ry), zc = ox * q + oz * c, xc = ox * c - oz * q; if (o.lz !== undefined && o.lz * zc < 0 && abs(zc) < 1.5 && abs(xc) < 1.05 && me.y < s.y + 3) { travel(o.x, o.z); return; } o.lz = zc; }
    if (s.face !== undefined) { const f = +s.face, fd = (dx * sin(f) + dz * cos(f)) / max(d, 1), wake = d < 32 && fd > .55; s.awake = mix(s.awake || 0, wake ? 1 : 0, dt * 1.1); const bl = sin(time * .9) > .985 ? 0 : 1, o = smooth(.2, .9, s.awake) * bl; n.lid.forEach(m => { m.scale.y = mix(1, .32, o); m.position.y = m.userData.p.p[1] + o * .95; }); n.eye.forEach(m => { const w = atan2(me.x - s.x - m.position.x, me.z - s.z - m.position.z), e = atan2(sin(w - f), cos(w - f)); m.rotation.set(clamp((m.position.y + s.y - me.y - 1.7) / max(d, 8) * .8, -.3, .4), f + clamp(e, -.55, .55), 0, 'YXZ'); }); if (s.awake > .9 && !s.done && d < 24) solve(s, me.x, me.z, s.hots[0].d); }
    if (s.beam) { let e = s.point !== undefined ? s.point : time * .35; s.beamA = s.point !== undefined ? s.beamA + atan2(sin(e - s.beamA), cos(e - s.beamA)) * dt * 1.6 : e; s.beam.rotation.y = s.beamA; s.beam.rotation.order = 'YXZ'; s.beam.rotation.x = .06; s.beam.material.uniforms.o.value = mix(.1, .42, U.uNight.value); }
    if (s.works) waterworks(s, n);
    if (s.secs) n.sec.forEach((m, i) => { m.rotation.y += s.secs[i][0] * dt * (s.struck ? 1 + 5 * exp(-(time - s.struck) * .3) : 1); const k = time - (s.struck ?? -99) - .5 - i * .42; m.position.y = m.userData.p.p[1] + (k > 0 && k < 1.4 && i ? sin(k / 1.4 * PI) * 1.3 : 0); });
    if (n.bell) { const t = time - (s.swing ?? -99); n.bell[0].rotation.set(sin(t * 2.1) * .3 * exp(-t * .22) * (t < 30 ? 1 : 0), n.bell[0].userData.p.ry, 0, 'YXZ'); }
  }
  Snd.hum(hum, clamp(hp_, -1, 1));
}

/** Water goes where the gates send it. Only the run that reaches the wheel does any work. */
function waterworks(s, n) {
  const w = s.works, D = w.deep, on = new Set([0]); let g = 0, k = 0; s.flow ||= n.stream.map(() => 0); for (let lv = 0; lv < D; lv++) { on.add(1 + 2 * g + w.set[g]); k = k * 2 + w.set[g]; g = g * 2 + 1 + w.set[g]; }
  const order = [...on]; n.stream.forEach((m, i) => { const at = order.indexOf(i), fed = at <= 0 ? at === 0 : s.flow[order[at - 1]] > .85; s.flow[i] = clamp(s.flow[i] + dt * (at >= 0 && fed ? 1.1 : -1.4), 0, 1); m.visible = s.flow[i] > .02; m.scale.z = max(.02, s.flow[i]); }); n.gate.forEach((m, i) => { m.rotation.y = m.userData.p.ry + mix(m.userData.q ?? 0, w.set[i] ? .55 : -.55, 1); }); n.lever.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, w.set[i] ? -.22 : .22, min(1, dt * 6)); });
  const runs = k === w.goal && s.flow[order[order.length - 1]] > .9; s.turn = mix(s.turn || 0, runs ? 1 : 0, dt * .8); n.wheel[0].rotation.order = 'YXZ'; n.wheel[0].rotation.x += s.turn * dt * 2.2; if (runs && !s.done && s.turn > .6) solve(s, s.x + w.vault[0], s.z + w.vault[1], 'The wheel takes the weight, and the lid comes up.'); if (s.done) { s.lift = min(1, (s.lift || 0) + dt * .5); n.lid.forEach(m => { m.position.y = .8 + s.lift * .5; m.position.x = m.userData.p.p[0] + s.lift * 1.7 * cos(m.userData.p.ry); m.position.z = m.userData.p.p[2] - s.lift * 1.7 * sin(m.userData.p.ry); m.rotation.z = -s.lift * .5; }); }
}

/* ---- Going somewhere else entirely ---- */
let travelling = false; const wait = ms => new Promise(r => setTimeout(r, ms));
async function travel(x, z, say) {
  if (travelling) return; travelling = true; const f = $('fade'); f.style.background = '#' + U.uSkyH.value.clone().convertLinearToSRGB().getHexString(); f.style.opacity = 1; Snd.puff(300, .25, 1.2, 1, 2400); await wait(480);
  epoch++; for (const s of sites.values()) if (s.grp) killSite(s); sites.clear(); siteBusy = 0; for (const n of nodes.values()) fell(n); nodes.clear(); inflight = 0; want = []; trunks = []; trunkDue = true; temp.forEach(tempKill); temp.length = 0; stalks = []; beasts.forEach(b => drop(b.g)); beasts.length = 0; herds.length = 0; boulders.forEach(b => drop(b.m)); boulders.length = 0; roost.length = 0; dead.length = 0; fires.length = 0; if (job) job.met = false; person = null; flocks.forEach(q => q.kill()); flocks = []; patchAt = null;
  for (let i = 0; i < 60; i++) { const q = Gen.spot(x, z); if (q.h > q.level + 1 && q.h > 1.5 && q.slope < .6 && (i > 30 || q.woods < .55)) break; x += 23; z += 11; } me.x = x; me.z = z; me.y = Gen.height(x, z) + .1; me.vx = me.vz = me.vy = 0; me.ride = null; me.sit = 0; hc.clear(); rebase(x, z); surveyT = 0; readMood(true); hereT = 0; herdT = 2; await ready(); f.style.opacity = 0; travelling = false; Snd.chord(-3); if (say) caption(say, 5);
}

const ready = async () => { const near = () => { const a = floor(me.x / CH - .5), b = floor(me.z / CH - .5); for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) if (!nodes.get(nid(0, a + i, b + j))?.g) return false; const s = side(LEVELS - 1); return patchAt && nodes.get(nid(LEVELS - 1, floor(me.x / s), floor(me.z / s)))?.g && nodes.get(nid(3, floor(me.x / side(3)), floor((me.z) / side(3))))?.g; }; for (let i = 0; i < 700 && !near(); i++) { stream(true); patch(); siteStream(); await wait(25); } survey(); };

/* ---- Frame ---- */
let time = 0, dt = 0, playing = false, last = 0, slow = 0, frames = 0, sowT = 0, saveT = 5;
function tick(d) {
  dt = d; time += dt; U.uTime.value = time % 3600; if (travelling) { stream(); patch(); siteStream(); }
  if (playing && !bird && !travelling) stride(); if (abs(me.x - org.x) > 1500 || abs(me.z - org.z) > 1500) rebase(me.x, me.z);
  stream(); patch(); siteStream(); gatherTrunks(); U.uMe.value.set(me.x - org.x, me.y, me.z - org.z); readMood(); cam.getWorldDirection(dir); light_(); weather(); if (playing) { animals(); stones(); errands(); } birds();
  for (const t of temp) if (!t.dead) { t.t += dt; if (t.t > t.life) tempKill(t); else t.tick(t); } for (let i = temp.length; i--;) if (temp[i].dead) temp.splice(i, 1);
  if (waveNow) { waveNow.t += dt; const w = waveNow; U.uRing.value.set(w.x - org.x, w.z - org.z, w.t * 30, w.s * 2 * max(0, 1 - w.t / 3)); if (w.t > 3) { waveNow = null; U.uRing.value.w = 0; } }
  quake = max(0, quake - dt * 1.2); me.bobV = (me.bobV || 0) * exp(-dt * 7); me.eye = mix(me.eye, me.sit ? .85 : 1.7, 1 - exp(-dt * 5)); if (me.sit) me.sit = min(1, me.sit + dt * .8);
  const st = calm ? 0 : 1, bp = stepD / 1.75 * PI; let cx = me.x - org.x, cy = me.y + me.eye * me.size + me.bobV + st * me.bob * abs(sin(bp)) * .055 * me.size, czz = me.z - org.z, yaw = me.yaw;
  if (bird) { const b = bird; b.t += dt; b.yaw = me.yaw; const gh = surf(b.x, b.z); b.y = mix(b.y, max(gh + 26, me.y + 16), dt * .9); b.x += -sin(b.yaw) * 30 * dt; b.z += -cos(b.yaw) * 30 * dt; shift(b.m, b.x, b.z); b.m.position.y = b.y; b.m.rotation.y = b.yaw + PI; const k = b.t > 13 ? smooth(14.2, 13, b.t) : smooth(0, 1.6, b.t); cx = mix(cx, b.x - org.x + sin(b.yaw) * 3.4, k); czz = mix(czz, b.z - org.z + cos(b.yaw) * 3.4, k); cy = mix(cy, b.y + 1.1, k); if (b.t > 14.2 && b.t < 90 || b.t > 100.2) { drop(b.m); bird = null; } else if (b.t >= 99 && b.t < 99.2 && !b.back) { b.back = 1; b.t = 13; } }
  cam.position.set(cx, cy, czz); cam.rotation.set(me.pitch + quake * st * sin(time * 47) * .008, yaw, quake * st * sin(time * 39) * .008);
  Film.uC.under.value = (() => { const q = Gen.water(cx + org.x, czz + org.z); return q > cy ? 1 : 0; })(); held.forEach((m, i) => { if (!m) return; m.userData.k = max(0, m.userData.k - dt * 2.2); const p = pulse[i] && hands[i] === 5 ? 1 : 0; m.position.set((i ? 1 : -1) * min(.62, .4 * cam.aspect), -.41 + sin(time * 1.3 + i) * .008 + st * me.bob * sin(bp) * .012 + sin(m.userData.k * PI) * .14, -.85); m.rotation.set(.15 + p * time * 4, (i ? -.5 : .5) + sin(time * .5) * .1, 0); m.visible = playing && !bird; });
  cam.updateMatrixWorld(); if (playing) { places(); look(); } Snd.air(hypot(me.vx, me.vz), max(0, me.y - 20));
  if (playing && (saveT -= dt) < 0) { saveT = 4; save(); }
}
function frame(now) { requestAnimationFrame(frame); const raw = (now - last) / 1000; last = now; if (document.hidden || !moodNow) return; tick(min(.05, max(.001, raw))); draw();
  if (playing && raw < .5) { frames++; slow += raw; if (frames === 90) { const f = slow / 90; frames = 0; slow = 0; if (f > .027) lower(); } } }
function draw() { R.info.reset(); Film.draw(R, scene, cam); }
let level = 0; function lower() { level++; if (level === 1) { ratio = min(ratio, 1); size(); } else if (level === 2) { Film.quality = 1; grass.forEach(g => { g.geometry.instanceCount *= .55; }); lamps[0].shadow.mapSize.set(1024, 1024); lamps.forEach((l, i) => { if (i === 0) { l.shadow.map?.dispose(); l.shadow.map = null; } }); } else if (level === 3) { ratio = .75; Film.quality = 0; size(); } else if (level === 4) { ratio = .6; size(); grass[2].visible = false; grass[1].geometry.instanceCount *= .5; } }


/** Close-up materials are computed by the generator once, at the start; the leaves are painted here. */
async function darkroom() {
  const N = 512, L = 8, a = new Uint8Array(N * N * 4 * L); let n = 0; await Promise.all(Array.from({ length: L }, (_, i) => Gen.ask('texture', i).then(r => { a.set(r.px, i * N * N * 4); $('go').textContent = `Laying the ground, ${Math.round(++n / L * 100)}%`; })));
  const t = new THREE.DataArrayTexture(a, N, N, L); t.format = THREE.RGBAFormat; t.wrapS = t.wrapT = THREE.RepeatWrapping; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.generateMipmaps = true; t.anisotropy = min(8, R.capabilities.getMaxAnisotropy()); t.needsUpdate = true; U.uTex.value = t; U.uLeaf.value = drawLeaves(min(8, R.capabilities.getMaxAnisotropy())); $('go').textContent = 'Growing the hills…';
}

/* ---- Hands on the controls ---- */
$('keys').innerHTML = (touch ? [['Left thumb', 'walk, push far to run'], ['Right thumb', 'look around'], ['Buttons', 'touch, jump, sit, hands']] : [['W A S D', 'walk'], ['Shift', 'run'], ['Space', 'jump'], ['Mouse', 'look'], ['E or click', 'touch, take, talk'], ['Q and R', 'use what you carry'], ['C', 'sit and let time pass'], ['M', 'sound off or on']]).map(([a, b]) => `<div><dt>${a}</dt><dd>${b}</dd></div>`).join('');
let locked = false, drag = null, dragged = 0; const turnBy = (x, y, k) => { me.yaw -= x * k; me.pitch = clamp(me.pitch - y * k, -1.5, 1.5); };
const lock = () => { if (touch) return; try { cv.requestPointerLock()?.catch?.(() => {}); } catch { /* drag to look instead */ } };
document.addEventListener('pointerlockchange', () => { locked = document.pointerLockElement === cv; });
addEventListener('mousemove', e => { if (playing && locked) turnBy(e.movementX, e.movementY, .0021); });
const handKey = (i, d) => { if (d && hot?.act === 'take' && !has(hot.d) && !hands.includes(null)) take(hot, i); else useHand(i, d); }, sit = () => { me.sit = me.sit ? 0 : .01; if (me.sit) caption('You sit. The day gets on with it.', 3); };
addEventListener('keydown', e => { if (!playing || e.metaKey || e.ctrlKey) return; if (['Space', 'ArrowUp', 'ArrowDown'].includes(e.code)) e.preventDefault(); if (e.repeat) return; key[e.code] = true; if (e.code === 'KeyE') act(); if (e.code === 'KeyQ') handKey(0, true); if (e.code === 'KeyR') handKey(1, true); if (e.code === 'KeyC') sit(); if (e.code === 'KeyM') caption(Snd.mute() ? 'Quiet.' : 'Sound on.', 2); });
addEventListener('keyup', e => { key[e.code] = false; if (e.code === 'KeyQ') useHand(0, false); if (e.code === 'KeyR') useHand(1, false); }); addEventListener('blur', () => { for (const k in key) key[k] = false; pulse[0] = pulse[1] = false; });
const fingers = new Map();
cv.addEventListener('pointerdown', e => { if (!playing) return; if (e.pointerType === 'mouse') { if (locked) act(); else { lock(); drag = [e.clientX, e.clientY]; dragged = 0; } return; } cv.setPointerCapture(e.pointerId); const L = e.clientX < innerWidth * .45 && ![...fingers.values()].some(f => f.L); fingers.set(e.pointerId, { L, x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, t: time }); if (L) Object.assign($('stick').style, { display: 'block', left: e.clientX + 'px', top: e.clientY + 'px' }); });
addEventListener('pointermove', e => { if (drag && !locked && e.pointerType === 'mouse') { turnBy(e.clientX - drag[0], e.clientY - drag[1], -.004); dragged += abs(e.clientX - drag[0]) + abs(e.clientY - drag[1]); drag = [e.clientX, e.clientY]; } const f = fingers.get(e.pointerId); if (!f) return; if (f.L) { const dx = e.clientX - f.sx, dy = e.clientY - f.sy, l = max(48, hypot(dx, dy)); stick.x = dx / l; stick.y = dy / l; $('stick').firstChild.style.transform = `translate(${stick.x * 44}px,${stick.y * 44}px)`; } else { turnBy(e.clientX - f.x, e.clientY - f.y, .0055); f.x = e.clientX; f.y = e.clientY; } });
const lift = e => { if (drag && e.pointerType === 'mouse') { if (dragged < 5 && !locked) act(); drag = null; } const f = fingers.get(e.pointerId); if (!f) return; fingers.delete(e.pointerId); if (f.L) { stick.x = stick.y = 0; $('stick').style.display = 'none'; } else if (hypot(e.clientX - f.sx, e.clientY - f.sy) < 9 && time - f.t < .3) act(); }; addEventListener('pointerup', lift); addEventListener('pointercancel', lift);
const pad = (id, d, u) => { const b = $(id); b.addEventListener('pointerdown', e => { e.preventDefault(); d(); }); for (const k of ['pointerup', 'pointercancel', 'pointerleave']) b.addEventListener(k, () => u?.()); }; pad('pj', () => { key.Space = true; }, () => { key.Space = false; }); pad('pe', act); pad('pc', sit); pad('pq', () => handKey(0, true), () => useHand(0, false)); pad('pr', () => handKey(1, true), () => useHand(1, false));
addEventListener('contextmenu', e => { if (playing) e.preventDefault(); });

/* ---- Beginning ---- */
let seed; const store = 'long-way-round-2', save = () => { try { localStorage.setItem(store, JSON.stringify({ seed, x: me.x, z: me.z, day, hands, yaw: me.yaw, job: job && { ...job, met: false } })); } catch { /* fine without */ } };
const saved = (() => { try { return JSON.parse(localStorage.getItem(store)); } catch { return null; } })(), hash = /^#w(\d+)$/.exec(location.hash);
async function begin(s, from) {
  seed = s; $('go').disabled = true; await Gen.start(s); await darkroom(); if (from) { me.x = from.x; me.z = from.z; me.yaw = from.yaw; day = from.day; job = from.job || null; from.hands.forEach((h, i) => { if (h !== null) hold(i, h); }); } if (!from) { const q = (await Gen.ask('site', 0, 0)).json; me.x = q.x; me.z = q.z + 8.5; } me.y = groundH(me.x, me.z); rebase(me.x, me.z); readMood(true); labels(); requestAnimationFrame(frame); await ready();
  $('go').disabled = false; $('go').textContent = from ? 'Keep walking' : 'Start walking'; $('new').hidden = !from; }
$('go').onclick = () => { playing = true; Snd.start(); Snd.region(moodNow.seed); $('title').classList.add('off'); $('title').inert = true; $('hud').classList.add('on'); cv.focus(); lock(); title(moodNow.name); };
$('new').onclick = () => { try { localStorage.removeItem(store); } catch { /* fine */ } location.hash = 'w' + floor(random() * 4e9); location.reload(); };
const good = saved && Number.isFinite(saved.x) && Number.isFinite(saved.z) && (!hash || +hash[1] === saved.seed);
begin(good ? saved.seed : hash ? +hash[1] >>> 0 : floor(random() * 4e9), good ? saved : null).catch(e => { $('go').textContent = 'This browser could not start the walk'; console.error(e); });

window.walk = { me, sites, tick, draw, travel, hands, hold, act, U, W, R, Film, scene, cam, nodes, beasts, herds, boulders, fires, temp, flocks: () => flocks, roost, dead, lightning, fire, alarm, kill, doing, solve, caption, get day() { return day; }, set day(v) { day = v; }, get hot() { return hot; }, get mood() { return moodNow; }, get job() { return job; }, get person() { return person; }, set mute(v) { Snd.mute(); }, stream, want: () => want.length };