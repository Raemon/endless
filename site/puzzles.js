// Secrets acted out. A secret is something shut, whatever opens it, and what is behind. The generator proves that each can be done (gen/src/puzzle.rs);
// these are the same rules, so change both together. `q` is one secret of a place `s`; `q.n` are the pieces that work it, by name.
/** Right already, with the door about to go: nothing more can be turned. */
const settled = q => q.done || q.solving, solveSoon = q => { q.solving = true; later(.7, () => solve(q)); };
const eased = k => 1 - exp(-dt * k), held_ = (q, i) => q.held?.[0] === i ? exp(-(time - q.held[1]) * 6) * sin(time * 50) * .02 : 0;

/* ---- Wheels, and everything else that turns by steps and carries others round with it ---- */
function startLock(q) { if (q.done) q.set.fill(0); q.turn = q.set.map((v, i) => v / q.m[i]); }
/** Whether a wheel is held fast by another. */
const jammed = (q, i) => { const j = q.jam[i]; return !!j && q.set[j[0]] !== j[1]; };
/** What one turn makes of the wheels, as Lock::press. */
const turned = (q, i) => { const s = q.set.slice(); s[i] = (s[i] + 1) % q.m[i]; for (const [k, d] of q.link[i]) s[k] = (s[k] + d + q.m[k]) % q.m[k]; return s; };
function turnLock(q, i) {
  if (jammed(q, i)) { Snd.puff(240, .25, .08, 4); q.held = [i, time]; return; }
  q.set = turned(q, i); q.turn[i] += 1 / q.m[i]; for (const [k, d] of q.link[i]) q.turn[k] += d / q.m[k]; Snd.puff(420, .2, .12, 3); later(.16, () => Snd.puff(800, .12, .05, 5)); if (q.set.every(v => !v)) solveSoon(q);
}
function wheelsLook(q) { q.n.dial.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, -q.turn[i] * PI * 2, eased(9)); const b = q.n.bar[i], shut = !q.done && jammed(q, i); b.visible = !!q.jam[i]; b.position.y = mix(b.position.y, b.userData.p.p[1] - (shut ? 0 : .2), eased(8)) + held_(q, i); }); }
function figureLook(q) { q.n.tile.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, -q.turn[i] * PI * 2, eased(7)); }); }

/* ---- Rooms that turn, one inside the other. Each has one side open; the way in is wherever they agree ---- */
/** The walls of ring `i` when it stands at `v`: boxes on the map. */
const ringBoxes = (q, s, i, v) => q.walls[i].flatMap(([a, b, c, d]) => { const k = (q.face - v % 4 + 8) % 4, C = [1, 0, -1, 0][k], S = [0, 1, 0, -1][k], xs = [a * C + b * S, c * C + d * S], zs = [b * C - a * S, d * C - c * S], x = s.x + q.mid[0], y = s.y + q.mid[1], z = s.z + q.mid[2]; return [x + min(...xs), y, z + min(...zs), x + max(...xs), y + q.tall, z + max(...zs), 3]; });
function ringWalls(q, s) { q.solid = q.walls.map((_, i) => ringBoxes(q, s, i, q.set[i])).flat(); firm(s, q); }
function turnRings(q, i, s) {
  const to = turned(q, i), b = q.walls.map((_, k) => to[k] === q.set[k] ? [] : ringBoxes(q, s, k, to[k])).flat(); // never on to somebody
  for (let k = 0; k < b.length; k += 7) if (walkers().some(w => w.x > b[k] - .35 && w.x < b[k + 3] + .35 && w.z > b[k + 2] - .35 && w.z < b[k + 5] + .35 && w.y > b[k + 1] - 2 && w.y < b[k + 4])) { refuse(); return; }
  turnLock(q, i); ringWalls(q, s); Snd.puff(110, .3, 1.1, 1);
}
function ringsLook(q) { q.n.ring.forEach((m, i) => { m.rotation.y = mix(m.rotation.y, m.userData.p.ry - q.turn[i] * PI * 2, eased(4)); q.n.lever[i].rotation.z = mix(q.n.lever[i].rotation.z, q.set[i] % 2 ? .3 : -.3, eased(8)); }); }

