// The walk: moving, looking, carrying, and what the made things do when you touch them.
let pal = Array.from({ length: 13 }, () => new Color(.5, .5, .5)), moodNow = null, moodAt = 0;
/* ---- Things that are only here for now: fallen gifts, stalks, lights, animals ---- */
const temp = []; const tempAdd = (o, x, y, z, life, tick) => { put(o, x, y, z); const t = { o, x, y, z, t: 0, life, tick }; temp.push(t); return t; };
const tempKill = t => { drop(t.o); t.dead = true; t.end?.(); };
const cache = new Map(); const creature = (kind, seed) => { const id = moodNow ? moodNow.id : '0,0', k = kind + '|' + seed + '|' + id; if (!cache.has(k)) { if (cache.size > 60) cache.clear(); const [i, j] = id.split(',').map(Number); cache.set(k, Gen.ask('creature', kind, seed, i, j).then(r => r.parts.map(p => p && madeGeom(p)))); } return cache.get(k); };
const somebody = (i, j, seed) => { const k = `someone|${i}|${j}|${seed}`; if (!cache.has(k)) { if (cache.size > 60) cache.clear(); cache.set(k, Gen.ask('person', i, j, seed).then(r => madeGeom(r.mesh))); } return cache.get(k); };
/** A tool or a parcel, as `look` has it: the number of the specimen, and a cell whose people made it. What was found in a place is numbered by that place. */
const made_ = new Map(), giftMesh = async (id, [form, i, j]) => { const k = [id, form, i, j].join(); if (!made_.has(k)) { if (made_.size > 40) made_.clear(); made_.set(k, Gen.ask('gift', id, form, i, j).then(r => madeGeom(r.mesh))); } return new THREE.Mesh(await made_.get(k), M.thing); };
const lookOf = h => h.look || (h.site ? [h.site.seed % 99991, h.site.i, h.site.j] : newLook()), newLook = () => [floor(random() * 99991), round(me.x / CELL), round(me.z / CELL)];

/* ---- What you carry. One thing, in your hand, until you find something to put the rest in. ---- */
const GIFT = [ // the Makers' tools: what it looks like, its name, what it does, and whether it has to be used
  ['a long feather', 'Feather', touch ? 'Hold Jump in the air to fall slowly' : 'Hold Space in the air to fall slowly'], ['floats', 'Floats', 'Water holds you up'], ['greaves', 'Greaves', 'You run very fast'], ['a coil', 'Coil', 'One enormous leap', true],
  ['a bag of vine seed', 'Vine seed', 'It grows under you', true], ['a slow glass', 'Slow glass', 'Hold it to hurry the sun', true], ['a bell', 'Bell', 'Hidden things answer it', true], ['a glider', 'Glider', 'Throw it and see what it sees', true]];
