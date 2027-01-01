// What you carry, and wear; what each of the Makers' tools does in the hand; and errands.

/* ---- Things made elsewhere, as shapes: the last few of each are remembered ---- */
const bred = keep(30, async (kind, seed, i, j) => (await Gen.ask('creature', kind, seed, i, j)).parts.map(p => p && madeGeom(p))), creature = (kind, seed) => bred(kind, seed, ...moodNow.id.split(',').map(Number));
const somebody = keep(60, async (i, j, seed) => madeGeom((await Gen.ask('person', i, j, seed)).mesh));
/** The Makers' tools, by number, and after the last of them a parcel. */
const { TOOLS, WRAPS, SPECIMENS } = SHARED; const [FEATHER, FLOATS, GREAVES, COIL, VINE, SLOW, BELL, GLIDER] = TOOLS.keys(), WRAPPED = TOOLS.length;
/** A tool or a parcel, as `look` has it: the number of the specimen, and a cell whose people made it. What was found in a place is numbered by that place. */
const giftShape = keep(40, async (id, form, i, j) => madeGeom((await Gen.ask('gift', id, form, i, j)).mesh)), giftMesh = async (id, look) => new THREE.Mesh(await giftShape(id, ...look), M.thing);
const lookOf = h => h.look || (h.site ? [h.site.seed % SPECIMENS, h.site.i, h.site.j] : newLook()), newLook = () => [floor(random() * SPECIMENS), round(me.x / CELL), round(me.z / CELL)];
/** A parcel is numbered by its errand, and that number says what it is wrapped as. */
const parcelOf = h => [((h.sd ?? h.site.seed) + (h.turn || 0)) % SPECIMENS, h.i ?? h.site.i, h.j ?? h.site.j], wrapOf = look => WRAPS[look[0] % WRAPS.length];

