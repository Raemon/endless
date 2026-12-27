// What a world's walkers have in common besides each other: what is open and what lies about, the time, the wind, and the animals.

/** How far workings have been turned that are not open yet, and what tools lie about, by their tags: only what has been heard of in company. */
const works = new Map(), laid = new Map();
/* ---- Things opened and taken ---- */
const open_ = k => { if (opened.has(k)) return; opened.add(k); works.delete(k); tell('opened', [k]); };
const worked = (k, v) => { if (!live) return; works.set(k, v); tell('work', k, v); };
const secretOf = k => { const s = sites.get(k.split('#')[0]); return s?.grp && s.secrets.find(q => q.key === k); };
/** Near enough to be heard, from 1 to 0. */
const hush = q => smooth(90, 10, hypot(q.s.x + q.p[0] - me.x, q.s.z + q.p[2] - me.z));
onWord('opened', (_, keys) => {
  for (const k of keys) { if (opened.has(k)) continue; opened.add(k); works.delete(k); const q = secretOf(k); if (q) { solve(q, false, hush(q) === 0); continue; } if (k.endsWith('sent')) { const s = sites.get(k.slice(0, -4)); if (s?.grp) { s.sent = true; s.named.parcel?.forEach(m => { m.visible = false; }); } } }
  for (const s of sites.values()) s.tidied = false; // and what has been taken goes at the next look
});
onWord('work', (_, k, v) => { works.set(k, v); const q = secretOf(k); if (q) { follow(q, v); labelling.now(); } });
onWord('lay', (_, tag, thing) => { const [id, x, y, z, look] = thing; if (laid.has(tag) || !(id in TOOLS) || !isLook(look)) return; laid.set(tag, { thing, until: time + 900 }); if (moodNow) lie(tag, id, x, y, z, look); });
onWord('take', (_, tag) => { laid.delete(tag); for (const t of temp) if (t.hot?.tag === tag) tempKill(t); });
const taken = tag => { laid.delete(tag); tell('take', tag); };
/** Going somewhere else clears the stage, but what lies about lies there still. */
const laidAgain = () => { for (const [tag, { thing, until }] of laid) if (until < time) laid.delete(tag); else if (!temp.some(t => t.hot?.tag === tag)) lie(tag, ...thing); };

/* ---- Time: the server's, while there is one. Each says how fast they would have it go, and it goes at the mean of that ---- */
const clock = { day: 0, at: 0, pace: 0, asked: -1, isTold: false };
function passDay(rate) { if (!live) return day + dt * rate; if (abs(rate - clock.asked) > 1e-4) { clock.asked = rate; tell('pace', rate); } return clock.day + (performance.now() - clock.at) / 1000 * clock.pace; }
onWord('day', (now, pace) => { Object.assign(clock, { day: now, at: performance.now(), pace }); });

/* ---- Wind and lightning. The one who has been here longest has the wind; the others' drifts to where it is ---- */
const isEldest = () => { if (live) for (const f of friends.values()) if (!f.away && f.id < myId) return false; return true; }, blowing = every(3), gale = { dx: 0, dz: 0, on: false };
onWord('wind', (_, a, dx, dz) => { if (![a, dx, dz].every(Number.isFinite)) return; W.a = a; if (hypot(dx - W.dx, dz - W.dz) > 3000) { W.dx = dx; W.dz = dz; } gale.dx = dx - W.dx; gale.dz = dz - W.dz; });
function blowTogether() { if (!live || !friends.size) return; if (isEldest()) { if (blowing()) tell('say', 'wind', W.a, W.dx, W.dz); return; } const k = 1 - exp(-dt * .4), x = gale.dx * k, z = gale.dz * k; W.dx += x; W.dz += z; gale.dx -= x; gale.dz -= z; }
onWord('strike', (_, best) => { if (playing && [best?.x, best?.y, best?.z, best?.t, best?.level].every(Number.isFinite) && hypot(best.x - me.x, best.z - me.z) < 1500) strike(best); });
onWord('vine', (_, x, y, z) => { if ([x, y, z].every(Number.isFinite) && hypot(x - me.x, z - me.z) < 800) sprout(x, y, z); });

/* ---- Animals. A herd is minded by whoever came upon it; the others are told four times a second what it is about, and their own copies follow.
   `h.by` is who minds it, and nothing if that is oneself. When they have gone away, the eldest of those near takes it on. ---- */