const WEAR = [['a cord belt', 1, 'waist'], ['a tool belt', 2, 'waist'], ['a satchel', 2, 'shoulder'], ['a pack', 4, 'back']];
const bag = { items: [], /** which specimen of each tool */ looks: {}, at: 0, worn: { waist: null, shoulder: null, back: null } }, room = () => 1 + Object.values(bag.worn).reduce((n, k) => n + (k === null ? 0 : WEAR[k][1]), 0), full = () => bag.items.length + (job ? 1 : 0) >= room();
const has = id => bag.items.includes(id), inHand = () => bag.items[bag.at] ?? null; let held = null, heldId = null, cool = 0, pulse = false;
async function show() { const id = inHand(); labels(); if (id === heldId) return; heldId = id; held?.removeFromParent(); held = null; if (id === null) return; const m = await giftMesh(id, bag.looks[id] ||= newLook()); if (heldId !== id) return; m.scale.setScalar(.2); m.position.set(0, -.045, -.1); m.rotation.set(-1.2, 0, 0); m.castShadow = true; body.figure.hands.hands[1].hand.add(m); held = m; }
/** Which triangles of each piece of the climber's clothes are straps, by what must be found before they show. The rest is the clothes themselves. */
const STRAPS = { shell: [['waist', 3876, 4440], ['bag', 6156, 8820], ['bag', 9216, 11880], ['bag', 14208, 14892]], harness: [['waist', 828, Infinity]], cowl: [['never', 276, 2268]] };
const WHOLE = { pack: 'back', rack: 'bag', sash: 'waist' };
/** The climber wears what you have found, and nothing you have not. */
function wearing() {
  const { waist, shoulder, back } = bag.worn, has = { waist: waist !== null, back: back !== null, bag: back !== null || shoulder !== null, never: false };
  for (const m of body.figure.climbers.active?.meshes || []) {
    const part = m.name.split('/')[1], straps = STRAPS[part]; if (WHOLE[part]) m.visible = has[WHOLE[part]]; if (!straps) continue;
    const g = m.geometry, all = g.userData.all ||= g.index.array.slice(); g.setIndex(new THREE.BufferAttribute(all.filter((_, i) => straps.every(([need, a, b]) => has[need] || i < a || i >= b)), 1));
  }
}
function labels() {
  const id = inHand(), g = id === null ? null : GIFT[id], n = bag.items.length, r = room();
  $('lh').textContent = g ? (g[3] && !touch ? 'Q  ' : '') + g[1] : ''; $('rh').textContent = Array.from({ length: r }, (_, i) => i < n ? (i === bag.at ? '◆' : '●') : i < n + (job ? 1 : 0) ? '■' : '○').join(' ') + (n > 1 && !touch ? '  R' : '');
  $('pq').hidden = !g?.[3]; $('pq').textContent = g ? g[1] : ''; $('pr').hidden = n < 2; wearing();
}
async function layDown(id, x, y, z, look = newLook()) { const m = await giftMesh(id, look), h = { act: 'take', d: id, look, r: 3.4, x, y: y + .9, z }, t = tempAdd(m, x, y + .9, z, 900, () => { m.rotation.y += dt * .8; m.position.y = y + .9 + sin(time * 1.6) * .08; }); t.hot = h; h.temp = t; return t; }
/** Something they do not have yet, if there is anything. */
const reward = (x, y, z) => { const free = GIFT.map((_, i) => i).filter(i => !has(i)); if (free.length) layDown(pick(free), x, y, z); };
const setDown = () => { const id = bag.items.splice(bag.at, 1)[0]; bag.at = max(0, min(bag.at, bag.items.length - 1)); layDown(id, me.x + sin(me.yaw) * .5, me.y - .1, me.z + cos(me.yaw) * .5, bag.looks[id]); };
function take(h) {
  if (full()) { if (!bag.items.length) { caption(`You are carrying ${job.what}. There is no room for anything else until it is delivered.`, 5); return; } setDown(); }
  bag.items.push(h.d); bag.looks[h.d] = lookOf(h); bag.at = bag.items.length - 1; if (heldId === h.d) heldId = null; Snd.note(5, .2, .4, 1); Snd.note(9, .16, .4, 1, .1); if (h.temp) tempKill(h.temp); else gone(h); caption(GIFT[h.d][2] + '.', 4); show();
}
const mark = h => h.site.key + h.act + h.p.map(v => v.toFixed(1)), gone = h => { const s = h.site; opened.add(mark(h)); s.hots = s.hots.filter(q => q !== h); const m = nearestPart(s, h.act === 'wear' ? 'carrier' : 'gift', h.p); if (m) m.visible = false; };
const nearestPart = (s, n, p) => (s.named[n] || []).reduce((a, m) => { const d = hypot(m.position.x - p[0], m.position.z - p[2], m.position.y - p[1]); return d < 1 && (!a || d < a.d) ? { m, d } : a; }, null)?.m;
const gain = d => { const [, more, where] = WEAR[d], old = bag.worn[where]; return more - (old === null ? 0 : WEAR[old][1]); };
function wear(h) { if (gain(h.d) <= 0) return; bag.worn[WEAR[h.d][2]] = h.d; gone(h); Snd.puff(700, .2, .3, 2); caption(`${cap(WEAR[h.d][0])}. Room for ${room()}.`, 4); labels(); }
function nextItem() { if (bag.items.length < 2) return; bag.at = (bag.at + 1) % bag.items.length; Snd.puff(900, .1, .1, 2); show(); }
function useHand(down) {
  pulse = down; if (!down || cool > time) return; const id = inHand(); if (id === null || !GIFT[id][3]) return; cool = time + [0, 0, 0, .4, 2.2, 0, 5, 1][id]; const c = body.climber;
  if (id === 3) { if (c.mode === 'loco' && (c.onGround || me.ride)) { c.vel.y = 17.5; c.vel.x += -sin(me.yaw) * 9; c.vel.z += -cos(me.yaw) * 9; c.onGround = c.jumping = false; me.ride = null; me.sit = 0; Snd.puff(300, .2, .4, 1, 1500); Snd.note(7, .1); } else cool = 0; }
  if (id === 4) stalk();
  if (id === 6) { Snd.note(9, .26, 0, 1); Snd.note(12, .12, 0, 1, .3); wave(me.x, me.z, .5); let n = 0; for (const s of sites.values()) if (!s.wait && !s.done && secret(s) && hypot(s.x - me.x, s.z - me.z) < 420) { n++; const [x, z] = secretAt(s); pillar(x, z, 9); Snd.note(5 + n * 2, .06, clamp((x - me.x) / 100, -1, 1), 1, .5 + n * .22); } if (!n) caption('Nothing answers.', 3); }
  if (id === 7) { if (bird || c.onGround) fly(); else cool = 0; }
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
async function fly() { if (bird) { bird.t = 99; return; } const m = await giftMesh(7, bag.looks[7] ||= newLook()), d = { x: -sin(me.yaw), z: -cos(me.yaw) }; m.scale.setScalar(1); Snd.puff(700, .1, 1.2, 1, 2000); bird = { x: me.x, y: me.y + 2, z: me.z, yaw: me.yaw, t: 0, d, m: put(m, me.x, me.y + 2, me.z) }; caption(touch ? 'Drag to steer.' : 'Look to steer. Press again to come back.', 3); }



let waveNow = null; function wave(x, z, s) { waveNow = { x, z, t: 0, s }; }
function solve(s, x, z, note) { if (s.done) return; s.done = true; opened.add(s.key); Snd.chord(); wave(x, z, .8); s.solvedAt = time; const a = me.yaw; if (!s.door) reward(x + sin(a) * 1.6, groundH(x, z), z + cos(a) * 1.6); if (note) caption(note, 5); finishLook(s); }

/* ---- Errands ---- */
let job = null, person = null; const pacesTo = (x, z) => round(hypot(x - me.x, z - me.z) / .75 / 20) * 20; /* as words::paces */ let jobT = 0, aimAt = null;
/** Places come with their errand worked out. A loose parcel's has to be asked for: it is null until the answer comes. */
function errandOf(h) { if (h.e === undefined) { h.e = null; Gen.ask('errand', h.i ?? h.site.i, h.j ?? h.site.j, h.sd ?? h.site.seed, h.turn || 0).then(r => { h.e = r.errand; }); } return h.e; }
function errands() {
  $('aim').hidden = !aimAt; if (aimAt) $('aim').style.transform = `rotate(${atan2(aimAt[0] - me.x, me.z - aimAt[1]) + me.yaw}rad)`;
  if ((jobT -= dt) < 0) { jobT = .5; const s = job && sites.get(job.i + ',' + job.j), x = s && !s.wait ? s.x : job && job.i * CELL, z = s && !s.wait ? s.z : job && job.j * CELL; const t = !job ? '' : `${job.what} → ${job.who}`, near = s && !s.wait && hypot(x - me.x, z - me.z) < 45, way = near || !job ? '' : `${pacesTo(x, z)} paces`; if ($('far').textContent !== way) $('far').textContent = way; aimAt = near || !job ? null : [x, z]; if ($('job').textContent !== t) $('job').textContent = t;
    if (job && s && !s.wait && !job.met) { job.met = true; waitHere(s, job); } }
}
async function waitHere(s, j) {
  const g = await somebody(s.i, s.j, floor(abs(s.seed) % 1e6)); const m = new THREE.Mesh(g, M.thing); m.castShadow = true; const from = atan2(me.x - s.x, me.z - s.z), a = [.5, -.5, .9, -.9, 1.3, -1.3, 1.8, -1.8, 2.4, 3.1].map(d => from + d).find(a => isClear(s, sin(a) * s.r * .92, cos(a) * s.r * .92, .7)) ?? from, x = s.x + sin(a) * s.r * .92, z = s.z + cos(a) * s.r * .92, y = surf(x, z);
  const t = tempAdd(m, x, y, z, 1e9, t => { m.rotation.y = atan2(me.x - x, me.z - z); m.position.y = y + abs(sin(time * 5)) * .12 * smooth(26, 8, hypot(me.x - x, me.z - z)) * (j.done ? 0 : 1); if (j.done && hypot(me.x - x, me.z - z) > 160) t.t = 2e9; }); t.end = () => { if (!j.done) j.met = false; if (person === t) person = null; }; t.name = cap(j.who) + ', waiting.'; person = t; t.hot = { act: 'deliver', label: 'Hand it over', r: 3.6, x, y: y + 1.3, z, temp: t, s, job: j };
}
async function deliver(h) {
  const j = h.job, t = h.temp; j.done = true; if (j.from) opened.add(j.from + 'sent'); if (job === j) job = null; jobT = 0; labels(); Snd.chord(1); wave(h.x, h.z, .6); caption(j.thanks, 7); const a = me.yaw; reward(h.x - cos(a) * 3, h.y - 1.3, h.z + sin(a) * 3);
  t.hot = { act: 'talk', label: 'Talk', r: 3.6, x: h.x, y: h.y, z: h.z, d: ['There are two more, if your hands are free. They go different ways.', j.thanks, 'You have been past ' + pick([...sites.values()].filter(q => q.name).map(q => q.name)) + ', by the look of your boots.'] };
  for (const turn of [0, 1]) { const [form, ...from] = newLook(), said = abs(h.s.seed + 77) % 4e9, what = (await Gen.ask('errand', h.s.i, h.s.j, said, turn)).errand?.what || '', m = await giftMesh(8, [wrapped(what, form), ...from]), sd = (turn ? 1 : -1), x = h.x + cos(a) * sd * 1.5 - sin(a) * .9, z = h.z - sin(a) * sd * 1.5 - cos(a) * .9, y = surf(x, z); m.castShadow = true; m.rotation.y = random() * 3; const b = tempAdd(m, x, y, z, 900, () => {}); b.hot = { act: 'errand', label: 'Take this one', r: 3, x, y: y + .4, z, i: h.s.i, j: h.s.j, sd: said, turn, temp: b }; errandOf(b.hot); }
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
  shadeT++; lamps.forEach((l, i) => { if (!l.due && shadeT % [1, 4, 20][i] !== [0, 1, 7][i]) return; l.due = false; const r = SPAN[i], tx = r * 2 / 2048, d = v4.copy(L).setY(max(L.y, .07)).normalize(), fw = i === 2 ? 180 : r * .55; const px = me.x - org.x - sin(me.yaw) * fw, pz = me.z - org.z - cos(me.yaw) * fw, q = max(tx * 8, .5); l.target.position.set(round(px / q) * q, round(me.y / q) * q, round(pz / q) * q); l.position.copy(l.target.position).addScaledVector(d, i === 2 ? 1700 : 480); l.target.updateMatrixWorld(); l.shadow.needsUpdate = true; if (!i) { lampDir.copy(L); dim(L.y < .45); } }); U.uLamp.value.copy(lampDir).setY(max(lampDir.y, .07)).normalize();
}

/* ---- Walking. The climber moves the body and the eye; this tells them what is asked for and what is underfoot. ---- */
const key = {}, stick = { x: 0, y: 0 }, press = { jump: false, crouch: false, letGo: false, hands: [false, false] }; let quake = 0, indoors = false, roofT = 0;
const underfoot = (x, z, y) => {
  let g = groundH(x, z); if (has(1)) { const l = waterH(x, z); if (l > g && y > l - .4) g = l + .02; }
  for (const t of stalks) if (!t.dead && hypot(x - t.sol.x, z - t.sol.z) < t.sol.a && y > t.sol.y1 - 3) g = max(g, t.sol.y1);
  for (const b of beasts) if (b.surf > g && y > b.surf - 1.2 && hypot(b.x - x, b.z - z) < b.r) g = b.surf; return g; };
const body = new Climb.Walk(underfoot, (x, z) => has(1) ? -999 : waterH(x, z)), ground = body.ground, limb = body.climber, was = { x: 0, z: 0 }; put(body.body, 0, 0, 0); body.view.setLens = () => {};
Object.defineProperties(me, { yaw: { get: () => body.view.yaw, set: v => { body.view.yaw = v; } }, pitch: { get: () => body.view.pitch, set: v => { body.view.pitch = clamp(v, -1.5, 1.5); } } });
const place = (x, y, z) => { me.x = was.x = x; me.y = y; me.z = was.z = z; me.vx = me.vy = me.vz = 0; body.put(x, y, z); };
const rest = { x: 0, z: 0, name: '' }; const restAt = (x, z, name) => { if (rest.name === name && hypot(rest.x - x, rest.z - z) < 40) return false; Object.assign(rest, { x, z, name }); return true; };
let dying = 0; const safe = { x: 0, y: 0, z: 0 }; // where they last stood: what is saved, so nobody comes back in mid-air
function stride() {
  if (limb.mode === 'dead') { if (!dying) fallen(); }
  if (me.x !== was.x || me.z !== was.z) { body.carry(me.x - was.x, me.z - was.z); } // carried, on something's back
  let fx = (key.KeyD || key.ArrowRight ? 1 : 0) - (key.KeyA || key.ArrowLeft ? 1 : 0) + stick.x, fz = (key.KeyW || key.ArrowUp ? 1 : 0) - (key.KeyS || key.ArrowDown ? 1 : 0) - stick.y; const l = hypot(fx, fz); if (l > 1) { fx /= l; fz /= l; } if (l > .15 || press.jump || limb.mode === 'hang') me.sit = 0;
  const run = !!(key.ShiftLeft || key.ShiftRight) || hypot(stick.x, stick.y) > .93, crouch = !!(key.KeyC || key.crouch);
  Climb.TUNE.runSpeed = has(2) ? 15 : 6.2; const glide = has(0) && !limb.onGround && limb.mode === 'loco' && key.Space && limb.vel.y < 0; if (glide) { limb.vel.y = max(limb.vel.y, -2.3); const k = 1 - exp(-dt * 1.4); limb.vel.x = mix(limb.vel.x, -sin(me.yaw) * 13, k); limb.vel.z = mix(limb.vel.z, -cos(me.yaw) * 13, k); }
  body.advance({ forward: fz, right: fx, run, jump: !!key.Space, crouch, pressed: { ...press, hands: [...press.hands] } }, dt, cam.aspect); press.jump = press.crouch = press.letGo = false; press.hands = [false, false];
  const p = limb.pos; if (limb.mode === 'loco' && !limb.crouched) for (let i = 0; i < trunks.length; i += 5) { const dx = p.x - trunks[i]; if (dx > 4 || dx < -4) continue; const dz = p.z - trunks[i + 1], r = trunks[i + 2] + .3, d = hypot(dx, dz); if (d < r && d > .001 && p.y < trunks[i + 3] - .3 && p.y + 1.6 > trunks[i + 4]) body.push(dx * (r / d - 1), dz * (r / d - 1)); }
  if (limb.onGround || limb.mode === 'swim') Object.assign(safe, { x: p.x, y: p.y, z: p.z });
  me.ground = limb.onGround; me.x = was.x = p.x; me.y = p.y; me.z = was.z = p.z; me.vx = limb.vel.x; me.vy = limb.vel.y; me.vz = limb.vel.z; me.water = limb.mode === 'swim'; me.lake = waterH(me.x, me.z); me.wade = !has(1) && me.lake > me.y + .05;
  if (me.wade && me.lake > me.y + .3 && W.here) { const q = min(1, (me.lake - me.y) * 1.1) * 2.6; body.push(W.here.fx * q * dt, W.here.fz * q * dt); me.x = was.x = p.x; me.z = was.z = p.z; }
  let ride = null; if (limb.onGround) for (const b of beasts) if (abs(b.surf - me.y) < .15 && hypot(b.x - me.x, b.z - me.z) < b.r) ride = b; if (ride && ride !== me.was) caption('It has not noticed, or does not mind.', 4); me.ride = me.was = ride;
  for (const e of body.events.splice(0)) heard(e); const scree = hypot(limb.scree.x, limb.scree.z); if (scree > .6 && random() < dt * 14) Snd.puff(300 + random() * 500, .08 * min(1, scree / 3), .16, 1.5);
  if ((roofT -= dt) < 0) { roofT = .35; indoors = limb.mode !== 'dead' && [[0, 0], [.5, .4], [-.4, .5]].every(([a, b]) => ground.query(me.x + a - .05, me.y + 1.9, me.z + b - .05, me.x + a + .05, me.y + 14, me.z + b + .05, []).length > 0); hintEdge(); }
  // geysers
  for (const s of sites.values()) if (s.jets) s.jets.forEach((j, i) => { const v = s.vents[i], c = (time + i * 2.7) % v[3], up = c < 1.3 ? sin(c / 1.3 * PI) : 0, h = up * v[2] * .75; j.tick(max(.1, h), 2.2, up * .8, 1.1); const d = hypot(s.x + v[0] - me.x, s.z + v[1] - me.z); if (c < dt * 1.5 && d < 90) Snd.puff(500, .3 * (1 - d / 90), 1.3, .5, 1800); if (c < .5 && d < 1.3 && me.y < s.y + 1.5) { limb.vel.y = v[2]; limb.onGround = limb.jumping = false; me.sit = 0; } });
}
const onRock = () => me.y > groundH(me.x, me.z) + .05;
function footfall(run) { const h = W.here; Snd.step(me.wade || me.water, run ? 1 : 0, onRock() || h && h.slope > .7 ? 'rock' : W.frost > .5 || (h && h.temp < .12) ? 'snow' : pal[4].r > .4 && moodNow.m < .2 ? 'sand' : 'grass'); }
function heard(e) {
  const t = e.type; if (t === 'step') footfall(e.speed > 4); else if (t === 'grab') { Snd.puff(e.cls === 2 ? 420 : 900, .17, .07, 2.5); told('grip', 'Hands tire. The bar is how long yours will hold; feet on something help. ' + (touch ? 'Push up to climb.' : 'W to climb.')); } else if (t === 'release' && !e.quiet) Snd.puff(1500, .05, .05, 4); else if (t === 'land' && e.v > 5) { Snd.puff(140, min(.4, e.v * .02), .25); quake = max(quake, e.hard ? .5 : 0); }
  else if (t === 'mantle') Snd.puff(500, .13, .22, 1.5); else if (t === 'slip') Snd.puff(1100, .16, .3, 1); else if (t === 'exhaust') { Snd.puff(260, .2, .3, 1); told('spent', 'Your grip gave out.'); } else if (t === 'tap') Snd.puff(1700, .09, .04, 4); else if (t === 'splash') Snd.puff(500, .4, .7, .5); else if (t === 'stroke') Snd.puff(700, .12, .3, 1); else if (t === 'kick' || t === 'wallJump' || t === 'wallrunStart') Snd.puff(300, .16, .1, 2);
}
const taught = new Set(); function told(k, t) { if (taught.has(k)) return; taught.add(k); caption(t, 7); }
/** Says, once, how to go down, when they first stand at the top of something. */
function hintEdge() { if (taught.has('edge') || !limb.onGround || !onRock()) return; const x = me.x - sin(me.yaw) * .9, z = me.z - cos(me.yaw) * .9; if (groundH(x, z) < me.y - 2.2 && !ground.query(x - .2, me.y - 2.2, z - .2, x + .2, me.y + .2, z + .2, []).length) told('edge', touch ? 'A long way down. Crouch at the edge, then touch it, to lower yourself over.' : 'A long way down. Hold C at the edge and click to take hold of it, then S to climb down.'); }

/* ---- The end of a long fall ---- */
async function fallen() {
  dying = 1; const cause = limb.deathCause; Snd.puff(90, .6, .5, .7); quake = 1; await wait(500); fade(true, '#0a0807', 1.6); await wait(1900);
  const lost = job; job = null; jobT = 0; day += .22; await travel(rest.x, rest.z, null, true); dying = 0; labels();
  caption(`${cause === 'fall' ? 'That was a long way to fall.' : 'That was the end of that.'} You are back at ${rest.name || 'where you began'}${lost ? `, and ${lost.what} is not` : ''}.`, 8);
}

/* ---- Looking ---- */
let gaze = null, gazeT = 0, hot = null, capT = 0; const dir = new Vector3();
let capAt = 0; function caption(t, s = 4) { capText = t; capT = time + s; capAt = time; } let capText = '', shown = '', nameT = 0;
function title(t) { $('place').textContent = t; $('place').classList.add('on'); nameT = time + 4.5; }
/** The nearest named thing to the middle of the view, if no hill is in the way. */
function farSight(ex, ey, ez) {
  let g = null, gs = .07; const far = [...sites.values()]; for (const b of beasts) far.push(Object.assign(b.r0 ||= {}, { b, name: b.f.name, x: b.x, z: b.z, y: b.y + b.H - 2.5, r: 0, life: 1, big: b.k, reach: 55 + b.k * 45 })); if (person && !person.dead) far.push(Object.assign(person.r0 ||= {}, { say: person.name, name: person.name, x: person.x, z: person.z, y: person.y - 1.2, r: 1, life: 1, big: 1, reach: 90 })); for (const b of boulders) far.push(Object.assign(b.r0 ||= {}, { name: b.name, hint: b.hint, x: b.x, z: b.z, y: b.y - 2.5, r: 0, reach: 150, big: 1.5, life: 0, small: 1 })); for (const f of fires) far.push(Object.assign(f.r0 ||= {}, { name: f.name, hint: f.hint, x: f.x, z: f.z, y: f.y + 25, r: 0, reach: 1500, wide: 24 })); for (const f of dead) far.push(Object.assign(f.r0 ||= {}, { name: f.name, hint: f.hint, x: f.x, z: f.z, y: f.y - 2.5, r: 0, reach: 600, wide: 12 }));
  for (const s of far) { if (!s.name || s.wait) continue; const dx = s.x - ex, dz = s.z - ez, d = hypot(dx, dz); if (d < (s.r || 0) * .8 || d > (s.reach || (s.kind === 'Landmark' || s.kind === 'Town' ? 1700 : 800))) continue; const hgt = s.y + (s.kind === 'Landmark' ? min((s.tall || 24) * .5, 18) : 2.5), dy = hgt - ey, D = hypot(d, dy), off = Math.acos(clamp((dx * dir.x + dy * dir.y + dz * dir.z) / D, -1, 1)) - min(.3, (s.wide || (s.kind === 'Town' ? 40 : s.kind === 'Landmark' ? 14 : s.big ? .5 + s.big * .55 : 6)) / D); if (off < gs && off + d * .00004 < gs) { let ok = true; for (let i = 1; i < 14 && ok; i++) { const k = i / 14; if ((farH)(ex + dx * k, ez + dz * k) > ey + dy * k + 1.5) ok = false; } if (ok) { gs = off + d * .00004; g = s; } } }
  return g;
}
function look() {
  const ex = me.x, ey = me.y + me.eye * me.size, ez = me.z; let best = null, bs = .2;
  const hots = []; for (const s of sites.values()) if (s.hots && hypot(s.x - ex, s.z - ez) < 110) for (const h of s.hots) if (!h.off) hots.push(h); for (const t of temp) if (t.hot) hots.push(t.hot); for (const b of boulders) if (b.hot && !b.hot.off) hots.push(b.hot);
  for (const h of hots) { const dx = h.x - ex, dy = h.y - ey, dz = h.z - ez, d = hypot(dx, dy, dz); if (d > h.r * max(1, me.size * .6) + .4) continue; const off = Math.acos(clamp((dx * dir.x + dy * dir.y + dz * dir.z) / d, -1, 1)), sc = off - min(.5, .55 / d); if (sc < bs) { bs = sc; best = h; } }
  if (best !== hot) { hot = best; if (hot && playing) Snd.puff(1500, .012, .05, 4); }
  let t = '', a = ''; const E = touch ? 'Touch: ' : 'E  ';
  if (hot) { const s = hot.site;
    if (hot.act === 'take') { const g = GIFT[hot.d]; if (has(hot.d)) t = 'You have one.'; else { t = cap(g[0]) + '.'; a = E + (full() && bag.items.length ? `Swap for the ${GIFT[inHand()][1].toLowerCase()}` : 'Take'); } } else if (hot.act === 'wear') { const n = gain(hot.d); t = cap(WEAR[hot.d][0]) + (n > 0 ? `, +${n}` : ''); if (n > 0) a = E + 'Put it on'; }
    else if (hot.act === 'read') { if (hot.label && !hot.open) a = E + hot.label; else t = hot.d; } 
    else if (hot.act === 'errand') { const e = errandOf(hot); if (e && !(s && s.sent)) { t = e.ask; a = E + (job ? 'Swap it for what you are carrying' : hot.label); } } else if (hot.act === 'deliver') { t = hot.temp.name; if (job === hot.job) a = E + hot.label; }
    else if (!(s && s.done && ['dial', 'mirror', 'stone', 'pull', 'dig'].includes(hot.act))) a = E + hot.label; }
  if (!t && !(hot && hot.act !== 'push')) { // long looks at far places
    if ((gazeT -= dt) < 0) { gazeT = .1; const g = farSight(ex, ey, ez); if (g !== gaze?.s) gaze = g && { s: g, t: 0 }; }
    if (gaze) gaze.t += dt; if (gaze && gaze.t > .7) { const d = pacesTo(gaze.s.x, gaze.s.z); t = gaze.s.b ? doing(gaze.s.b) : gaze.s.life ? gaze.s.say : cap(gaze.s.name) + (d > 60 ? `, ${d} paces off.` : '.'); if (gaze.t > 2.6 && gaze.s.hint) t += ' ' + gaze.s.hint; } } else gaze = null;
  if (capT > time && !(t && hot && time > capAt + 1.6)) t = capText; if (t !== shown) { shown = t; if (t) $('text').textContent = t; $('text').classList.toggle('on', !!t); } if ($('act').textContent !== a) $('act').textContent = a; $('dot').classList.toggle('near', !!a); if (nameT && nameT < time) { nameT = 0; $('place').classList.remove('on'); }
}

function act() {
  if (bird) { bird.t = 99; return; } const h = hot; if (!h) return; const s = h.site, n = s?.named;
  switch (h.act) {
    case 'take': if (!has(h.d)) take(h); break;
    case 'wear': wear(h); break;
    case 'rest': { restAt(me.x, me.z, s.name); me.sit = .01; Snd.puff(300, .1, .8, 1); caption('You will come back to here.', 4); break; }
    case 'dial': turnDial(s, h.d); break;
    case 'mirror': turnMirror(s, h.d); break;
    case 'stone': turnStone(s, h.d); break;
    case 'pull': pull(s); break;
    case 'read': if (h.label) { h.open = true; Snd.puff(2000, .06, .12, 2); } break;
    case 'errand': { const e = errandOf(h); if (!e || s?.sent) break; if (!job && full()) { caption(room() === 1 ? 'You have one pair of hands, and something in them. A belt or a bag would help.' : 'There is no room for it.', 5); break; } job = { ...e, from: s?.key }; jobT = 0; Snd.note(4, .15, 0, 0); Snd.note(8, .12, 0, 0, .12); labels(); if (s) { s.sent = true; n.parcel.forEach(m => { m.visible = false; }); } else { const o = temp.filter(t => t.hot?.act === 'errand'); o.forEach(tempKill); } break; }
    case 'deliver': if (job === h.job) deliver(h); break;
    case 'push': { const b = h.b, a = atan2(b.x - me.x, b.z - me.z); b.go = true; b.t = 0; b.vx = sin(a) * 1.7; b.vz = cos(a) * 1.7; Snd.puff(120, .3, .5, 1); break; }
    case 'gate': turnGate(s, h.d); break;
    case 'talk': { h.line = ((h.line ?? -1) + 1) % h.d.length; caption(h.d[h.line], 9); h.label = 'Go on'; for (let i = 0; i < 5; i++) Snd.note(-3 + floor(random() * 4), .05, 0, 3, i * .11); break; }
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
    if (!s.tidied) { s.tidied = true; for (const h of [...s.hots]) if (['take', 'wear'].includes(h.act) && opened.has(mark(h))) gone(h); }
    n.gift?.forEach((m, i) => { m.rotation.y += dt * .7; m.position.y = m.userData.p.p[1] + sin(time * 1.5 + i) * .05; });
    n.flame?.forEach(m => { m.scale.set(1 + .12 * sin(time * 11), 1 + .16 * sin(time * 9.1), 1 + .12 * cos(time * 13)); m.rotation.y = time * 2; }); if (s.smoke) s.smoke.tick(14, 2.6, .3, .1); if (n.traveller) { n.traveller[0].rotation.z = sin(time * .8) * .02; if (d < 12 && random() < dt * 5) Snd.puff(1200 + random() * 2500, .03, .03, 6); }
    for (const q of s.people) { const x = s.x + q.m.position.x, z = s.z + q.m.position.z, e = hypot(me.x - x, me.z - z), to = e < 6 ? atan2(me.x - x, me.z - z) : q.ry + sin(time * .13 + q.ry * 9) * .7; q.m.rotation.y += angTo(q.m.rotation.y, to) * min(1, dt * 2.5); q.m.rotation.z = sin(time * .9 + q.ry * 5) * .015; }
    if (s.works) waterworks(s, n); if (s.lock) lockLook(s, n); if (s.light) lightLook(s, n); if (s.words) wordsLook(s, n);
    if (n.door) { s.fall = mix(s.fall || 0, s.done ? 1 : 0, 1 - exp(-dt * .9)); const m = n.door[0]; m.position.y = .12 - s.fall * 2.35; m.position.x = m.userData.p.p[0] + (s.fall > .02 && s.fall < .95 ? sin(time * 60) * .006 : 0); m.visible = s.fall < .985; }
  }
  Snd.hum(near, pan);
}

/* ---- Going somewhere else entirely ---- */
let travelling = false; const wait = ms => new Promise(r => setTimeout(r, ms));
const fade = (on, colour, secs = .45) => { const f = $('fade').style; f.transition = `opacity ${secs}s`; if (colour) f.background = colour; f.opacity = on ? 1 : 0; };
/** To somewhere pleasant near a spot; or, coming back from a fall, to that very spot. */
async function travel(x, z, say, back) {
  if (travelling) return; travelling = true; if (!back) fade(true, '#' + U.uSkyH.value.clone().convertLinearToSRGB().getHexString()); if (!back) Snd.puff(300, .25, 1.2, 1, 2400); const [q] = await Promise.all([Gen.ask('landing', x, z, back ? 0 : 60), wait(480)]); ({ x, z } = q);
  epoch++; for (const s of sites.values()) if (s.grp) killSite(s); sites.clear(); for (const n of nodes.values()) fell(n); nodes.clear(); want = []; trunks = []; trunkDue = true; temp.forEach(tempKill); temp.length = 0; stalks = []; beasts.forEach(b => drop(b.g)); beasts.length = 0; herds.length = 0; boulders.forEach(b => drop(b.m)); boulders.length = 0; roost.length = 0; dead.length = 0; fires.length = 0; if (job) job.met = false; person = null; flocks.forEach(q => q.kill()); flocks = []; patchAt = null;
  hc.clear(); me.ride = null; me.sit = 0; place(x, q.y + .1, z); rebase(x, z); surveyT = siteT = 0; readMood(true); hereT = 0; herdT = 2; await ready(); settle(true); fade(false); travelling = false; if (!back) Snd.chord(-3); if (say) caption(say, 5);
}

const ready = async () => { const near = () => { const a = floor(me.x / CH - .5), b = floor(me.z / CH - .5); for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) if (!nodes.get(nid(0, a + i, b + j))?.g) return false; const s = side(LEVELS - 1); return patchAt && nodes.get(nid(LEVELS - 1, floor(me.x / s), floor(me.z / s)))?.g && nodes.get(nid(3, floor(me.x / side(3)), floor((me.z) / side(3))))?.g; }; for (let i = 0; i < 700 && !near(); i++) { stream(true); patch(); siteT = 0; siteStream(); await wait(25); } survey(); };