/* ---- Light and mirrors ---- */
const beamStuff = new THREE.MeshBasicMaterial({ color: new Color(5, 4.4, 3), transparent: true, opacity: .55, depthWrite: false, blending: 2 }), beamShape = new THREE.BoxGeometry(1, 1, 1);
function runBeam(q) { // the same walk as puzzle.rs
  const n = q.n_, path = []; let x = 0, y = q.row, dx = 1, dy = 0; for (let k = 0; k < n * n * 2; k++) { if (x < 0 || y < 0 || x >= n || y >= n) return { path, out: [dx, dy] }; const c = y * n + x; path.push(c); if (c === q.end) return { path, hit: true, done: q.lamps.every(l => path.includes(l)) }; if (q.stones.includes(c)) return { path }; const m = q.mirrors.indexOf(c); if (m >= 0) [dx, dy] = q.set >> m & 1 ? [-dy, -dx] : [dy, dx]; x += dx; y += dy; } return { path };
}
const geared = (q, set, i) => q.link[i].reduce((t, j) => t ^ 1 << j, set ^ 1 << i); // as Light::turn
function startMirrors(q, s) { if (q.done) q.set = q.sol.reduce((a, i) => geared(q, a, i), q.set); q.beams = []; castBeam(q, s); }
function castBeam(q, s) {
  const r = runBeam(q), at = c => [q.o[0] + c % q.n_ * q.u, q.o[2] + floor(c / q.n_) * q.u]; q.beams.forEach(m => m.removeFromParent()); q.beams = []; const pts = [[q.o[0] - q.u + .2, q.o[2] + q.row * q.u], ...r.path.map(at)]; if (r.out) { const e = pts[pts.length - 1]; pts.push([e[0] + r.out[0] * q.u * .9, e[1] + r.out[1] * q.u * .9]); }
  for (let i = 1; i < pts.length; i++) { const [a, b] = [pts[i - 1], pts[i]], m = new THREE.Mesh(beamShape, beamStuff), l = hypot(b[0] - a[0], b[1] - a[1]); m.scale.set(abs(b[0] - a[0]) > .1 ? l : .035, .035, abs(b[0] - a[0]) > .1 ? .035 : l); m.position.set((a[0] + b[0]) / 2, q.o[1], (a[1] + b[1]) / 2); s.grp.add(m); q.beams.push(m); }
  q.on = q.lamps.map(l => r.path.includes(l)); q.hit = !!r.hit; return r.done;
}
function turnMirror(q, i, s) { q.set = geared(q, q.set, i); Snd.puff(900, .12, .2, 3); const ok = castBeam(q, s); q.on.forEach((v, k) => { if (v) Snd.note(4 + k * 2, .08, 0, 1, .1 * k); }); if (ok) solveSoon(q); }
function mirrorsLook(q) { q.n.mirror.forEach((m, i) => { m.rotation.y += angTo(m.rotation.y, (q.set >> i & 1 ? 1 : -1) * PI / 4) * eased(9); }); q.n.bulb?.forEach((m, i) => { m.scale.setScalar(mix(m.scale.x, q.on[i] ? 1.35 + .05 * sin(time * 7) : .8, .2)); }); q.n.prism[0].rotation.y += dt * (q.hit ? 1.4 : .1); beamStuff.opacity = .5 + .08 * sin(time * 13); }