const herdsOut = every(.25), coming = new Set(), cm = v => round(v * 100) / 100, isNear = (w, h, r = 420) => hypot(w.x - h.x, w.z - h.z) < r;
const tidings = h => ['say', 'herd', h.tag, h.from, h.mode, [cm(h.x), cm(h.z), cm(h.goal.x), cm(h.goal.z), cm(h.fright?.x ?? h.x), cm(h.fright?.z ?? h.z)], h.all.map(b => [cm(b.x), cm(b.z), cm(b.dir % (2 * PI)), cm(b.sp), +!!b.dead])];
function shareHerds() {
  if (!live) { for (const h of herds) if (h.by) takeOn(h); return; } if (!herdsOut()) return; const now = performance.now();
  for (const h of herds) { if (!h.by) { if ([...friends.values()].some(f => f.seen && isNear(f, h, 600))) tell(...tidings(h)); } else if (now - h.heard > 6000 || now - h.heard > 1500 && isNear(me, h) && ![...friends.values()].some(f => f.id < myId && !f.away && f.seen && isNear(f, h))) takeOn(h); }
}
/** Hunters begin again, since whom they were after is not told. */
function takeOn(h) { h.by = 0; h.t = 2; if (h.f.role && h.mode !== 'eat') h.mode = 'rest'; }
onWord('herd', async (id, tag, from, mode, at, all) => {
  if (travelling || !friends.has(id) || !(mode in DOING) || ![at, ...all].every(a => a.every(Number.isFinite)) || all.length > 60) return; let h = herds.find(h => h.tag === tag);
  if (!h) { if (!playing || coming.has(tag) || coming.size > 8 || !isNear(me, { x: at[0], z: at[1] }, 400)) return; const [where, role, kin] = from; if (!/^-?\d+,-?\d+$/.test(where) || ![0, 1].includes(role) || ![0, 1, 2].includes(kin)) return;
    coming.add(tag); setTimeout(() => coming.delete(tag), 4000); const f = await here(fauna(where, role, kin)); coming.delete(tag); if (herds.some(h => h.tag === tag)) return;
    h = { f, tag, from, by: id, x: at[0], z: at[1], all: [], mode, goal: { x: at[2], z: at[3] }, t: 5, thirst: random() * .7, tired: 0, fright: null, dir: 0, id: random() }; herds.push(h); all.forEach(([x, z, dir], i) => { h.all.push(Object.assign(beast(f, h, x, z, i), { dir })); });
  } else if (!h.by && id > myId && playing) return; // both think it theirs: it is the elder's
  h.by = id; h.heard = performance.now(); h.mode = mode; [h.goal.x, h.goal.z] = [at[2], at[3]]; h.fright = { x: at[4], z: at[5] };
  h.all.forEach((b, i) => { const q = all[i]; if (!q) return; b.led = { x: q[0], z: q[1], dir: q[2], sp: q[3] }; if (q[4] && !b.dead) { const { goal, t } = h; h.by = 0; kill(b, h); Object.assign(h, { by: id, goal, t, mode }); } });
});
onWord('kill', (_, tag, i) => { const h = herds.find(h => h.tag === tag), b = h?.all[i]; if (b && !h.by) b.dead = true; });
onWord('alarm', (_, x, z, r, why) => { if ([x, z, r].every(Number.isFinite)) alarm(x, z, min(r, 300), why); });
const HOLDS = { flee: { up: .1 }, chase: { up: -.35 }, stalk: { up: -.45, crouch: .3 }, alert: { up: .22 }, rest: { crouch: .6 }, eat: { nod: 1 }, drink: { nod: 1 }, graze: { nod: 1 } };
/** Which way one goes that somebody else minds, how fast, and how it holds itself: towards where it has been said to be by now. */
function ledBy(b) {
  const l = b.led || b, { up = 0, crouch = 0, nod = 0 } = HOLDS[b.h.mode] || {}; if (b.led) { l.x += sin(l.dir) * l.sp * dt; l.z += cos(l.dir) * l.sp * dt; const ex = l.x - b.x, ez = l.z - b.z, k = hypot(ex, ez) > 20 ? 1 : 1 - exp(-dt * 3); b.x += ex * k; b.z += ez * k; }
  if (b.h.mode === 'alert' && b.h.fright) b.look = clamp(angTo(b.dir, atan2(b.h.fright.x - b.x, b.h.fright.z - b.z)), -1.2, 1.2); return { w: l.dir, v: l.sp ?? 0, nod: l.sp > .3 ? 0 : nod, crouch, up };
}

/* ---- Who is here ---- */
onWord('world', (id, now, pace, others) => { myId = id; clock.isTold = now !== null; if (clock.isTold) words.get('day')(now, pace); for (const [n, gear, away] of others) befriended(n, gear, away); });
onWord('came', id => { befriended(id); }); onWord('went', id => { const f = friends.get(id); if (f) parted(f); });
onWord('away', (id, away) => { const f = friends.get(id); if (f) f.away = away; });
onWord('gear', (id, gear) => { const f = friends.get(id); if (f) { f.gear = gear; equip(f); } });
/** All that is known here is told, in case the server has forgotten; it passes over what it knows. */
onWord('ready', () => { clock.asked = -1; gearTold = ''; if (!clock.isTold) { words.get('day')(day, 0); tell('day', day); } const all = [...opened]; for (let i = 0; i < all.length; i += 1000) tell('opened', all.slice(i, i + 1000)); for (const [k, v] of works) tell('work', k, v); tell('away', !playing); });
onWord('alone', () => { for (const f of [...friends.values()]) parted(f); });

/** To whoever is nearest, from the title page. */
const nearestFriend = () => [...friends.values()].filter(f => f.seen).sort((a, b) => hypot(a.x - me.x, a.z - me.z) - hypot(b.x - me.x, b.z - me.z))[0];
const offerJoin = () => { $('join').hidden = !nearestFriend() || $('go').disabled; };
async function joinOthers() { const f = nearestFriend(); if (!f || travelling) return; const { x, z } = f; $('go').onclick(); fade(true, '#' + U.uSkyH.value.clone().convertLinearToSRGB().getHexString()); await travel(x + 1.5, z + 1.5, true); restAt(me.x, me.z); }
$('join').onclick = joinOthers;
