// The walk: moving, looking, carrying, and what the made things do when you touch them.
let pal = Array.from({ length: 13 }, () => new Color(.5, .5, .5)), moodNow = null, moodAt = 0;
/* ---- Things that are only here for now: fallen gifts, stalks, lights, animals ---- */
const temp = []; const tempAdd = (o, x, y, z, life, tick) => { put(o, x, y, z); const t = { o, x, y, z, t: 0, life, tick }; temp.push(t); return t; };
const tempKill = t => { drop(t.o); t.dead = true; t.end?.(); };
const cache = new Map(); const creature = (kind, seed) => { const id = moodNow ? moodNow.id : '0,0', k = kind + '|' + seed + '|' + id; if (!cache.has(k)) { if (cache.size > 60) cache.clear(); const [i, j] = id.split(',').map(Number); cache.set(k, Gen.ask('creature', kind, seed, i, j).then(r => r.parts.map(p => p.length ? geom7(p) : null))); } return cache.get(k); };
const giftGeo = Array(8).fill(null); const giftMesh = async id => new THREE.Mesh(giftGeo[id] ||= geom7((await Gen.ask('gift', id)).mesh), M.thing);

/* ---- What you carry. One thing, in your hand, until you find something to put the rest in. ---- */
const GIFT = [ // the Makers' tools
  ['a long feather', 'Hold Space in the air and you fall slowly', 'Feather', 'hold Space in the air to glide'], ['floats', 'Water holds you up', 'Floats', 'walk on water'],
  ['greaves', 'You run very fast', 'Greaves', 'run faster'], ['a coil', 'One enormous leap, any time', 'Coil', 'leap'],
  ['a bag of vine seed', 'Drop one and it grows under you', 'Vine seed', 'grow a stalk'], ['a slow glass', 'Hold it to hurry the sun', 'Slow glass', 'hold to hurry time'],
  ['a bell', 'Ring it and hidden things answer', 'Bell', 'ring for hidden things'], ['a glider', 'Throw it and see what it sees', 'Glider', 'fly it ahead']];
const WEAR = [['a cord belt', 1, 'waist'], ['a tool belt', 2, 'waist'], ['a satchel', 2, 'shoulder'], ['a pack', 4, 'back']];
const bag = { items: [], at: 0, worn: { waist: null, shoulder: null, back: null } }, room = () => 1 + Object.values(bag.worn).reduce((n, k) => n + (k === null ? 0 : WEAR[k][1]), 0), full = () => bag.items.length + (job ? 1 : 0) >= room();
const has = id => bag.items.includes(id), inHand = () => bag.items[bag.at] ?? null; let held = null, heldId = null, cool = 0, pulse = false;
async function show() { const id = inHand(); labels(); if (id === heldId) return; heldId = id; held?.removeFromParent(); held = null; if (id === null) return; const m = await giftMesh(id); if (heldId !== id) return; m.scale.setScalar(.2); m.position.set(0, -.045, -.1); m.rotation.set(-1.2, 0, 0); m.castShadow = true; body.figure.hands.hands[1].hand.add(m); held = m; }
/** The climber wears what you have found, and nothing you have not. */
function wearing() { for (const m of body.figure.climbers.active?.meshes || []) { const n = m.name.split('/')[1]; if (n === 'pack') m.visible = bag.worn.back !== null; if (n === 'rack' || n === 'sash' || n === 'harness') m.visible = n === 'rack' ? bag.worn.waist === 1 || bag.worn.shoulder !== null : bag.worn.waist !== null; } }
function labels() {
  const id = inHand(), g = id === null ? null : GIFT[id], n = bag.items.length, r = room(), dots = Array.from({ length: r }, (_, i) => i < n ? (i === bag.at ? '◆' : '●') : i < n + (job ? 1 : 0) ? '■' : '○').join(' ');
  $('lh').replaceChildren(); const b = document.createElement('b'); b.textContent = g ? 'Q ' + g[2] : job ? 'Your hands are full' : 'Empty-handed'; $('lh').append(b, document.createElement('br'), g ? g[3] : job ? 'with ' + job.what : 'you can carry ' + (r === 1 ? 'one thing' : r + ' things'));
  $('rh').textContent = r > 1 ? dots + (n > 1 ? '  R next' : '') : ''; $('pq').textContent = g ? g[2] : 'Use'; $('pr').hidden = n < 2; wearing();
}
async function layDown(id, x, y, z) { const m = await giftMesh(id), h = { act: 'take', d: id, r: 3.4, x, y: y + .9, z }, t = tempAdd(m, x, y + .9, z, 900, () => { m.rotation.y += dt * .8; m.position.y = y + .9 + sin(time * 1.6) * .08; }); t.hot = h; h.temp = t; return t; }
const setDown = () => { const id = bag.items.splice(bag.at, 1)[0]; bag.at = max(0, min(bag.at, bag.items.length - 1)); layDown(id, me.x + sin(me.yaw) * .5, me.y - .1, me.z + cos(me.yaw) * .5); };
function take(h) {
  if (full()) { if (!bag.items.length) { caption(`You are carrying ${job.what}. There is no room for anything else until it is delivered.`, 5); return; } setDown(); }
  bag.items.push(h.d); bag.at = bag.items.length - 1; Snd.note(5, .2, .4, 1); Snd.note(9, .16, .4, 1, .1); if (h.temp) tempKill(h.temp); else gone(h); caption(GIFT[h.d][1] + '.', 4); show();
}
const gone = h => { const s = h.site; opened.add(s.key + h.act + h.p.map(v => v.toFixed(1))); s.hots = s.hots.filter(q => q !== h); const m = nearestPart(s, h.act === 'wear' ? 'carrier' : 'gift', h.p); if (m) m.visible = false; };
const nearestPart = (s, n, p) => (s.named[n] || []).reduce((a, m) => { const d = hypot(m.position.x - p[0], m.position.z - p[2], m.position.y - p[1]); return d < 1 && (!a || d < a.d) ? { m, d } : a; }, null)?.m;
function wear(h) { const [name, more, where] = WEAR[h.d], old = bag.worn[where]; if (old !== null && WEAR[old][1] >= more) { caption(`You already have ${WEAR[old][0]}, which is as good.`, 4); return; } bag.worn[where] = h.d; gone(h); Snd.puff(700, .2, .3, 2); caption(`${name[0].toUpperCase() + name.slice(1)}. You can carry ${room()} things now.`, 5); labels(); }
function nextItem() { if (bag.items.length < 2) return; bag.at = (bag.at + 1) % bag.items.length; Snd.puff(900, .1, .1, 2); show(); }
function useHand(down) {
  pulse = down; if (!down || cool > time) return; const id = inHand(); if (id === null) return; cool = time + [0, 0, 0, .4, 2.2, 0, 5, 1][id]; const c = body.climber;
  if (id === 3) { if (c.mode === 'loco' && (c.onGround || me.ride)) { c.vel.y = 17.5; c.vel.x += -sin(me.yaw) * 9; c.vel.z += -cos(me.yaw) * 9; c.onGround = c.jumping = false; me.ride = null; me.sit = 0; Snd.puff(300, .2, .4, 1, 1500); Snd.note(7, .1); } else cool = 0; }
  if (id === 4) stalk();
  if (id === 6) { Snd.note(9, .26, 0, 1); Snd.note(12, .12, 0, 1, .3); wave(me.x, me.z, .5); let n = 0; for (const s of sites.values()) if (!s.wait && !s.done && secret(s) && hypot(s.x - me.x, s.z - me.z) < 420) { n++; const [x, z] = secretAt(s); pillar(x, z, 9); Snd.note(5 + n * 2, .06, clamp((x - me.x) / 100, -1, 1), 1, .5 + n * .22); } if (!n) caption('Nothing answers.', 3); }
  if (id === 7) fly();
  if ([0, 1, 2].includes(id)) caption(GIFT[id][1] + '.', 2.5);
}
const secret = s => ['Vault', 'Sky', 'Table', 'Mill', 'Relic'].includes(s.kind); const secretAt = s => s.kind === 'Table' ? [s.x + s.treasure[0], s.z + s.treasure[2]] : [s.x, s.z];
function pillar(x, z, life, c = 0xffe6a0) { const g = new THREE.CylinderGeometry(.7, .7, 90, 10, 1, true); g.translate(0, 45, 0); const m = new THREE.Mesh(g, beamMat(c, 0)); tempAdd(m, x, surf(x, z), z, life, t => { m.material.uniforms.o.value = .55 * min(1, t.t * 2) * smooth(life, life - 2, t.t); }); }
let stalks = [];
async function stalk() {
  const [a, b] = await creature(7, 1), g = new THREE.Group(), stem = new THREE.Mesh(a, M.thing), leaf = new THREE.Mesh(b, M.thing); stem.castShadow = leaf.castShadow = true; g.add(stem, leaf);
  const x = me.x, z = me.z, y0 = groundH(x, z) - .5, from = max(me.y - y0, .6), top = from + 24, sol = { x, z, a: 2.2, y1: y0 + from };
  Snd.puff(180, .25, 2.4, 2, 700); for (let i = 0; i < 9; i++) Snd.note(i, .08, 0, 0, i * .22); me.sit = 0;
  const t = tempAdd(g, x, y0, z, 240, t => { const k = smooth(0, 2.6, t.t), end = smooth(236, 240, t.t), h = mix(from, top, k) * (1 - end); stem.scale.set(1, h, 1); leaf.position.y = h; leaf.rotation.y = k * 3; sol.y1 = y0 + h; });
  t.sol = sol; stalks.push(t); if (stalks.length > 4) { stalks[0].t = 236; stalks.shift(); } 
}
let bird = null;
async function fly() { if (bird) { bird.t = 99; return; } const m = await giftMesh(7), d = { x: -sin(me.yaw), z: -cos(me.yaw) }; m.scale.setScalar(1); Snd.puff(700, .1, 1.2, 1, 2000); bird = { x: me.x, y: me.y + 2, z: me.z, yaw: me.yaw, t: 0, d, m: put(m, me.x, me.y + 2, me.z) }; caption(touch ? 'Drag to steer.' : 'Look to steer. Press again to come back.', 3); }