/* ---- Frame ---- */
let time = 0, dt = 0, playing = false, last = 0, slow = 0, frames = 0, sowT = 0, saveT = 5;
const IDLE = { forward: 0, right: 0, run: false, jump: false, crouch: false, pressed: { jump: false, crouch: false, letGo: false, hands: [false, false] } };
function tick(d) {
  dt = d; time += dt; U.uTime.value = time % 3600;
  if (playing && !bird && !travelling) stride(); else if (!travelling) body.advance(IDLE, dt, cam.aspect, true); settle(); lampLight(); if (abs(me.x - org.x) > 1500 || abs(me.z - org.z) > 1500) rebase(me.x, me.z, true);
  stream(); patch(); siteStream(); gatherTrunks(); U.uMe.value.set(me.x - org.x, me.y, me.z - org.z); readMood(); cam.getWorldDirection(dir); light_(); weather(); if (playing) { animals(); stones(); errands(); } birds();
  for (const t of temp) if (!t.dead) { t.t += dt; if (t.t > t.life) tempKill(t); else t.tick(t); } for (let i = temp.length; i--;) if (temp[i].dead) temp.splice(i, 1);
  if (waveNow) { waveNow.t += dt; const w = waveNow; U.uRing.value.set(w.x - org.x, w.z - org.z, w.t * 30, w.s * 2 * max(0, 1 - w.t / 3)); if (w.t > 3) { waveNow = null; U.uRing.value.w = 0; } }
  quake = max(0, quake - dt * 1.2); me.low = mix(me.low || 0, me.sit ? .75 : 0, 1 - exp(-dt * 5)); if (me.sit) me.sit = min(1, me.sit + dt * .8);
  const st = calm ? 0 : 1, C = body.view.camera; let cx = C.position.x - org.x, cy = C.position.y - me.low, czz = C.position.z - org.z, yaw = C.rotation.y;
  if (bird) { const b = bird; b.t += dt; b.yaw = me.yaw; const gh = max(farH(b.x, b.z), waterH(b.x, b.z)); b.y = mix(b.y, max(gh + 26, me.y + 16), dt * .9); b.x += -sin(b.yaw) * 30 * dt; b.z += -cos(b.yaw) * 30 * dt; shift(b.m, b.x, b.z); b.m.position.y = b.y; b.m.rotation.y = b.yaw + PI; const k = b.t > 13 ? smooth(14.2, 13, b.t) : smooth(0, 1.6, b.t); cx = mix(cx, b.x - org.x + sin(b.yaw) * 3.4, k); czz = mix(czz, b.z - org.z + cos(b.yaw) * 3.4, k); cy = mix(cy, b.y + 1.1, k); if (b.t > 14.2 && b.t < 90 || b.t > 100.2) { drop(b.m); bird = null; } else if (b.t >= 99 && b.t < 99.2 && !b.back) { b.back = 1; b.t = 13; } }
  cam.position.set(cx, cy, czz); cam.rotation.set(C.rotation.x + quake * st * sin(time * 47) * .008, yaw, C.rotation.z + quake * st * sin(time * 39) * .008); body.body.visible = playing && me.low < .2;
  Film.uC.under.value = (() => { const q = waterH(cx + org.x, czz + org.z); return q > cy ? 1 : 0; })(); if (held) { held.visible = !bird && limb.mode === 'loco'; if (pulse && inHand() === 5) held.rotation.z += dt * 4; } grips();
  for (const o of skins) o.layers.mask = o.material === body.figure.body.hiddenMat ? 6 : SEEN | 6; // what their own eyes do not see of them still throws a shadow
  cam.updateMatrixWorld(); if (playing) { places(); look(); }
  if (playing && !dying && !travelling && limb.mode !== 'dead' && (saveT -= dt) < 0) { saveT = 4; save(); }
}
function frame(now) { requestAnimationFrame(frame); const raw = (now - last) / 1000; last = now; if (document.hidden || !moodNow) return; tick(min(.05, max(.001, raw))); if (!rehearsed) { rehearsed = true; rehearse(); } draw();
  if (playing && raw < .5) { frames++; slow += raw; if (frames === 90) { const f = slow / 90; frames = 0; slow = 0; if (f > .027) lower(); } } }