/* ---- Water goes where the gates send it. Only the run that reaches the wheel does any work ---- */
function startFlow(q) { if (q.done) for (const i of q.sol) q.set[i] ^= 1; q.flow = q.n.stream.map(() => 0); q.spin = 0; }
function turnGate(q, i) { q.set[i] ^= 1; Snd.puff(240, .3, .25, 4); later(.22, () => Snd.puff(500, .22, .9, .6)); }
function flowLook(q) {
  const D = q.deep, on = [0]; let g = 0, k = 0; for (let lv = 0; lv < D; lv++) { on.push(1 + 2 * g + q.set[g]); k = k * 2 + q.set[g]; g = g * 2 + 1 + q.set[g]; }
  q.n.stream.forEach((m, i) => { const at = on.indexOf(i), fed = at <= 0 ? at === 0 : q.flow[on[at - 1]] > .85; q.flow[i] = clamp(q.flow[i] + dt * (at >= 0 && fed ? 1.1 : -1.4), 0, 1); m.visible = q.flow[i] > .02; m.scale.z = max(.02, q.flow[i]); }); q.n.gate.forEach((m, i) => { m.rotation.y = m.userData.p.ry + (q.set[i] ? .55 : -.55); }); q.n.lever.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, q.set[i] ? -.22 : .22, min(1, dt * 6)); });
  const runs = k === q.goal && q.flow[on[D]] > .9; q.spin = mix(q.spin, runs ? 1 : 0, dt * .8); const w = q.n.wheel[0]; w.rotation.order = 'YXZ'; w.rotation.x += q.spin * dt * 2.2; if (runs && !q.done && q.spin > .6) solve(q);
}

/* ---- Bells, struck in the order of a tune that is shown somewhere ---- */
/** The first is the biggest, and the lowest. */
const ring = (i, v = .24, when = 0) => Snd.note([0, 2, 4, 5, 7][i], v, 0, 1, when);
function startBells(q) { q.far = q.last = 0; q.swing = q.n.bell.map(() => -9); }
function strike(q, i) { ring(i); q.last = i; q.swing[i] = time; if (q.done) return; q.far = q.tune[q.far] === i ? q.far + 1 : +(q.tune[0] === i); if (q.far === q.tune.length) solveSoon(q); }
function bellsLook(q) { q.n.bell.forEach((m, i) => { const t = time - q.swing[i]; m.rotation.x = t < 4 ? sin(t * 7) * .3 * exp(-t * 1.2) : 0; }); }
const hear = q => q.tune.forEach((k, i) => ring(k, .12, i * .42));

/* ---- Marks to count: each wheel shows a number, and its plate says where to look for the right one ---- */
function startTally(q) { if (q.done) q.set = q.want.slice(); }
function count(q, i) { q.set[i] = (q.set[i] + 1) % q.m; Snd.puff(520, .18, .1, 3); if (q.set[i]) Snd.note(q.set[i], .07, 0, 0); if (q.set.every((v, k) => v === q.want[k])) solveSoon(q); }
function tallyLook(q) { q.n.pip.forEach((m, i) => { m.visible = i % 5 < q.set[floor(i / 5)]; }); q.n.crank.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, -q.set[i] * PI / 3, eased(9)); }); }

/* ---- Stones in a balance ---- */
function startScales(q) { if (q.done) for (const i of q.sol) q.set[i] ^= 1; q.lean = 0; }
const weight = q => q.set.reduce((t, on, i) => t + on * q.w[i], 0);
function weigh_(q, i) { q.set[i] ^= 1; Snd.puff(q.set[i] ? 200 : 600, .25, .12, 3); if (weight(q) === q.other) solveSoon(q); }
function scalesLook(q) {
  q.lean = mix(q.lean, clamp((weight(q) - q.other) / 9, -1, 1) * .24, eased(3)); q.n.beam[0].rotation.z = q.lean + (abs(q.lean) > .01 ? .004 * sin(time * 2) : 0); const drop = sin(q.lean) * q.arm; q.n.pan.forEach((m, i) => { m.position.y = m.userData.p.p[1] + (i ? drop : -drop); });
  let k = 0; q.n.stone.forEach((m, i) => { const p = m.userData.p.p, n = q.set[i] ? k++ : 0, u = (n % 3 - 1) * .21, to = q.set[i] ? [q.pan[0] + q.along[0] * u, q.pan[1] - drop + (n > 2 ? .3 : 0), q.pan[2] + q.along[1] * u] : p; m.position.x = mix(m.position.x, to[0], eased(10)); m.position.y = mix(m.position.y, to[1], eased(10)); m.position.z = mix(m.position.z, to[2], eased(10)); });
}