let waveNow = null; function wave(x, z, s) { waveNow = { x, z, t: 0, s }; }
function solve(s, x, z, note) { if (s.done) return; s.done = true; opened.add(s.key); Snd.chord(); wave(x, z, .8); s.solvedAt = time; const a = me.yaw; if (!s.door) { const free = GIFT.map((_, i) => i).filter(i => !has(i)); layDown(pick(free), x + sin(a) * 1.6, groundH(x, z), z + cos(a) * 1.6); } if (note) caption(note, 5); finishLook(s); }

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
  const j = h.job, t = h.temp; j.done = true; if (job === j) job = null; jobT = 0; labels(); Snd.chord(1); wave(h.x, h.z, .6); caption(j.thanks, 7); const a = me.yaw; const free = GIFT.map((_, i) => i).filter(i => !has(i)); layDown(pick(free), h.x - cos(a) * 3, h.y - 1.3, h.z + sin(a) * 3);
  t.hot = { act: 'talk', label: 'Talk', r: 3.6, x: h.x, y: h.y, z: h.z, d: ['There are two more, if your hands are free. They go different ways.', j.thanks, 'You have been past ' + pick([...sites.values()].filter(q => q.name).map(q => q.name)) + ', by the look of your boots.'] };
  const box = (await creature(10, 1))[0]; for (const turn of [0, 1]) { const m = new THREE.Mesh(box, M.thing), sd = (turn ? 1 : -1), x = h.x + cos(a) * sd * 1.5 - sin(a) * .9, z = h.z - sin(a) * sd * 1.5 - cos(a) * .9, y = surf(x, z); m.castShadow = true; m.rotation.y = random() * 3; const b = tempAdd(m, x, y, z, 900, () => {}); b.hot = { act: 'errand', label: 'Take this one', r: 3, x, y: y + .4, z, i: h.s.i, j: h.s.j, sd: abs(h.s.seed + 77) % 4e9, turn, temp: b }; }
}


/* ---- Time and light ---- */
let day = .12; const angle = () => { const t = ((day % 1) + 1) % 1; return t < .66 ? t / .66 * PI : PI + (t - .66) / .34 * PI; }, sunY = () => U.uSun.value.y;
function readMood(now) { if (!now && time < moodAt) return; moodAt = time + .4; const m = Gen.mood(me.x, me.z), first = !moodNow; m.pal.forEach((c, i) => { const p = pal[i], k = now || first ? 1 : .1; p.r = mix(p.r, c[0], k); p.g = mix(p.g, c[1], k); p.b = mix(p.b, c[2], k); }); if (!moodNow || moodNow.id !== m.id) { if (m.w > .6 || first || now) { moodNow = m; Snd.region(m.seed); if (playing) title(m.name); } } else { moodNow.t = m.t; moodNow.m = m.m; } }
const rgb = (r, g, b) => new Color(r, g, b), zen = rgb(), hor = rgb(), lit_ = rgb(), ca = rgb(), low = rgb(1, .4, .13), rose = rgb(.95, .42, .3); let shadeT = 0, lampDir = new Vector3(0, 1, 0);
function light_() {
  let rate = 1 / 840; if (me.sit > .6) rate = 1 / 34; if (pulse && inHand() === 5) { rate = 1 / 13; if (random() < dt * 9) Snd.note(floor(day * 60) % 12, .04, 0, 3); }
  day += dt * rate; const a = angle(), S = U.uSun.value.set(cos(a), .9 * sin(a), .45).normalize(), y = S.y, up = smooth(-.12, .3, y), sun = smooth(-.035, .06, y), night = 1 - smooth(-.24, .02, y), dusk = smooth(-.24, -.02, y) * smooth(.34, .04, y); U.uNight.value = night; U.uDay.value = smooth(-.1, .12, y);
  zen.copy(pal[9]).multiplyScalar(.82 * up).add(ca.setRGB(.035, .06, .16).multiplyScalar(dusk * .9)).add(ca.setRGB(.0022, .0042, .0125).multiplyScalar(night)); hor.copy(pal[10]).multiplyScalar(.95 * up).lerp(ca.copy(rose).lerp(pal[10], .3).multiplyScalar(.62), dusk * .72 * (1 - night)).add(ca.setRGB(.009, .014, .03).multiplyScalar(night));
  const c = W.cover, grey = (zen.r + zen.g + zen.b) * .22 + (hor.r + hor.g + hor.b) * .17; zen.lerp(ca.setRGB(grey * .92, grey * .97, grey * 1.05), smooth(.45, .95, c) * .9); hor.lerp(ca.setRGB(grey, grey, grey * 1.02), smooth(.5, 1, c) * .75); const dark = 1 - .45 * W.rain; zen.multiplyScalar(dark); hor.multiplyScalar(dark);
  U.uSkyZ.value.copy(zen); U.uSkyH.value.copy(hor); lit_.copy(pal[11]).lerp(low, smooth(.32, -.02, y) * .92).multiplyScalar(sun * (1 - .5 * smooth(.3, .02, y)) * (1 - .93 * smooth(.62, 1, c))); U.uSunC.value.copy(lit_);
  U.uMoon.value.set(-cos(a), .9 * -sin(a), .3).normalize(); const byMoon = y < -.03, my = U.uMoon.value.y, L = byMoon ? U.uMoon.value : S; if (byMoon) lit_.setRGB(.13, .17, .27).multiplyScalar(smooth(.03, .2, my) * smooth(-.03, -.12, y) * (1 - .8 * c)); else lit_.multiplyScalar(3.5); U.uLit.value.copy(lit_);
  U.uAmbU.value.copy(zen).multiplyScalar(.85).add(ca.copy(hor).multiplyScalar(.62)).add(ca.setRGB(.006, .008, .014)).multiplyScalar(1 + .55 * smooth(.6, 1, c)); U.uAmbD.value.copy(pal[0]).lerp(pal[2], .5).multiplyScalar(.9).multiply(ca.copy(U.uAmbU.value).add(lit_.multiplyScalar(.22))); U.uWater.value.copy(pal[12]);
  const eye_ = me.under = mix(me.under || 0, indoors ? 1 : 0, 1 - exp(-dt * 1.6)); U.uTurf.value.copy(pal[0]); U.uDry.value.copy(pal[1]); Film.uC.ex.value = (1 + eye_ * mix(1.1, .1, night)) * mix(mix(1.05, 1.22, smooth(.5, 1, c)), 4.1, night) * (1 + .35 * dusk); Film.uC.tint.value.set(1 + .02 * dusk, 1, 1 - .02 * dusk + .06 * night); U.uFog.value = 1 / mix(5200, 3300, smooth(.2, .9, moodNow.m)) * (1 + .7 * smooth(.6, 1, c));
  // near shadows move with you every frame; the wide ones are redrawn now and then
  shadeT++; lamps.forEach((l, i) => { if (!l.due && shadeT % [1, 4, 20][i] !== [0, 1, 7][i]) return; l.due = false; const r = SPAN[i], tx = r * 2 / 2048, d = v4.copy(L).setY(max(L.y, .07)).normalize(), fw = i === 2 ? 180 : r * .55; const px = me.x - org.x - sin(me.yaw) * fw, pz = me.z - org.z - cos(me.yaw) * fw, q = max(tx * 8, .5); l.target.position.set(round(px / q) * q, round(me.y / q) * q, round(pz / q) * q); l.position.copy(l.target.position).addScaledVector(d, i === 2 ? 1700 : 480); l.target.updateMatrixWorld(); l.shadow.needsUpdate = true; if (!i) lampDir.copy(L); }); U.uLamp.value.copy(lampDir).setY(max(lampDir.y, .07)).normalize();
}