const skins = []; // every piece of the climber
/** Draws one of everything, out of sight, before anyone can walk: the first time a material is drawn its shader must be compiled, and that takes far longer than a frame. */
function rehearse() {
  const g = new THREE.Group(), box = new THREE.BoxGeometry(.01, .01, .01), n = box.attributes.position.count, add = (m, s = box) => { const o = m.isMaterial ? new THREE.Mesh(s, m) : m; o.frustumCulled = false; o.castShadow = o.receiveShadow = true; g.add(o); return o; };
  box.setAttribute('color3', new THREE.BufferAttribute(new Float32Array(n * 3), 3)); box.setAttribute('glow', new THREE.BufferAttribute(new Float32Array(n), 1)); box.setAttribute('aC', new THREE.BufferAttribute(new Float32Array(n * 4), 4)); box.setAttribute('aD', new THREE.BufferAttribute(new Float32Array(n * 3), 3));
  [M.thing, M.wall, waterMat, beamStuff, beamMat(0, 0), new THREE.MeshBasicMaterial({ transparent: true, side: 2 })].forEach(m => add(m)); add(new THREE.InstancedMesh(box, M.bird, 1)); add(new THREE.InstancedMesh(box, M.hide, 1)); add(new THREE.InstancedMesh(box, M.leaf, 1)).customDepthMaterial = M.leafShadow; add(plume(1, .01, 0)).tick(.01, 0, .02);
  add(blockMesh({ a: new Float32Array(12), lo: [0, 0, 0], hi: [0, 0, 0], all: 1 }).mesh); g.position.copy(cam.position); g.position.y -= 2; scene.add(g);
  const shown = [body.body, ...skins, ...gripMarks].map(o => [o, o.visible, o.layers.mask]); shown.forEach(([o]) => { o.visible = true; o.layers.mask |= SEEN; }); lamps.forEach(l => { l.shadow.needsUpdate = true; }); Air.o.children.forEach(o => { o.visible = true; }); draw();
  shown.forEach(([o, v, m]) => { o.visible = v; o.layers.mask = m; }); g.removeFromParent(); g.traverse(o => { o.geometry?.dispose(); if (o.isInstancedMesh) o.dispose(); });
}
let rehearsed = false;
function draw() { R.info.reset(); Film.draw(R, scene, cam); }
/** Where a free hand would take hold, and how long the hands have left. */
const gripMarks = [0, 1].map(() => { const m = new THREE.Mesh(new THREE.BoxGeometry(.09, .012, .012), new THREE.MeshBasicMaterial({ color: new Color(3, 1.9, .5), transparent: true, opacity: .8, depthTest: false })); m.renderOrder = 9; m.visible = false; put(m, 0, 0, 0); return m; }); let gripT = 0;
function grips() {
  if ((gripT -= dt) < 0) { gripT = .08; const h = playing && !bird && !travelling ? body.holds() : []; gripMarks.forEach((m, i) => { const q = h.find(o => o.hand === i); m.visible = !!q; if (q) { shift(m, q.x + q.nx * .02, q.z + q.nz * .02); m.position.y = q.y + .015; m.rotation.y = abs(q.nx) > .5 ? PI / 2 : 0; m.material.opacity = limb.mode === 'hang' ? .85 : .45; } }); }
  const k = limb.stamina, e = $('grip'); e.style.opacity = limb.mode === 'hang' || k < .98 ? 1 : 0; e.firstChild.style.transform = `scaleX(${k})`; e.classList.toggle('low', k < .25);
}
let level = 0; function lower() { level++; if (level === 1) { ratio = min(ratio, 1); size(); } else if (level === 2) { Film.quality = 1; grass.forEach(g => { g.geometry.instanceCount *= .55; }); lamps[0].shadow.mapSize.set(1024, 1024); lamps.forEach((l, i) => { if (i === 0) { l.shadow.map?.dispose(); l.shadow.map = null; } }); } else if (level === 3) { ratio = .75; Film.quality = 0; size(); } else if (level === 4) { ratio = .6; size(); grass[2].visible = false; grass[1].geometry.instanceCount *= .5; } }