/* ---- A shadow, that has to be waited for ---- */
/** As puzzle::sun and Shade::done. */
const shadeTip = (q, d) => { const a = d / .66 * PI, y = .9 * sin(a); return [-cos(a) / y * q.high, -.45 / y * q.high]; };
const shadeOn = (q, d) => { if (!(d >= .02 && d < .64)) return false; const t = shadeTip(q, d); return hypot(t[0] - q.spot[0], t[1] - q.spot[1]) < q.wide; };
function shadeLook(q, s) { const d = wrapTo(day, 1), m = q.n.sunmark[0]; m.rotation.y += dt * (q.done ? .5 : .05); if (!q.done && playing && hypot(me.x - s.x - q.foot[0], me.z - s.z - q.foot[1]) < 30 && shadeOn(q, d)) solve(q); }

/* ---- What somebody else has turned: `told` is how a working stands, where that is not its `set`, `follow` has it stand so, and `most` is one more than each part of it may be ---- */
const toldOf = q => WORK[q.how].told?.(q) ?? q.set, isBelow = (v, most) => Number.isInteger(v) && v >= 0 && v < most;
/** Wheels go the shorter way round. */
function followLock(q, v) { v.forEach((to, i) => { const n = q.m[i], by = wrapTo(to - q.set[i], n); q.turn[i] += (by > n / 2 ? by - n : by) / n; }); q.set = v; }
const canStandSo = (q, v) => { const was = toldOf(q), { most } = WORK[q.how]; return Array.isArray(was) ? Array.isArray(v) && v.length === was.length && v.every((n, i) => isBelow(n, most(q, i))) : isBelow(v, most(q)); };
function follow(q, v) { const w = WORK[q.how]; if (w.follow && !q.done && canStandSo(q, v)) w.follow(q, Array.isArray(v) ? v.slice() : v, q.s); }
const setAs = most => ({ most, follow: (q, v) => { q.set = v; } });
const lockWork = { start: startLock, press: turnLock, follow: followLock, most: (q, i) => q.m[i] };
/** What each kind of working does when a place is set up, when a hand is laid on it, and in every frame near it; what the hand does, in a word; and which of its parts the hand is on, as `PART` in label.js names them. */
const WORK = {
  wheels: { ...lockWork, look: wheelsLook, verb: 'turn', part: 'dial' }, figure: { ...lockWork, look: figureLook, verb: 'turn', part: 'tile' }, rings: { start: (q, s) => { startLock(q); q.rings = true; ringWalls(q, s); }, press: turnRings, most: lockWork.most, follow: (q, v, s) => { followLock(q, v); ringWalls(q, s); }, look: ringsLook, verb: 'turn', part: 'lever' },
  mirrors: { start: startMirrors, press: turnMirror, most: q => 2 ** q.mirrors.length, follow: (q, v, s) => { q.set = v; castBeam(q, s); }, look: mirrorsLook, verb: 'turn', part: 'mirror' }, flow: { start: startFlow, press: turnGate, ...setAs(() => 2), look: flowLook, verb: 'turn', part: 'gate' }, bells: { start: startBells, press: strike, told: q => [q.last, q.far], most: q => max(q.tune.length + 1, q.n.bell.length), follow: (q, [i, far]) => { if (!q.n.bell[i]) return; if (isInEarshot(q)) ring(i); q.swing[i] = time; q.last = i; q.far = far; }, look: bellsLook, verb: 'strike', part: 'bell', always: true },
  tally: { start: startTally, press: count, ...setAs(q => q.m), look: tallyLook, verb: 'turn', part: 'crank' }, scales: { start: startScales, press: weigh_, ...setAs(() => 2), look: scalesLook, verb: 'lift', part: 'stone' }, shade: { look: shadeLook },
  push: { press: q => { Snd.puff(150, .3, .6, 1); solve(q); }, verb: 'push', part: 'slab' }, latch: { small: true, press: q => { Snd.puff(700, .2, .1, 4); solve(q); }, verb: 'lift', part: 'latch' },
  cairn: { small: true, press: q => { Snd.puff(300, .3, .5, 1); solve(q); }, verb: 'move', part: 'cairn' }, slab: { small: true, press: q => { Snd.puff(150, .3, .7, 1); solve(q); }, verb: 'push', part: 'lid' }, earth: { small: true, press: q => { Snd.puff(300, .25, .5); solve(q); }, verb: 'dig', part: 'heap' },
};
const verbWork = (q, i) => { const w = WORK[q.how]; return !w.verb || !w.always && settled(q) ? '' : q.how === 'scales' && q.set[i] ? 'lower' : w.verb; };
function workOn(s, k, i) { const q = s.secrets[k], w = WORK[q.how]; if (!w.always && settled(q)) return; w.press(q, i, s); if (w.follow && !q.done) worked(q.key, structuredClone(toldOf(q))); }