/* ---- Walking. The climber moves the body and the eye; this tells them what is asked for and what is underfoot. ---- */
const key = {}, stick = { x: 0, y: 0 }, press = { jump: false, crouch: false, letGo: false, hands: [false, false] }; let quake = 0, indoors = false, roofT = 0;
const underfoot = (x, z, y) => {
  let g = groundH(x, z); if (has(1)) { const l = Gen.water(x, z); if (l > g && y > l - .4) g = l + .02; }
  for (const t of stalks) if (!t.dead && hypot(x - t.sol.x, z - t.sol.z) < t.sol.a && y > t.sol.y1 - 3) g = max(g, t.sol.y1);
  for (const b of beasts) if (b.surf > g && y > b.surf - 1.2 && hypot(b.x - x, b.z - z) < b.r) g = b.surf; return g; };
const body = new Climb.Walk(underfoot, (x, z) => has(1) ? -999 : Gen.water(x, z)), ground = body.ground, limb = body.climber, was = { x: 0, z: 0 }; put(body.body, 0, 0, 0); body.view.setLens = () => {};
Object.defineProperties(me, { yaw: { get: () => body.view.yaw, set: v => { body.view.yaw = v; } }, pitch: { get: () => body.view.pitch, set: v => { body.view.pitch = clamp(v, -1.5, 1.5); } } });
const place = (x, y, z) => { me.x = was.x = x; me.y = y; me.z = was.z = z; me.vx = me.vy = me.vz = 0; body.put(x, y, z); };
const rest = { x: 0, z: 0, name: '' }; const restAt = (x, z, name) => { if (rest.name === name && hypot(rest.x - x, rest.z - z) < 40) return false; Object.assign(rest, { x, z, name }); return true; };
let dying = 0;
function stride() {
  if (limb.mode === 'dead') { if (!dying) fallen(); }
  if (me.x !== was.x || me.z !== was.z) { const dx = me.x - was.x, dz = me.z - was.z; for (const p of [limb.pos, limb.eye, limb.prevEye]) { p.x += dx; p.z += dz; } } // carried, on something's back
  let fx = (key.KeyD || key.ArrowRight ? 1 : 0) - (key.KeyA || key.ArrowLeft ? 1 : 0) + stick.x, fz = (key.KeyW || key.ArrowUp ? 1 : 0) - (key.KeyS || key.ArrowDown ? 1 : 0) - stick.y; const l = hypot(fx, fz); if (l > 1) { fx /= l; fz /= l; } if ((l > .15 || press.jump) && me.sit) me.sit = 0;
  const run = !!(key.ShiftLeft || key.ShiftRight) || hypot(stick.x, stick.y) > .93, crouch = !!(key.ControlLeft || key.KeyC || key.crouch);
  Climb.TUNE.runSpeed = has(2) ? 15 : 6.2; const glide = has(0) && !limb.onGround && limb.mode === 'loco' && key.Space && limb.vel.y < 0; if (glide) { limb.vel.y = max(limb.vel.y, -2.3); const k = 1 - exp(-dt * 1.4); limb.vel.x = mix(limb.vel.x, -sin(me.yaw) * 13, k); limb.vel.z = mix(limb.vel.z, -cos(me.yaw) * 13, k); }
  body.advance({ forward: fz, right: fx, run, jump: !!key.Space, crouch, pressed: { ...press, hands: [...press.hands] } }, dt, cam.aspect); press.jump = press.crouch = press.letGo = false; press.hands = [false, false];
  const p = limb.pos; if (limb.mode === 'loco' && !limb.crouched) for (let i = 0; i < trunks.length; i += 5) { const dx = p.x - trunks[i]; if (dx > 4 || dx < -4) continue; const dz = p.z - trunks[i + 1], r = trunks[i + 2] + .3, d = hypot(dx, dz); if (d < r && d > .001 && p.y < trunks[i + 3] - .3 && p.y + 1.6 > trunks[i + 4]) { p.x = trunks[i] + dx / d * r; p.z = trunks[i + 1] + dz / d * r; } }
  me.ground = limb.onGround; me.x = was.x = p.x; me.y = p.y; me.z = was.z = p.z; me.vx = limb.vel.x; me.vy = limb.vel.y; me.vz = limb.vel.z; me.water = limb.mode === 'swim'; me.lake = Gen.water(me.x, me.z); me.wade = !has(1) && me.lake > me.y + .05;
  if (me.wade && me.lake > me.y + .3 && W.here) { const q = min(1, (me.lake - me.y) * 1.1) * 2.6; p.x += W.here.fx * q * dt; p.z += W.here.fz * q * dt; me.x = was.x = p.x; me.z = was.z = p.z; }
  let ride = null; if (limb.onGround) for (const b of beasts) if (abs(b.surf - me.y) < .15 && hypot(b.x - me.x, b.z - me.z) < b.r) ride = b; if (ride && ride !== me.was) caption('It has not noticed, or does not mind.', 4); me.ride = me.was = ride;
  for (const e of body.events.splice(0)) heard(e); const scree = hypot(limb.scree.x, limb.scree.z); if (scree > .6 && random() < dt * 14) Snd.puff(300 + random() * 500, .08 * min(1, scree / 3), .16, 1.5);
  if ((roofT -= dt) < 0) { roofT = .35; indoors = limb.mode !== 'dead' && [[0, 0], [.5, .4], [-.4, .5]].every(([a, b]) => ground.query(me.x + a - .05, me.y + 1.9, me.z + b - .05, me.x + a + .05, me.y + 14, me.z + b + .05, []).length > 0); hintEdge(); }
  // geysers
  for (const s of sites.values()) if (s.jets) s.jets.forEach((j, i) => { const v = s.vents[i], c = (time + i * 2.7) % v[3], up = c < 1.3 ? sin(c / 1.3 * PI) : 0, h = up * v[2] * .75; j.tick(max(.1, h), 2.2, up * .8, 1.1); const d = hypot(s.x + v[0] - me.x, s.z + v[1] - me.z); if (c < dt * 1.5 && d < 90) Snd.puff(500, .3 * (1 - d / 90), 1.3, .5, 1800); if (c < .5 && d < 1.3 && me.y < s.y + 1.5) { limb.vel.y = v[2]; limb.onGround = limb.jumping = false; me.sit = 0; } });
}
const onRock = () => me.y > groundH(me.x, me.z) + .05;
function footfall(run) { const h = W.here; Snd.step(me.wade || me.water, run ? 1 : 0, onRock() || h && h.slope > .7 ? 'rock' : W.frost > .5 || (h && h.temp < .12) ? 'snow' : pal[4].r > .4 && moodNow.m < .2 ? 'sand' : 'grass'); }
function heard(e) {
  const t = e.type; if (t === 'step') footfall(e.speed > 4); else if (t === 'grab') { Snd.puff(e.cls === 2 ? 420 : 900, .17, .07, 2.5); told('grip', 'Hands tire. The bar is how long yours will hold; feet on something help. W pulls you up.'); } else if (t === 'release' && !e.quiet) Snd.puff(1500, .05, .05, 4); else if (t === 'land' && e.v > 5) { Snd.puff(140, min(.4, e.v * .02), .25); quake = max(quake, e.hard ? .5 : 0); }
  else if (t === 'mantle') Snd.puff(500, .13, .22, 1.5); else if (t === 'slip') Snd.puff(1100, .16, .3, 1); else if (t === 'exhaust') { Snd.puff(260, .2, .3, 1); told('spent', 'Your grip gave out.'); } else if (t === 'tap') Snd.puff(1700, .09, .04, 4); else if (t === 'splash') Snd.puff(500, .4, .7, .5); else if (t === 'stroke') Snd.puff(700, .12, .3, 1); else if (t === 'kick' || t === 'wallJump' || t === 'wallrunStart') Snd.puff(300, .16, .1, 2);
}
const taught = new Set(); function told(k, t) { if (taught.has(k)) return; taught.add(k); caption(t, 7); }
/** Says, once, how to go down, when they first stand at the top of something. */
function hintEdge() { if (taught.has('edge') || !limb.onGround || !onRock()) return; const x = me.x - sin(me.yaw) * .9, z = me.z - cos(me.yaw) * .9; if (groundH(x, z) < me.y - 2.2 && !ground.query(x - .2, me.y - 2.2, z - .2, x + .2, me.y + .2, z + .2, []).length) told('edge', touch ? 'A long way down. Crouch at the edge, then touch it, to lower yourself over.' : 'A long way down. Hold C at the edge and click to take hold of it, then S to climb down.'); }