/* ---- What you carry. One thing, in your hand, until you find something to put the rest in. ---- */
/** What can be worn: its name, how much more it holds, and where it goes. In the order of `carrier` in sites.rs. */
const WEAR = [['belt', 1, 'waist'], ['tool belt', 2, 'waist'], ['satchel', 2, 'shoulder'], ['pack', 4, 'back']];
const bag = { items: [], /** which specimen of each tool */ looks: {}, at: 0, worn: { waist: null, shoulder: null, back: null } }, room = () => 1 + Object.values(bag.worn).reduce((n, k) => n + (k === null ? 0 : WEAR[k][1]), 0), full = () => bag.items.length + (job ? 1 : 0) >= room();
const has = id => bag.items.includes(id), inHand = () => bag.items[bag.at] ?? null; let held = null, heldId = null, cool = 0, pulse = false;
async function show() { const id = inHand(); pips(); if (id === heldId) return; heldId = id; held?.removeFromParent(); held = null; if (id === null) return; const m = await giftMesh(id, bag.looks[id] ||= newLook()); if (heldId !== id) return; m.castShadow = true; body.figure.hands.hands[1].hand.add(inGrip(m)); held = m; }
/** How a tool sits in the right hand, and how a parcel hangs from the left. */
const inGrip = m => { m.scale.setScalar(.2); m.position.set(0, -.045, -.1); m.rotation.set(-1.2, 0, 0); return m; }, underArm = m => { m.scale.setScalar(.7); m.position.set(0, -.2, 0); m.rotation.set(0, 0, 0); return m; };
/** Which triangles of each piece of the climber's clothes are straps, by what must be found before they show. The rest is the clothes themselves. */
const STRAPS = { shell: [['bag', 20340, 23688], ['bag', 24012, 27360], ['bag', 27684, 32040]], harness: [['waist', 6324, Infinity]] };
const WHOLE = { pack: 'back', rack: 'bag', sash: 'waist' };
/** The climber wears what you have found, and nothing you have not. */
const wearing = () => strapOn(body.figure.climbers.active?.meshes || [], bag.worn);
function strapOn(meshes, { waist, shoulder, back }) {
  const has = { waist: waist !== null, back: back !== null, bag: back !== null || shoulder !== null };
  for (const m of meshes) {
    const part = m.name.split('/')[1], straps = STRAPS[part]; if (WHOLE[part]) m.visible = has[WHOLE[part]]; if (!straps) continue;
    const g = m.geometry, all = g.userData.all ||= g.index.array.slice(); g.setIndex(new THREE.BufferAttribute(all.filter((_, i) => straps.every(([need, a, b]) => has[need] || i < a || i >= b)), 1));
  }
}
/** A small square for each thing you have room for: filled, the one in hand, a parcel. */
function pips() {
  const id = inHand(), n = bag.items.length; $('pips').innerHTML = Array.from({ length: room() }, (_, i) => `<i class="${i < n ? i === bag.at ? 'hand' : 'full' : job && i === n ? 'parcel' : ''}"></i>`).join('');
  $('pq').hidden = !(id in USE); $('pr').hidden = n < 2; wearing(); carryParcel();
}
/** No room, or no answer. */
const refuse = () => { Snd.no(); $('pips').animate([0, 4, -4, 3, 0].map(x => ({ transform: `translateX(${x}px)` })), 260); };
let parcel = null;
/** The parcel hangs from the left hand, which is out of sight when you look out of your own eyes; so there it is carried lower left in the view. */
async function carryParcel() {
  if (parcel && parcel.userData.look !== job?.look) { parcel.removeFromParent(); parcel = null; } if (!job || parcel) return; job.look ||= newLook();
  const m = parcel = new THREE.Mesh(new THREE.BufferGeometry(), M.thing), look = m.userData.look = job.look, { geometry } = await giftMesh(WRAPPED, look); m.geometry = geometry; m.castShadow = true;
}
function holdParcel() {
  if (!parcel) return; const own = body.view.isFirstPerson, to = own ? cam : body.figure.hands.hands[0].hand; if (parcel.parent !== to) { to.add(parcel); if (own) { parcel.scale.setScalar(.36); parcel.position.set(-.44, -.4, -.72); parcel.rotation.set(.12, .5, 0); } else underArm(parcel); }
  parcel.visible = !bird && playing && !dying && (limb.mode === 'loco' || !own); if (limb.mode === 'loco') limb.hands[0].raised = false; // it has the parcel
  if (own) parcel.position.y = -.4 + sin(time * 7) * .006 * min(1, hypot(me.vx, me.vz));
}
/** Leaves a tool lying, for whoever comes by. */
function layDown(...thing) { const [id, x, y, z, look = newLook()] = thing, tag = floor(random() * 1e15).toString(36); layForAll(tag, [id, x, y, z, look]); return lie(tag, id, x, y, z, look); }
async function lie(tag, id, x, y, z, look) { const m = await here(giftMesh(id, look)); if (hasCompany && (!laid.has(tag) || lyingAs(tag))) return; const h = { act: 'take', d: id, look, tag, r: 3.4, x, y: y + .9, z }, t = tempAdd(m, x, y + .9, z, 900, () => { m.rotation.y += dt * .8; m.position.y = y + .9 + sin(time * 1.6) * .08; }); t.what = [TOOLS[id]]; t.hot = h; h.temp = t; return t; }
/** Something they do not have yet, if there is anything. */
const reward = (x, y, z, seed) => { const free = [...TOOLS.keys()].filter(i => !has(i)); if (free.length) layDown(free[abs(seed) % free.length], x, y, z); };
const setDown = () => { const id = bag.items.splice(bag.at, 1)[0]; bag.at = max(0, min(bag.at, bag.items.length - 1)); layDown(id, me.x + sin(me.yaw) * .5, me.y - .1, me.z + cos(me.yaw) * .5, bag.looks[id]); };
function take(h) {
  if (full()) { if (!bag.items.length) { refuse(); return; } setDown(); }
  bag.items.push(h.d); bag.looks[h.d] = lookOf(h); bag.at = bag.items.length - 1; if (heldId === h.d) heldId = null; Snd.note(5, .2, .4, 1); Snd.note(9, .16, .4, 1, .1); if (h.temp) { tempKill(h.temp); takeForAll(h.tag); } else gone(h); show();
}
const mark = h => h.site.key + h.act + h.p.map(v => v.toFixed(1)), gone = h => { const s = h.site; openForAll(mark(h)); s.hots = s.hots.filter(q => q !== h); const m = nearestPart(s, h.act === 'wear' ? 'carrier' : 'gift', h.p); if (m) { m.visible = false; m.userData.gone = true; } };
const nearestPart = (s, n, p) => (s.named[n] || []).reduce((a, m) => { const d = hypot(m.position.x - p[0], m.position.z - p[2], m.position.y - p[1]); return d < 1 && (!a || d < a.d) ? { m, d } : a; }, null)?.m;
const gain = d => { const [, more, where] = WEAR[d], old = bag.worn[where]; return more - (old === null ? 0 : WEAR[old][1]); };
function wear(h) { if (gain(h.d) <= 0) return; bag.worn[WEAR[h.d][2]] = h.d; gone(h); Snd.puff(700, .2, .3, 2); pips(); }
function nextItem() { if (bag.items.length < 2) return; bag.at = (bag.at + 1) % bag.items.length; Snd.puff(900, .1, .1, 2); show(); }
/** The tools that are used, and not only had: how long each then rests, and what it does. It may say it could not. */
const USE = { [COIL]: [.4, bound], [VINE]: [2.2, stalk], [SLOW]: [0], [BELL]: [5, toll], [GLIDER]: [1, () => (bird || limb.onGround) && fly()] };
function useHand(down) { pulse = down; const id = inHand(); if (!down || cool > time || !(id in USE)) return; const [rest, f] = USE[id]; cool = f?.() === false ? 0 : time + rest; }
/** The coil. */
function bound() { if (limb.mode !== 'loco' || !limb.onGround && !me.ride) return false; limb.vel.y = 17.5; limb.vel.x += -sin(me.yaw) * 9; limb.vel.z += -cos(me.yaw) * 9; limb.onGround = limb.jumping = false; me.ride = null; me.sit = 0; Snd.puff(300, .2, .4, 1, 1500); Snd.note(7, .1); }
/** The bell: whatever is still shut hereabouts answers, and shows where it is. */
function toll() { Snd.note(9, .26, 0, 1); Snd.note(12, .12, 0, 1, .3); wave(me.x, me.z, .5); let n = 0; for (const s of sites.values()) if (!s.wait) for (const q of s.secrets) { const x = s.x + q.p[0], z = s.z + q.p[2]; if (q.done || n > 8 || hypot(x - me.x, z - me.z) > 420) continue; n++; pillar(x, z, 9); Snd.note(5 + n * 2, .06, clamp((x - me.x) / 100, -1, 1), 1, .5 + n * .22); } if (!n) later(.6, refuse); }
/** A light that stands over a spot for a while. */
function pillar(x, z, life, c = 0xffe6a0) { const g = new THREE.CylinderGeometry(.7, .7, 90, 10, 1, true); g.translate(0, 45, 0); const m = new THREE.Mesh(g, beamMat(c, 0)); tempAdd(m, x, surf(x, z), z, life, t => { m.material.uniforms.o.value = .55 * min(1, t.t * 2) * smooth(life, life - 2, t.t); }); }
let stalks = [];
function stalk() { tell('say', 'vine', me.x, me.y, me.z); me.sit = 0; sprout(me.x, me.y, me.z); }
async function sprout(x, y, z) {
  const [a, b] = await here(creature(7, 1)), g = new THREE.Group(), stem = new THREE.Mesh(a, M.thing), leaf = new THREE.Mesh(b, M.thing); stem.castShadow = leaf.castShadow = true; g.add(stem, leaf);
  const y0 = groundH(x, z) - .5, from = max(y - y0, .6), top = from + 24, sol = { x, z, a: 2.2, y1: y0 + from };
  Snd.puff(180, .25, 2.4, 2, 700); for (let i = 0; i < 9; i++) Snd.note(i, .08, 0, 0, i * .22);
  const t = tempAdd(g, x, y0, z, 240, t => { const k = smooth(0, 2.6, t.t), end = smooth(236, 240, t.t), h = mix(from, top, k) * (1 - end); stem.scale.set(1, h, 1); leaf.position.y = h; leaf.rotation.y = k * 3; sol.y1 = y0 + h; });
  t.sol = sol; t.what = ['vine', 'stem']; stalks.push(t); if (stalks.length > 4) { stalks[0].t = 236; stalks.shift(); } 
}
let bird = null;
async function fly() { if (bird) { bird.t = 99; return; } const m = await giftMesh(GLIDER, bag.looks[GLIDER] ||= newLook()); m.scale.setScalar(1); Snd.puff(700, .1, 1.2, 1, 2000); bird = { x: me.x, y: me.y + 2, z: me.z, yaw: me.yaw, t: 0, m: put(m, me.x, me.y + 2, me.z) }; }
/** A ring of light that runs out over the ground. */
let waveNow = null; function wave(x, z, s) { waveNow = { x, z, t: 0, s }; }
function ripple() { const w = waveNow; if (!w) return; w.t += dt; U.uRing.value.set(w.x - org.x, w.z - org.z, w.t * 30, w.s * 2 * max(0, 1 - w.t / 3)); if (w.t > 3) { waveNow = null; U.uRing.value.w = 0; } }