/** Sets up the secrets of a place that has just come. The first goes by the place's own key, so that old saves still know it. */
function startSecrets(s) {
  s.secrets.forEach((q, k) => {
    q.key = s.key + (k ? '#' + k : ''); q.s = s; q.k = k; q.done = opened.has(q.key); q.fall = q.done ? 1 : 0; q.n_ = q.n; q.high = q.tall; q.n = {}; q.veiled = []; q.boxes = null; q.wait = s.waits.filter(w => w[0] === k).map(([, on, ...b]) => ({ on: !!on, b: [s.x + b[0], s.y + b[1], s.z + b[2], s.x + b[3], s.y + b[4], s.z + b[5], 3] }));
  });
  for (const n in s.named) for (const m of s.named[n]) { const k = m.userData.p.s; const v = m.userData.p.v; if (k !== undefined) { const q = s.secrets[k]; (q.n[n] ||= []).push(m); if (FIDDLY.has(n)) { if (!q.small) s.grp.add(q.small = new THREE.Group()); q.small.add(m); } } if (v !== undefined) s.secrets[v].veiled.push(m); }
  for (const q of s.secrets) { WORK[q.how].start?.(q, s); if (works.has(q.key) && !WORK[q.how].always) follow(q, works.get(q.key)); if (q.small) q.small.visible = false; } showSecrets(s, true);
}
/** What is solid about a secret now: a door until it is done, a bridge once it is. Kept only while someone is near. */
function firm(s, q, near = q.near) { q.near = near; if (q.boxes) { ground.take(q.boxes); q.boxes = null; } if (!near) return; const b = [...q.wait.filter(w => w.on === q.done).flatMap(w => w.b), ...(q.solid || [])]; if (b.length) q.boxes = ground.addBoxes(new Float64Array(b)); }
/** Things that are there only before, or only after. */
function showSecrets(s, now) { for (const q of s.secrets) { const f = q.fall; for (const m of q.veiled) m.visible = q.done && !m.userData.gone; for (const m of [...q.n.late || [], ...q.n.later || []]) { m.visible = q.done; const k = now ? 1 : clamp(f * 1.6, .02, 1); m.scale.y = k; } for (const m of [...q.n.early || [], ...q.n.earlier || []]) m.visible = f < .98; for (const n of ['door', 'slab', 'lid', 'cairn', 'heap', 'latch']) for (const m of q.n[n] || []) { const p = m.userData.p.p; m.visible = f < .985; m.position.y = p[1] - f * 2.45; m.position.x = p[0] + (f > .02 && f < .95 ? sin(time * 60) * .006 : 0); } } }
function secretsLook(s, d) {
  for (const q of s.secrets) { if (q.done !== q.fall > .999) { q.fall = q.done ? min(1, mix(q.fall, 1.04, 1 - exp(-dt * .9))) : 0; showSecrets(s); } const near = d < s.r + 45 && hypot(s.x + q.p[0] - me.x, s.z + q.p[2] - me.z) < 40; if (q.small) q.small.visible = near; if (near || d < s.r + 45 && !q.small) WORK[q.how].look?.(q, s); }
}
/** Done: the door goes, for good. Small things make less of it. */
function solve(q, isSilent) {
  if (q.done) return; q.done = true; openForAll(q.key); const { s } = q, x = s.x + q.p[0], z = s.z + q.p[2]; if (!isSilent) { if (WORK[q.how].small) { Snd.note(2, .12, 0, 1); Snd.note(6, .1, 0, 1, .12); } else { Snd.chord(); wave(x, z, .8); } } for (const l of q.lights || []) l.off = false; firm(s, q); labelling.now();
}