/* ---- The end of a long fall ---- */
async function fallen() {
  dying = 1; const cause = limb.deathCause; Snd.puff(90, .6, .5, .7); quake = 1; const f = $('fade'); f.style.background = '#0a0807'; f.style.transition = 'opacity 1.6s'; await wait(500); f.style.opacity = 1; await wait(1900);
  const lost = job; job = null; jobT = 0; day += .22; await travel(rest.x, rest.z, null, true); f.style.transition = ''; dying = 0; labels();
  caption(`${cause === 'fall' ? 'That was a long way to fall.' : 'That was the end of that.'} You are back at ${rest.name || 'where you began'}${lost ? `, and ${lost.what} is not` : ''}.`, 8);
}

/* ---- Looking ---- */
let gaze = null, hot = null, capT = 0; const dir = new Vector3();
let capAt = 0; function caption(t, s = 4) { capText = t; capT = time + s; capAt = time; } let capText = '', shown = '', nameT = 0;
function title(t) { $('place').textContent = t; $('place').classList.add('on1'); nameT = time + 4.5; }
function look() {
  const ex = me.x, ey = me.y + me.eye * me.size, ez = me.z; let best = null, bs = .2;
  const hots = []; for (const s of sites.values()) if (s.hots && hypot(s.x - ex, s.z - ez) < 110) for (const h of s.hots) if (!h.off) hots.push(h); for (const t of temp) if (t.hot) hots.push(t.hot); for (const b of boulders) if (b.hot && !b.hot.off) hots.push(b.hot);
  for (const h of hots) { const dx = h.x - ex, dy = h.y - ey, dz = h.z - ez, d = hypot(dx, dy, dz); if (d > h.r * max(1, me.size * .6) + .4) continue; const off = Math.acos(clamp((dx * dir.x + dy * dir.y + dz * dir.z) / d, -1, 1)), sc = off - min(.5, .55 / d); if (sc < bs) { bs = sc; best = h; } }
  if (best !== hot) { hot = best; if (hot && playing) Snd.puff(1500, .012, .05, 4); }
  let t = '', a = ''; const E = touch ? 'Touch: ' : 'E  ';
  if (hot) { const s = hot.site;
    if (hot.act === 'take') { const g = GIFT[hot.d]; if (has(hot.d)) t = 'You already have one of these.'; else { t = g[1] + '.'; a = E + (full() && bag.items.length ? `Swap the ${GIFT[inHand()][2].toLowerCase()} for ${g[0]}` : 'Take ' + g[0]); } } else if (hot.act === 'wear') { const w = WEAR[hot.d]; t = `${w[0][0].toUpperCase() + w[0].slice(1)}. Room for ${w[1]} more.`; a = E + 'Put it on'; }
    else if (hot.act === 'read') { if (hot.label && !hot.open) a = E + hot.label; else t = hot.d; } 
    else if (hot.act === 'errand') { const e = errandOf(hot); if (e && !(s && s.sent)) { t = e.ask; a = E + (job ? 'Swap it for what you are carrying' : hot.label); } } else if (hot.act === 'deliver') { t = hot.temp.name; if (job === hot.job) a = E + hot.label; }
    else if (!(s && s.done && ['dial', 'mirror', 'stone', 'pull', 'dig'].includes(hot.act))) a = E + hot.label; }
  if (!t && !(hot && hot.act !== 'push')) { // long looks at far places
    let g = null, gs = .07; const far = [...sites.values()]; for (const b of beasts) far.push(Object.assign(b.r0 ||= {}, { b, name: b.f.name, x: b.x, z: b.z, y: b.y + b.H - 2.5, r: 0, life: 1, big: b.k, reach: 55 + b.k * 45 })); if (person && !person.dead) far.push(Object.assign(person.r0 ||= {}, { say: person.name, name: person.name, x: person.x, z: person.z, y: person.y - 1.2, r: 1, life: 1, big: 1, reach: 90 })); for (const b of boulders) far.push(Object.assign(b.r0 ||= {}, { name: b.name, hint: b.hint, x: b.x, z: b.z, y: b.y - 2.5, r: 0, reach: 150, big: 1.5, life: 0, small: 1 })); for (const f of fires) far.push(Object.assign(f.r0 ||= {}, { name: f.name, hint: f.hint, x: f.x, z: f.z, y: f.y + 25, r: 0, reach: 1500, wide: 24 })); for (const f of dead) far.push(Object.assign(f.r0 ||= {}, { name: f.name, hint: f.hint, x: f.x, z: f.z, y: f.y - 2.5, r: 0, reach: 600, wide: 12 }));
    for (const s of far) { if (!s.name || s.wait) continue; const dx = s.x - ex, dz = s.z - ez, d = hypot(dx, dz); if (d < (s.r || 0) * .8 || d > (s.reach || (s.kind === 'Landmark' || s.kind === 'Town' ? 1700 : 800))) continue; const hgt = s.y + (s.kind === 'Landmark' ? min((s.tall || 24) * .5, 18) : 2.5), dy = hgt - ey, D = hypot(d, dy), off = Math.acos(clamp((dx * dir.x + dy * dir.y + dz * dir.z) / D, -1, 1)) - min(.3, (s.wide || (s.kind === 'Town' ? 40 : s.kind === 'Landmark' ? 14 : s.big ? .5 + s.big * .55 : 6)) / D); if (off < gs && off + d * .00004 < gs) { let ok = true; const near = d < 160; for (let i = 1; i < 14 && ok; i++) { const k = i / 14; if ((near ? groundC : Gen.rough)(ex + dx * k, ez + dz * k) > ey + dy * k + 1.5) ok = false; } if (ok) { gs = off + d * .00004; g = s; } } }
    if (g !== gaze?.s) gaze = g && { s: g, t: 0 }; else if (gaze) gaze.t += dt; if (gaze && gaze.t > .7) { const d = round(hypot(gaze.s.x - ex, gaze.s.z - ez) / .75 / 10) * 10; t = gaze.s.b ? doing(gaze.s.b) : gaze.s.life ? gaze.s.say : gaze.s.name[0].toUpperCase() + gaze.s.name.slice(1) + (d > 60 ? `, ${d} paces off.` : '.'); if (gaze.t > 2.6 && gaze.s.hint) t += ' ' + gaze.s.hint; } } else gaze = null;
  if (capT > time && !(t && hot && time > capAt + 1.6)) t = capText; if (t !== shown) { shown = t; if (t) $('text').textContent = t; $('text').classList.toggle('on1', !!t); } if ($('act').textContent !== a) $('act').textContent = a; $('dot').classList.toggle('near', !!a); if (nameT && nameT < time) { nameT = 0; $('place').classList.remove('on1'); }
}