/* ---- Errands ---- */
let job = null, person = null, aimAt = null; const aiming = every(.5);
/** Places come with their errand worked out. A loose parcel's has to be asked for: it is null until the answer comes. */
function errandOf(h) { if (h.e === undefined) { h.e = null; Gen.ask('errand', h.i ?? h.site.i, h.j ?? h.site.j, h.sd ?? h.site.seed, h.turn || 0).then(r => { h.e = r.errand; }); } return h.e; }
/** Turns an arrow on the screen towards a spot on the map. */
const pointTo = (svg, x, z, big = 1) => { svg.style.transform = `rotate(${atan2(x - me.x, me.z - z) + me.yaw}rad) scale(${big})`; };
/** The parcels of a place are gone. */
const sentOff = s => { s.sent = true; s.named.parcel?.forEach(m => { m.visible = false; }); };
function errands() {
  $('aim').toggleAttribute('hidden', !aimAt); if (aimAt) pointTo($('aim'), ...aimAt);
  if (aiming()) { const s = job && sites.get(job.i + ',' + job.j), x = s && !s.wait ? s.x : job && job.i * CELL, z = s && !s.wait ? s.z : job && job.j * CELL; aimAt = !job || s && !s.wait && hypot(x - me.x, z - me.z) < 45 ? null : [x, z];
    if (job && s && !s.wait && !job.met) { job.met = true; waitHere(s, job); } }
}
async function waitHere(s, j) {
  const g = await here(somebody(s.i, s.j, floor(abs(s.seed) % 1e6))); const m = new THREE.Mesh(g, M.thing); m.castShadow = true; const from = atan2(me.x - s.x, me.z - s.z), a = [.5, -.5, .9, -.9, 1.3, -1.3, 1.8, -1.8, 2.4, 3.1].map(d => from + d).find(a => isClear(s, sin(a) * s.r * .92, cos(a) * s.r * .92, .7)) ?? from, x = s.x + sin(a) * s.r * .92, z = s.z + cos(a) * s.r * .92, y = surf(x, z);
  const t = tempAdd(m, x, y, z, 1e9, t => { m.rotation.y = atan2(me.x - x, me.z - z); m.position.y = y + abs(sin(time * 5)) * .12 * smooth(26, 8, hypot(me.x - x, me.z - z)) * (j.done ? 0 : 1); if (j !== job && hypot(me.x - x, me.z - z) > 160) t.t = 2e9; }); t.end = () => { if (!j.done) j.met = false; if (person === t) person = null; }; t.what = ['person', 'waiting']; person = t; t.hot = { act: 'deliver', r: 3.6, x, y: y + 1.3, z, temp: t, s, job: j };
}
/** Takes on an errand, with its parcel; whatever other parcels were offered beside it are gone. */
function accept(h) {
  if (!job && full()) { refuse(); return; } const { i, j } = errandOf(h), s = h.site; job = { i, j, from: s?.key, look: parcelOf(h) }; aiming.now(); Snd.note(4, .15, 0, 0); Snd.note(8, .12, 0, 0, .12); pips();
  if (s) sentOff(s); else temp.filter(t => t.hot?.act === 'errand').forEach(tempKill);
}
async function deliver(h) {
  const j = h.job, t = h.temp; j.done = true; if (j.from) openForAll(j.from + 'sent'); if (job === j) job = null; aiming.now(); pips(); Snd.chord(1); wave(h.x, h.z, .6); const a = me.yaw; reward(h.x - cos(a) * 3, h.y - 1.3, h.z + sin(a) * 3, h.s.seed);
  t.hot = null; t.what = ['person'];
  for (const turn of [0, 1]) { const what = { i: h.s.i, j: h.s.j, sd: abs(h.s.seed + 77) % 4e9, turn }, look = parcelOf(what), m = await here(giftMesh(WRAPPED, look)), sd = (turn ? 1 : -1), x = h.x + cos(a) * sd * 1.5 - sin(a) * .9, z = h.z - sin(a) * sd * 1.5 - cos(a) * .9, y = surf(x, z); m.castShadow = true; m.rotation.y = random() * 3; const b = tempAdd(m, x, y, z, 900, () => {}); b.what = wrapOf(look); b.hot = { act: 'errand', r: 3, x, y: y + .4, z, ...what, temp: b }; errandOf(b.hot); }
}
onLeaving(() => { stalks = []; person = null; if (job) job.met = false; });