/** Close-up materials are computed by the generator once, at the start. */
async function darkroom() {
  const N = 512, L = 8, a = new Uint8Array(N * N * 4 * L); let n = 0; await Promise.all(Array.from({ length: L }, (_, i) => Gen.ask('texture', i).then(r => { a.set(r.px, i * N * N * 4); $('go').textContent = `Laying the ground, ${Math.round(++n / L * 100)}%`; })));
  const t = new THREE.DataArrayTexture(a, N, N, L); t.format = THREE.RGBAFormat; t.wrapS = t.wrapT = THREE.RepeatWrapping; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.generateMipmaps = true; t.anisotropy = min(8, R.capabilities.getMaxAnisotropy()); t.needsUpdate = true; U.uTex.value = t; sheets.open(); $('go').textContent = 'Growing the hills…';
}

/* ---- Hands on the controls ---- */
let locked = false, drag = null, dragged = 0; const turnBy = (x, y, k) => { me.yaw -= x * k; me.pitch = clamp(me.pitch - y * k, -1.5, 1.5); };
const lock = () => { if (touch) return; try { cv.requestPointerLock()?.catch?.(() => {}); } catch { /* drag to look instead */ } };
document.addEventListener('pointerlockchange', () => { locked = document.pointerLockElement === cv; });
addEventListener('mousemove', e => { if (playing && locked) turnBy(e.movementX, e.movementY, .0021); });
/** Sends a hand to what is marked; if only the other can get there, sends that one. */
const reachOut = i => { const { hands } = limb, finds = h => h.state === 'free' && limb.findGrip(h, true, true); if (limb.mode !== 'hang' && hands[i].state === 'free' && !finds(hands[i]) && finds(hands[1 - i])) i = 1 - i; const h = hands[i]; if (hot && $('act').textContent && h.state === 'free' && limb.mode !== 'hang' && !finds(h)) act(); else press.hands[i] = true; }, reachAny = () => { const [a, b] = limb.hands; reachOut(b.state === 'free' ? 1 : a.state === 'free' ? 0 : (a.hold?.y ?? 0) < (b.hold?.y ?? 0) ? 0 : 1); }, sit = () => { me.sit = me.sit ? 0 : .01; if (me.sit) caption('You sit. The day gets on with it.', 3); };
addEventListener('keydown', e => { if (!playing || e.metaKey || e.altKey || e.ctrlKey) return; if (['Space', 'ArrowUp', 'ArrowDown'].includes(e.code)) e.preventDefault(); if (e.repeat) return; key[e.code] = true; if (e.code === 'Space') press.jump = true; if (e.code === 'KeyC') press.crouch = true; if (e.code === 'KeyX') press.letGo = true; if (e.code === 'KeyV') body.view.toggle(); if (e.code === 'KeyE') act(); if (e.code === 'KeyQ') useHand(true); if (e.code === 'KeyR') nextItem(); if (e.code === 'KeyZ') sit(); if (e.code === 'KeyM') caption(Snd.mute() ? 'Quiet.' : 'Sound on.', 2); });
addEventListener('keyup', e => { key[e.code] = false; if (e.code === 'KeyQ') useHand(false); }); addEventListener('wheel', e => { if (playing && Math.abs(e.deltaY) > 20) body.view.zoomBy(Math.sign(e.deltaY)); }, { passive: true }); addEventListener('blur', () => { for (const k in key) key[k] = false; pulse = false; });
const fingers = new Map();
cv.addEventListener('pointerdown', e => { if (!playing) return; if (e.pointerType === 'mouse') { if (locked) reachOut(handOf(e)); else { lock(); drag = [e.clientX, e.clientY]; dragged = 0; } return; } cv.setPointerCapture(e.pointerId); const L = e.clientX < innerWidth * .45 && ![...fingers.values()].some(f => f.L); fingers.set(e.pointerId, { L, x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, t: time }); if (L) Object.assign($('stick').style, { display: 'block', left: e.clientX + 'px', top: e.clientY + 'px' }); });
addEventListener('pointermove', e => { if (drag && !locked && e.pointerType === 'mouse') { turnBy(e.clientX - drag[0], e.clientY - drag[1], -.004); dragged += abs(e.clientX - drag[0]) + abs(e.clientY - drag[1]); drag = [e.clientX, e.clientY]; } const f = fingers.get(e.pointerId); if (!f) return; if (f.L) { const dx = e.clientX - f.sx, dy = e.clientY - f.sy, l = max(48, hypot(dx, dy)); stick.x = dx / l; stick.y = dy / l; $('stick').firstChild.style.transform = `translate(${stick.x * 44}px,${stick.y * 44}px)`; } else { turnBy(e.clientX - f.x, e.clientY - f.y, .0055); f.x = e.clientX; f.y = e.clientY; } });
const handOf = e => e.button === 2 ? 1 : 0;
addEventListener('pointermove', e => { if (playing && locked && e.pointerType === 'mouse' && (e.button === 0 && e.buttons & 1 || e.button === 2 && e.buttons & 2)) reachOut(handOf(e)); }); // a second button, while the first is down, comes as a move
const lift = e => { if (drag && e.pointerType === 'mouse') { if (dragged < 5 && (!locked || limb.hands[handOf(e)].state === 'free')) reachOut(handOf(e)); drag = null; } const f = fingers.get(e.pointerId); if (!f) return; fingers.delete(e.pointerId); if (f.L) { stick.x = stick.y = 0; $('stick').style.display = 'none'; } else if (hypot(e.clientX - f.sx, e.clientY - f.sy) < 9 && time - f.t < .3) reachAny(); }; addEventListener('pointerup', lift); addEventListener('pointercancel', lift);
const pad = (id, d, u) => { const b = $(id); b.addEventListener('pointerdown', e => { e.preventDefault(); d(); }); for (const k of ['pointerup', 'pointercancel', 'pointerleave']) b.addEventListener(k, () => u?.()); }; pad('pj', () => { key.Space = true; press.jump = true; }, () => { key.Space = false; }); pad('pe', act); pad('pd', () => { key.crouch = !key.crouch; press.crouch = key.crouch; }); pad('pc', sit); pad('pq', () => useHand(true), () => useHand(false)); pad('pr', nextItem);
addEventListener('contextmenu', e => { if (playing) e.preventDefault(); });

window.walk = { me, sites, tick, draw, travel, place, rehearse, bag, body, limb, ground, settle, press, key, act, take, show, labels, rest, turnDial, turnMirror, pull, U, W, R, Film, scene, cam, nodes, beasts, herds, boulders, fires, temp, flocks: () => flocks, roost, dead, lightning, fire, alarm, kill, doing, solve, caption, get day() { return day; }, set day(v) { day = v; }, get hot() { return hot; }, get mood() { return moodNow; }, get job() { return job; }, get person() { return person; }, set mute(v) { Snd.mute(); }, stream, want: () => want.length, away: () => travelling || !!dying };