function act() {
  if (bird) { bird.t = 99; return; } const h = hot; if (!h) return; const s = h.site, n = s?.named;
  switch (h.act) {
    case 'take': if (!has(h.d)) take(h); break;
    case 'wear': wear(h); break;
    case 'rest': { restAt(me.x, me.z, s.name); me.sit = .01; Snd.puff(300, .1, .8, 1); caption('You rest. If you fall, you will come back to here.', 5); break; }
    case 'dial': turnDial(s, h.d); break;
    case 'mirror': turnMirror(s, h.d); break;
    case 'stone': { const w = s.words; w.set ^= 1 << h.d; Snd.puff(260, .2, .25, 2); break; }
    case 'pull': pull(s); break;
    case 'read': if (h.label) { h.open = true; Snd.puff(2000, .06, .12, 2); } break;
    case 'errand': { const e = errandOf(h); if (!e || s?.sent) break; if (!job && full()) { caption(room() === 1 ? 'You have one pair of hands, and something in them. A belt or a bag would help.' : 'There is no room for it.', 5); break; } job = { ...e }; jobT = 0; Snd.note(4, .15, 0, 0); Snd.note(8, .12, 0, 0, .12); caption('You have it. It takes up some room.', 4); labels(); if (s) { s.sent = true; n.parcel.forEach(m => { m.visible = false; }); } else { const o = temp.filter(t => t.hot?.act === 'errand'); o.forEach(tempKill); } break; }
    case 'deliver': if (job === h.job) deliver(h); break;
    case 'push': { const b = h.b, a = atan2(b.x - me.x, b.z - me.z); b.go = true; b.t = 0; b.vx = sin(a) * 1.7; b.vz = cos(a) * 1.7; Snd.puff(120, .3, .5, 1); break; }
    case 'gate': { const w = s.works; w.set[h.d] ^= 1; Snd.puff(240, .3, .25, 4); setTimeout(() => Snd.puff(500, .22, .9, .6), 220); s.since = time; break; }
    case 'letter': caption(h.d, 9); Snd.puff(2600, .06, .25, 1); tempKill(h.temp); break;
    case 'talk': { s.line = ((s.line ?? -1) + 1) % h.d.length; caption(h.d[s.line], 9); h.label = 'Go on'; for (let i = 0; i < 5; i++) Snd.note(-3 + floor(random() * 4), .05, 0, 3, i * .11); break; }
    case 'dig': if (!s.done) { Snd.puff(300, .25, .5); solve(s, h.x, h.z, 'Just where the table said.'); h.off = true; } break;
  }
}

/* ---- What places do on their own ---- */
let dayT = 0;
function places() {
  let near = 0, pan = 0; const half = floor((day % 1 + 1) % 1 / .66), rung = half !== dayT; dayT = half; // town bells mark the ends of the day
  for (const s of sites.values()) { if (!s.grp) continue; const dx = me.x - s.x, dz = me.z - s.z, d = hypot(dx, dz), n = s.named; if (d > 700) continue;
    s.stacks.forEach((m, i) => m.tick(d < 500 ? 9 : 0, 2.2, d < 500 ? .22 + .05 * sin(i) : 0, .07)); if (d > 260) continue;
    if (rung && s.kind === 'Town' && s.alive) Snd.toll(); if (s.maker && d < 70) { near = max(near, .1 * (1 - d / 70) ** 2); pan = clamp((-dx * cos(me.yaw) + dz * sin(me.yaw)) / max(d, 1), -1, 1); }
    if (d < s.r && (s.kind === 'Town' || s.kind === 'Camp') && !s.wait && limb.onGround && limb.mode === 'loco' && restAt(s.x, s.z, s.name)) told('rest', `If you fall, you will come back to ${s.name}.`);
    if (!s.tidied) { s.tidied = true; for (const h of [...s.hots]) if (['take', 'wear'].includes(h.act) && opened.has(s.key + h.act + h.p.map(v => v.toFixed(1)))) gone(h); }
    n.gift?.forEach((m, i) => { m.rotation.y += dt * .7; m.position.y = m.userData.p.p[1] + sin(time * 1.5 + i) * .05; });
    n.flame?.forEach(m => { m.scale.set(1 + .12 * sin(time * 11), 1 + .16 * sin(time * 9.1), 1 + .12 * cos(time * 13)); m.rotation.y = time * 2; }); if (s.smoke) s.smoke.tick(14, 2.6, .3, .1); if (n.traveller) { n.traveller[0].rotation.z = sin(time * .8) * .02; if (d < 12 && random() < dt * 5) Snd.puff(1200 + random() * 2500, .03, .03, 6); }
    for (const q of s.people) { const x = s.x + q.m.position.x, z = s.z + q.m.position.z, e = hypot(me.x - x, me.z - z), to = e < 6 ? atan2(me.x - x, me.z - z) : q.ry + sin(time * .13 + q.ry * 9) * .7; q.m.rotation.y += angTo(q.m.rotation.y, to) * min(1, dt * 2.5); q.m.rotation.z = sin(time * .9 + q.ry * 5) * .015; }
    if (s.works) waterworks(s, n); if (s.lock) lockLook(s, n); if (s.light) lightLook(s, n); if (s.words) wordsLook(s, n);
    if (n.door) { s.fall = mix(s.fall || 0, s.done ? 1 : 0, 1 - exp(-dt * .9)); const m = n.door[0]; m.position.y = .12 - s.fall * 2.35; m.position.x = m.userData.p.p[0] + (s.fall > .02 && s.fall < .95 ? sin(time * 60) * .006 : 0); m.visible = s.fall < .985; }
  }
  Snd.hum(near, pan);
}

/* ---- Puzzles. The generator proved each can be done; these are the same rules, acted out. ---- */
function startLock(s) { s.turn_ = s.lock.set.map((v, i) => v / s.lock.m[i]); if (s.done) s.lock.set = s.lock.set.map(() => 0); }
function turnDial(s, i) {
  if (s.done) return; const L = s.lock, j = L.jam[i]; if (j && L.set[j[0]] !== j[1]) { Snd.puff(240, .25, .08, 4); s.held = [i, time]; return; }
  L.set[i] = (L.set[i] + 1) % L.m[i]; s.turn_[i] += 1 / L.m[i]; for (const [k, d] of L.link[i]) { L.set[k] = (L.set[k] + d + L.m[k]) % L.m[k]; s.turn_[k] += d / L.m[k]; } Snd.puff(420, .2, .12, 3); setTimeout(() => Snd.puff(800, .12, .05, 5), 160);
  if (L.set.every(v => !v)) setTimeout(() => solve(s, s.x, s.z, 'Every mark is home. Something heavy lets go.'), 700);
}
function lockLook(s, n) { n.dial.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, -s.turn_[i] * PI * 2, 1 - exp(-dt * 9)); const j = s.lock.jam[i], shut = !s.done && j && s.lock.set[j[0]] !== j[1], k = s.held?.[0] === i ? exp(-(time - s.held[1]) * 6) * sin(time * 50) * .02 : 0; n.bar[i].position.y = mix(n.bar[i].position.y, n.bar[i].userData.p.p[1] - (shut ? 0 : .2), 1 - exp(-dt * 8)); n.bar[i].position.x = n.bar[i].userData.p.p[0] + k; n.bar[i].visible = !!j; }); }

const beamStuff = new THREE.MeshBasicMaterial({ color: new Color(5, 4.4, 3), transparent: true, opacity: .55, depthWrite: false, blending: 2 }), beamShape = new THREE.BoxGeometry(1, 1, 1);
function runBeam(q) { // the same walk as puzzle.rs
  const n = q.n, path = []; let x = 0, y = q.row, dx = 1, dy = 0; for (let k = 0; k < n * n * 2; k++) { if (x < 0 || y < 0 || x >= n || y >= n) return { path, out: [dx, dy] }; const c = y * n + x; path.push(c); if (c === q.end) return { path, hit: true, done: q.lamps.every(l => path.includes(l)) }; if (q.stones.includes(c)) return { path }; const m = q.mirrors.indexOf(c); if (m >= 0) [dx, dy] = q.set >> m & 1 ? [-dy, -dx] : [dy, dx]; x += dx; y += dy; } return { path };
}
function startLight(s) { const q = s.light; if (s.done) q.set = q.sol.reduce((a, i) => q.link[i].reduce((t, j) => t ^ 1 << j, a ^ 1 << i), q.set); s.beams = []; castBeam(s); }
function castBeam(s) {
  const q = s.light, r = runBeam(q), at = c => [q.o[0] + c % q.n * q.u, q.o[2] + floor(c / q.n) * q.u]; s.beams.forEach(m => m.removeFromParent()); s.beams = []; const pts = [[q.o[0] - q.u + .2, q.o[2] + q.row * q.u], ...r.path.map(at)]; if (r.out) { const e = pts[pts.length - 1]; pts.push([e[0] + r.out[0] * q.u * .9, e[1] + r.out[1] * q.u * .9]); }
  for (let i = 1; i < pts.length; i++) { const [a, b] = [pts[i - 1], pts[i]], m = new THREE.Mesh(beamShape, beamStuff), l = hypot(b[0] - a[0], b[1] - a[1]); m.scale.set(abs(b[0] - a[0]) > .1 ? l : .035, .035, abs(b[0] - a[0]) > .1 ? .035 : l); m.position.set((a[0] + b[0]) / 2, q.o[1], (a[1] + b[1]) / 2); s.grp.add(m); s.beams.push(m); }
  q.on = q.lamps.map(l => r.path.includes(l)); q.hit = !!r.hit; return r.done;
}
function turnMirror(s, i) { if (s.done) return; const q = s.light; q.set = q.link[i].reduce((t, j) => t ^ 1 << j, q.set ^ 1 << i); Snd.puff(900, .12, .2, 3); const ok = castBeam(s); q.on.forEach((v, k) => { if (v) Snd.note(4 + k * 2, .08, 0, 1, .1 * k); }); if (ok) setTimeout(() => solve(s, s.x, s.z, 'The crystal takes the light, and the tower door goes down.'), 700); }
function lightLook(s, n) { const q = s.light; n.mirror.forEach((m, i) => { m.rotation.y += angTo(m.rotation.y, (q.set >> i & 1 ? 1 : -1) * PI / 4 + (q.set >> i & 1 ? 0 : 0)) * (1 - exp(-dt * 9)); }); n.bulb?.forEach((m, i) => { m.scale.setScalar(mix(m.scale.x, q.on[i] ? 1.35 + .05 * sin(time * 7) : .8, .2)); }); n.prism[0].rotation.y += dt * (q.hit ? 1.4 : .1); beamStuff.opacity = .5 + .08 * sin(time * 13); }

function startWords(s) { if (s.done) s.words.set = s.words.answer; }
function pull(s) { if (s.done) return; s.pulled = time; Snd.puff(200, .35, .3, 1.5); const w = s.words; if (w.set === w.answer) setTimeout(() => solve(s, s.x, s.z, 'It was true, or as true as it said it was. The door goes down.'), 600); else { w.set = 0; setTimeout(() => { Snd.no(); caption('Something falls, a long way inside. The stones all lie down again.', 5); }, 500); } }
function wordsLook(s, n) { n.stone.forEach((m, i) => { const up = s.words.set >> i & 1; m.rotation.x = mix(m.rotation.x, up ? 0 : PI / 2, 1 - exp(-dt * 7)); m.position.y = mix(m.position.y, m.userData.p.p[1] + (up ? 0 : .03), 1 - exp(-dt * 7)); }); n.pull[0].rotation.x = 1.1 * exp(-(time - (s.pulled ?? -9)) * 2.2); }

/** Water goes where the gates send it. Only the run that reaches the wheel does any work. */
function waterworks(s, n) {
  const w = s.works, D = w.deep, on = new Set([0]); let g = 0, k = 0; s.flow ||= n.stream.map(() => 0); for (let lv = 0; lv < D; lv++) { on.add(1 + 2 * g + w.set[g]); k = k * 2 + w.set[g]; g = g * 2 + 1 + w.set[g]; }
  const order = [...on]; n.stream.forEach((m, i) => { const at = order.indexOf(i), fed = at <= 0 ? at === 0 : s.flow[order[at - 1]] > .85; s.flow[i] = clamp(s.flow[i] + dt * (at >= 0 && fed ? 1.1 : -1.4), 0, 1); m.visible = s.flow[i] > .02; m.scale.z = max(.02, s.flow[i]); }); n.gate.forEach((m, i) => { m.rotation.y = m.userData.p.ry + mix(m.userData.q ?? 0, w.set[i] ? .55 : -.55, 1); }); n.lever.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, w.set[i] ? -.22 : .22, min(1, dt * 6)); });
  const runs = k === w.goal && s.flow[order[order.length - 1]] > .9; s.turn = mix(s.turn || 0, runs ? 1 : 0, dt * .8); n.wheel[0].rotation.order = 'YXZ'; n.wheel[0].rotation.x += s.turn * dt * 2.2; if (runs && !s.done && s.turn > .6) solve(s, s.x + w.vault[0], s.z + w.vault[1], 'The wheel takes the weight, and the lid comes up.'); if (s.done) { s.lift = min(1, (s.lift || 0) + dt * .5); n.lid.forEach(m => { m.position.y = .8 + s.lift * .5; m.position.x = m.userData.p.p[0] + s.lift * 1.7 * cos(m.userData.p.ry); m.position.z = m.userData.p.p[2] - s.lift * 1.7 * sin(m.userData.p.ry); m.rotation.z = -s.lift * .5; }); }
}

/* ---- Going somewhere else entirely ---- */
let travelling = false; const wait = ms => new Promise(r => setTimeout(r, ms));
async function travel(x, z, say, quiet) {
  if (travelling) return; travelling = true; const f = $('fade'); if (!quiet) f.style.background = '#' + U.uSkyH.value.clone().convertLinearToSRGB().getHexString(); f.style.opacity = 1; if (!quiet) Snd.puff(300, .25, 1.2, 1, 2400); await wait(480);
  epoch++; for (const s of sites.values()) if (s.grp) killSite(s); sites.clear(); siteBusy = 0; for (const n of nodes.values()) fell(n); nodes.clear(); inflight = 0; want = []; trunks = []; trunkDue = true; temp.forEach(tempKill); temp.length = 0; stalks = []; beasts.forEach(b => drop(b.g)); beasts.length = 0; herds.length = 0; boulders.forEach(b => drop(b.m)); boulders.length = 0; roost.length = 0; dead.length = 0; fires.length = 0; if (job) job.met = false; person = null; flocks.forEach(q => q.kill()); flocks = []; patchAt = null;
  for (let i = 0; i < 60; i++) { const q = Gen.spot(x, z); if (q.h > q.level + 1 && q.h > 1.5 && q.slope < .6 && (i > 30 || q.woods < .55)) break; x += 23; z += 11; } hc.clear(); me.ride = null; me.sit = 0; place(x, Gen.height(x, z) + .1, z); rebase(x, z); surveyT = 0; readMood(true); hereT = 0; herdT = 2; await ready(); settle(true); f.style.opacity = 0; travelling = false; if (!quiet) Snd.chord(-3); if (say) caption(say, 5);
}

const ready = async () => { const near = () => { const a = floor(me.x / CH - .5), b = floor(me.z / CH - .5); for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) if (!nodes.get(nid(0, a + i, b + j))?.g) return false; const s = side(LEVELS - 1); return patchAt && nodes.get(nid(LEVELS - 1, floor(me.x / s), floor(me.z / s)))?.g && nodes.get(nid(3, floor(me.x / side(3)), floor((me.z) / side(3))))?.g; }; for (let i = 0; i < 700 && !near(); i++) { stream(true); patch(); siteStream(); await wait(25); } survey(); };

/* ---- Frame ---- */
let time = 0, dt = 0, playing = false, last = 0, slow = 0, frames = 0, sowT = 0, saveT = 5;
function tick(d) {
  dt = d; time += dt; U.uTime.value = time % 3600; if (travelling) { stream(); patch(); siteStream(); }
  if (playing && !bird && !travelling) stride(); else if (!travelling) body.advance({ forward: 0, right: 0, run: false, jump: false, crouch: false, pressed: { jump: false, crouch: false, letGo: false, hands: [false, false] } }, dt, cam.aspect, true); settle(); lampLight(); if (abs(me.x - org.x) > 1500 || abs(me.z - org.z) > 1500) rebase(me.x, me.z);
  stream(); patch(); siteStream(); gatherTrunks(); U.uMe.value.set(me.x - org.x, me.y, me.z - org.z); readMood(); cam.getWorldDirection(dir); light_(); weather(); if (playing) { animals(); stones(); errands(); } birds();
  for (const t of temp) if (!t.dead) { t.t += dt; if (t.t > t.life) tempKill(t); else t.tick(t); } for (let i = temp.length; i--;) if (temp[i].dead) temp.splice(i, 1);
  if (waveNow) { waveNow.t += dt; const w = waveNow; U.uRing.value.set(w.x - org.x, w.z - org.z, w.t * 30, w.s * 2 * max(0, 1 - w.t / 3)); if (w.t > 3) { waveNow = null; U.uRing.value.w = 0; } }
  quake = max(0, quake - dt * 1.2); me.low = mix(me.low || 0, me.sit ? .75 : 0, 1 - exp(-dt * 5)); if (me.sit) me.sit = min(1, me.sit + dt * .8);
  const st = calm ? 0 : 1, C = body.view.camera; let cx = C.position.x - org.x, cy = C.position.y - me.low, czz = C.position.z - org.z, yaw = C.rotation.y;
  if (bird) { const b = bird; b.t += dt; b.yaw = me.yaw; const gh = surf(b.x, b.z); b.y = mix(b.y, max(gh + 26, me.y + 16), dt * .9); b.x += -sin(b.yaw) * 30 * dt; b.z += -cos(b.yaw) * 30 * dt; shift(b.m, b.x, b.z); b.m.position.y = b.y; b.m.rotation.y = b.yaw + PI; const k = b.t > 13 ? smooth(14.2, 13, b.t) : smooth(0, 1.6, b.t); cx = mix(cx, b.x - org.x + sin(b.yaw) * 3.4, k); czz = mix(czz, b.z - org.z + cos(b.yaw) * 3.4, k); cy = mix(cy, b.y + 1.1, k); if (b.t > 14.2 && b.t < 90 || b.t > 100.2) { drop(b.m); bird = null; } else if (b.t >= 99 && b.t < 99.2 && !b.back) { b.back = 1; b.t = 13; } }
  cam.position.set(cx, cy, czz); cam.rotation.set(C.rotation.x + quake * st * sin(time * 47) * .008, yaw, C.rotation.z + quake * st * sin(time * 39) * .008); body.body.visible = playing && me.low < .2;
  Film.uC.under.value = (() => { const q = Gen.water(cx + org.x, czz + org.z); return q > cy ? 1 : 0; })(); if (held) { held.visible = !bird && limb.mode === 'loco'; if (pulse && inHand() === 5) held.rotation.z += dt * 4; } grips();
  cam.updateMatrixWorld(); if (playing) { places(); look(); } Snd.air(hypot(me.vx, me.vz), max(0, me.y - 20));
  if (playing && (saveT -= dt) < 0) { saveT = 4; save(); }
}
function frame(now) { requestAnimationFrame(frame); const raw = (now - last) / 1000; last = now; if (document.hidden || !moodNow) return; tick(min(.05, max(.001, raw))); draw();
  if (playing && raw < .5) { frames++; slow += raw; if (frames === 90) { const f = slow / 90; frames = 0; slow = 0; if (f > .027) lower(); } } }
function draw() { R.info.reset(); Film.draw(R, scene, cam); }
/** Where a free hand would take hold, and how long the hands have left. */
const gripMarks = [0, 1].map(() => { const m = new THREE.Mesh(new THREE.BoxGeometry(.09, .012, .012), new THREE.MeshBasicMaterial({ color: new Color(3, 1.9, .5), transparent: true, opacity: .8, depthTest: false })); m.renderOrder = 9; m.visible = false; put(m, 0, 0, 0); return m; }); let gripT = 0;
function grips() {
  if ((gripT -= dt) < 0) { gripT = .08; const h = playing && !bird && !travelling ? body.holds() : []; gripMarks.forEach((m, i) => { const q = h.find(o => o.hand === i); m.visible = !!q; if (q) { shift(m, q.x + q.nx * .02, q.z + q.nz * .02); m.position.y = q.y + .015; m.rotation.y = abs(q.nx) > .5 ? PI / 2 : 0; m.material.opacity = limb.mode === 'hang' ? .85 : .45; } }); }
  const k = limb.stamina, e = $('grip'); e.style.opacity = limb.mode === 'hang' || k < .98 ? 1 : 0; e.firstChild.style.transform = `scaleX(${k})`; e.classList.toggle('low', k < .25);
}
let level = 0; function lower() { level++; if (level === 1) { ratio = min(ratio, 1); size(); } else if (level === 2) { Film.quality = 1; grass.forEach(g => { g.geometry.instanceCount *= .55; }); lamps[0].shadow.mapSize.set(1024, 1024); lamps.forEach((l, i) => { if (i === 0) { l.shadow.map?.dispose(); l.shadow.map = null; } }); } else if (level === 3) { ratio = .75; Film.quality = 0; size(); } else if (level === 4) { ratio = .6; size(); grass[2].visible = false; grass[1].geometry.instanceCount *= .5; } }


/** Close-up materials are computed by the generator once, at the start; the leaves are painted here. */
async function darkroom() {
  const N = 512, L = 8, a = new Uint8Array(N * N * 4 * L); let n = 0; await Promise.all(Array.from({ length: L }, (_, i) => Gen.ask('texture', i).then(r => { a.set(r.px, i * N * N * 4); $('go').textContent = `Laying the ground, ${Math.round(++n / L * 100)}%`; })));
  const t = new THREE.DataArrayTexture(a, N, N, L); t.format = THREE.RGBAFormat; t.wrapS = t.wrapT = THREE.RepeatWrapping; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.generateMipmaps = true; t.anisotropy = min(8, R.capabilities.getMaxAnisotropy()); t.needsUpdate = true; U.uTex.value = t; U.uLeaf.value = drawLeaves(min(8, R.capabilities.getMaxAnisotropy())); $('go').textContent = 'Growing the hills…';
}

/* ---- Hands on the controls ---- */
$('keys').innerHTML = (touch ? [['Left thumb', 'walk, push far to run'], ['Right thumb', 'look; tap to touch or take hold'], ['Buttons', 'jump, crouch, use, rest']] : [['W A S D', 'walk, climb'], ['Shift', 'run'], ['Space', 'jump; hold to leap from a wall'], ['Left, right click', 'take hold with that hand'], ['C or Ctrl', 'crouch; at an edge, to climb down'], ['E', 'touch, take, talk'], ['Q and R', 'use what you hold, or change it'], ['X', 'let go'], ['Z', 'sit, and let time pass'], ['V or wheel', 'step outside yourself']]).map(([a, b]) => `<div><dt>${a}</dt><dd>${b}</dd></div>`).join('');
let locked = false, drag = null, dragged = 0; const turnBy = (x, y, k) => { me.yaw -= x * k; me.pitch = clamp(me.pitch - y * k, -1.5, 1.5); };
const lock = () => { if (touch) return; try { cv.requestPointerLock()?.catch?.(() => {}); } catch { /* drag to look instead */ } };
document.addEventListener('pointerlockchange', () => { locked = document.pointerLockElement === cv; });
addEventListener('mousemove', e => { if (playing && locked) turnBy(e.movementX, e.movementY, .0021); });
const reachOut = i => { const h = limb.hands[i]; if (hot && $('act').textContent && h.state === 'free' && limb.mode !== 'hang' && !limb.findGrip(h, true, true)) act(); else press.hands[i] = true; }, reachAny = () => { const [a, b] = limb.hands; reachOut(b.state === 'free' ? 1 : a.state === 'free' ? 0 : (a.hold?.y ?? 0) < (b.hold?.y ?? 0) ? 0 : 1); }, sit = () => { me.sit = me.sit ? 0 : .01; if (me.sit) caption('You sit. The day gets on with it.', 3); };
addEventListener('keydown', e => { if (!playing || e.metaKey || e.altKey) return; if (e.ctrlKey && ['KeyS', 'KeyD', 'KeyA', 'KeyE', 'KeyF'].includes(e.code)) e.preventDefault(); if (['Space', 'ArrowUp', 'ArrowDown'].includes(e.code)) e.preventDefault(); if (e.repeat) return; key[e.code] = true; if (e.code === 'Space') press.jump = true; if (e.code === 'KeyC' || e.code === 'ControlLeft') press.crouch = true; if (e.code === 'KeyX') press.letGo = true; if (e.code === 'KeyV') body.view.toggle(); if (e.code === 'KeyE') act(); if (e.code === 'KeyQ') useHand(true); if (e.code === 'KeyR') nextItem(); if (e.code === 'KeyZ') sit(); if (e.code === 'KeyM') caption(Snd.mute() ? 'Quiet.' : 'Sound on.', 2); });
addEventListener('keyup', e => { key[e.code] = false; if (e.code === 'KeyQ') useHand(false); }); addEventListener('wheel', e => { if (playing && Math.abs(e.deltaY) > 20) body.view.zoomBy(Math.sign(e.deltaY)); }, { passive: true }); addEventListener('blur', () => { for (const k in key) key[k] = false; pulse = false; });
const fingers = new Map();
cv.addEventListener('pointerdown', e => { if (!playing) return; if (e.pointerType === 'mouse') { if (locked) reachOut(e.button === 2 ? 1 : 0); else { lock(); drag = [e.clientX, e.clientY]; dragged = 0; } return; } cv.setPointerCapture(e.pointerId); const L = e.clientX < innerWidth * .45 && ![...fingers.values()].some(f => f.L); fingers.set(e.pointerId, { L, x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, t: time }); if (L) Object.assign($('stick').style, { display: 'block', left: e.clientX + 'px', top: e.clientY + 'px' }); });
addEventListener('pointermove', e => { if (drag && !locked && e.pointerType === 'mouse') { turnBy(e.clientX - drag[0], e.clientY - drag[1], -.004); dragged += abs(e.clientX - drag[0]) + abs(e.clientY - drag[1]); drag = [e.clientX, e.clientY]; } const f = fingers.get(e.pointerId); if (!f) return; if (f.L) { const dx = e.clientX - f.sx, dy = e.clientY - f.sy, l = max(48, hypot(dx, dy)); stick.x = dx / l; stick.y = dy / l; $('stick').firstChild.style.transform = `translate(${stick.x * 44}px,${stick.y * 44}px)`; } else { turnBy(e.clientX - f.x, e.clientY - f.y, .0055); f.x = e.clientX; f.y = e.clientY; } });
const lift = e => { if (drag && e.pointerType === 'mouse') { if (dragged < 5 && !locked) reachOut(e.button === 2 ? 1 : 0); drag = null; } const f = fingers.get(e.pointerId); if (!f) return; fingers.delete(e.pointerId); if (f.L) { stick.x = stick.y = 0; $('stick').style.display = 'none'; } else if (hypot(e.clientX - f.sx, e.clientY - f.sy) < 9 && time - f.t < .3) reachAny(); }; addEventListener('pointerup', lift); addEventListener('pointercancel', lift);
const pad = (id, d, u) => { const b = $(id); b.addEventListener('pointerdown', e => { e.preventDefault(); d(); }); for (const k of ['pointerup', 'pointercancel', 'pointerleave']) b.addEventListener(k, () => u?.()); }; pad('pj', () => { key.Space = true; press.jump = true; }, () => { key.Space = false; }); pad('pe', act); pad('pd', () => { key.crouch = !key.crouch; press.crouch = key.crouch; }); pad('pc', sit); pad('pq', () => useHand(true), () => useHand(false)); pad('pr', nextItem);
addEventListener('contextmenu', e => { if (playing) e.preventDefault(); });

/* ---- Beginning. A world is a seed, and any laws set by hand; both are in the address. ---- */
const LAW = 'rchmspax', LAWS = [['Relief', 'flat', 'towering'], ['Cliffs', 'smooth hills', 'all rock'], ['Warmth', 'cold', 'hot'], ['Rain', 'dry', 'wet'], ['Sea', 'drawn back', 'come in'], ['People', 'few', 'many'], ['Age', 'young', 'ancient'], ['Strangeness', 'plain', 'unearthly']];
const NONE = () => Array(8).fill(-1), toHash = w => 'w' + w.seed + w.laws.map((v, i) => v < 0 ? '' : '.' + LAW[i] + round(v * 100)).join(''), fromHash = h => { const m = /^#?w(\d+)((?:\.[a-z]\d+)*)$/.exec(h); if (!m) return null; const laws = NONE(); for (const q of m[2].split('.').slice(1)) { const i = LAW.indexOf(q[0]); if (i >= 0) laws[i] = min(100, +q.slice(1)) / 100; } return { seed: +m[1] >>> 0, laws }; };
const store = 'endless-3', dice = () => ({ seed: floor(random() * 4e9), laws: NONE() }); let world;
const save = () => { try { localStorage.setItem(store, JSON.stringify({ world: toHash(world), x: me.x, z: me.z, y: me.y, day, bag, rest, opened: [...opened].slice(-400), taught: [...taught], yaw: me.yaw, job: job && { ...job, met: false } })); } catch { /* fine without */ } };
const saved = (() => { try { const s = JSON.parse(localStorage.getItem(store)); return s && Number.isFinite(s.x) && Number.isFinite(s.z) && fromHash(s.world) ? s : null; } catch { return null; } })(), asked = fromHash(location.hash), good = saved && (!asked || toHash(asked) === saved.world);
async function begin(w, from) {
  world = w; $('go').disabled = true; await Gen.start(w.seed, w.laws); body.figure.wear('ember'); body.body.traverse(o => { if (o.isMesh) { o.material = Array.isArray(o.material) ? o.material.map(dress) : dress(o.material); o.frustumCulled = false; } }); await darkroom();
  if (from) { day = from.day; job = from.job || null; Object.assign(bag, from.bag); Object.assign(rest, from.rest); from.opened.forEach(k => opened.add(k)); from.taught.forEach(k => taught.add(k)); } let x = from?.x, z = from?.z; if (!from) { const q = (await Gen.ask('site', 0, 0)).json; x = q.x; z = q.z + 8.5; Object.assign(rest, { x, z, name: q.name }); }
  place(x, max(groundH(x, z), from?.y ?? -999) + .02, z); me.yaw = from?.yaw ?? 0; rebase(x, z); readMood(true); labels(); show(); requestAnimationFrame(frame); await ready(); for (let i = 0; i < 80 && [...sites.values()].some(s => s.wait && hypot(s.x - x, s.z - z) < 160); i++) { siteStream(); await wait(25); } settle(true);
  $('go').disabled = false; $('go').textContent = from ? 'Keep walking' : 'Start walking'; if (sessionStorage.getItem('straight-in')) { sessionStorage.removeItem('straight-in'); $('go').focus(); }
}
$('go').onclick = () => { if (toHash(draft) !== toHash(world)) { goTo(draft); return; } playing = true; Snd.start(); Snd.region(moodNow.seed); $('title').classList.add('off'); $('title').inert = true; $('hud').classList.add('on'); cv.focus(); lock(); title(moodNow.name); };
const goTo = w => { try { localStorage.removeItem(store); sessionStorage.setItem('straight-in', 1); } catch { /* fine */ } location.hash = toHash(w); location.reload(); };
/* Rolling a world: see what it would be like before going there. */
let draft, peeks = 0;
async function preview() {
  const n = ++peeks, q = await Gen.peek(draft.seed, draft.laws); if (n !== peeks) return; $('wname').textContent = q.name; $('wsay').textContent = q.say;
  q.laws.forEach((v, i) => { const e = $('law' + i); e.value = round(v * 100); e.parentElement.classList.toggle('set', draft.laws[i] >= 0); });
  if (world && !$('go').disabled) $('go').textContent = toHash(draft) !== toHash(world) ? 'Go there' : good ? 'Keep walking' : 'Start walking';
}
$('laws').innerHTML = LAWS.map(([n, a, b], i) => `<label><b>${n}</b><input type="range" id="law${i}" min="0" max="100" aria-label="${n}, from ${a} to ${b}"><span>${a}</span><span>${b}</span></label>`).join('');
LAWS.forEach((_, i) => { $('law' + i).oninput = e => { draft = { seed: draft.seed, laws: draft.laws.map((v, k) => k === i ? e.target.value / 100 : v) }; preview(); }; });
$('new').onclick = () => { draft = { seed: dice().seed, laws: draft.laws }; preview(); }; $('loose').onclick = () => { draft = { seed: draft.seed, laws: NONE() }; preview(); };
draft = good ? fromHash(saved.world) : asked || dice(); if (!asked && !good) history.replaceState(null, '', '#' + toHash(draft)); preview();
begin(draft, good ? saved : null).catch(e => { $('go').textContent = 'This browser could not start the walk'; console.error(e); });

window.walk = { me, sites, tick, draw, travel, place, bag, body, limb, ground, settle, press, key, act, take, show, labels, rest, turnDial, turnMirror, pull, U, W, R, Film, scene, cam, nodes, beasts, herds, boulders, fires, temp, flocks: () => flocks, roost, dead, lightning, fire, alarm, kill, doing, solve, caption, get day() { return day; }, set day(v) { day = v; }, get hot() { return hot; }, get mood() { return moodNow; }, get job() { return job; }, get person() { return person; }, set mute(v) { Snd.mute(); }, stream, want: () => want.length, away: () => travelling || !!dying };