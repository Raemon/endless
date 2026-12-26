// Puzzles acted out. The generator proves each can be done (gen/src/puzzle.rs); these are the same rules, so change both together.
/** Right already, with the door about to go: nothing more can be turned. */
const settled = s => s.done || s.solving, solveSoon = (s, note, ms) => { s.solving = true; setTimeout(() => solve(s, s.x, s.z, note), ms); };
function startLock(s) { if (s.done) s.lock.set.fill(0); s.turn_ = s.lock.set.map((v, i) => v / s.lock.m[i]); }
function turnDial(s, i) {
  if (settled(s)) return; const L = s.lock, j = L.jam[i]; if (j && L.set[j[0]] !== j[1]) { Snd.puff(240, .25, .08, 4); s.held = [i, time]; return; }
  L.set[i] = (L.set[i] + 1) % L.m[i]; s.turn_[i] += 1 / L.m[i]; for (const [k, d] of L.link[i]) { L.set[k] = (L.set[k] + d + L.m[k]) % L.m[k]; s.turn_[k] += d / L.m[k]; } Snd.puff(420, .2, .12, 3); setTimeout(() => Snd.puff(800, .12, .05, 5), 160);
  if (L.set.every(v => !v)) solveSoon(s, 'Every mark is home. Something heavy lets go.', 700);
}
function lockLook(s, n) { n.dial.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, -s.turn_[i] * PI * 2, 1 - exp(-dt * 9)); const j = s.lock.jam[i], shut = !s.done && j && s.lock.set[j[0]] !== j[1], k = s.held?.[0] === i ? exp(-(time - s.held[1]) * 6) * sin(time * 50) * .02 : 0; n.bar[i].position.y = mix(n.bar[i].position.y, n.bar[i].userData.p.p[1] - (shut ? 0 : .2), 1 - exp(-dt * 8)); n.bar[i].position.x = n.bar[i].userData.p.p[0] + k; n.bar[i].visible = !!j; }); }

const beamStuff = new THREE.MeshBasicMaterial({ color: new Color(5, 4.4, 3), transparent: true, opacity: .55, depthWrite: false, blending: 2 }), beamShape = new THREE.BoxGeometry(1, 1, 1);
function runBeam(q) { // the same walk as puzzle.rs
  const n = q.n, path = []; let x = 0, y = q.row, dx = 1, dy = 0; for (let k = 0; k < n * n * 2; k++) { if (x < 0 || y < 0 || x >= n || y >= n) return { path, out: [dx, dy] }; const c = y * n + x; path.push(c); if (c === q.end) return { path, hit: true, done: q.lamps.every(l => path.includes(l)) }; if (q.stones.includes(c)) return { path }; const m = q.mirrors.indexOf(c); if (m >= 0) [dx, dy] = q.set >> m & 1 ? [-dy, -dx] : [dy, dx]; x += dx; y += dy; } return { path };
}
const geared = (q, set, i) => q.link[i].reduce((t, j) => t ^ 1 << j, set ^ 1 << i); // as Light::turn
function startLight(s) { const q = s.light; if (s.done) q.set = q.sol.reduce((a, i) => geared(q, a, i), q.set); s.beams = []; castBeam(s); }
function castBeam(s) {
  const q = s.light, r = runBeam(q), at = c => [q.o[0] + c % q.n * q.u, q.o[2] + floor(c / q.n) * q.u]; s.beams.forEach(m => m.removeFromParent()); s.beams = []; const pts = [[q.o[0] - q.u + .2, q.o[2] + q.row * q.u], ...r.path.map(at)]; if (r.out) { const e = pts[pts.length - 1]; pts.push([e[0] + r.out[0] * q.u * .9, e[1] + r.out[1] * q.u * .9]); }
  for (let i = 1; i < pts.length; i++) { const [a, b] = [pts[i - 1], pts[i]], m = new THREE.Mesh(beamShape, beamStuff), l = hypot(b[0] - a[0], b[1] - a[1]); m.scale.set(abs(b[0] - a[0]) > .1 ? l : .035, .035, abs(b[0] - a[0]) > .1 ? .035 : l); m.position.set((a[0] + b[0]) / 2, q.o[1], (a[1] + b[1]) / 2); s.grp.add(m); s.beams.push(m); }
  q.on = q.lamps.map(l => r.path.includes(l)); q.hit = !!r.hit; return r.done;
}
function turnMirror(s, i) { if (settled(s)) return; const q = s.light; q.set = geared(q, q.set, i); Snd.puff(900, .12, .2, 3); const ok = castBeam(s); q.on.forEach((v, k) => { if (v) Snd.note(4 + k * 2, .08, 0, 1, .1 * k); }); if (ok) solveSoon(s, 'The crystal takes the light, and the tower door goes down.', 700); }
function lightLook(s, n) { const q = s.light; n.mirror.forEach((m, i) => { m.rotation.y += angTo(m.rotation.y, (q.set >> i & 1 ? 1 : -1) * PI / 4) * (1 - exp(-dt * 9)); }); n.bulb?.forEach((m, i) => { m.scale.setScalar(mix(m.scale.x, q.on[i] ? 1.35 + .05 * sin(time * 7) : .8, .2)); }); n.prism[0].rotation.y += dt * (q.hit ? 1.4 : .1); beamStuff.opacity = .5 + .08 * sin(time * 13); }

function startWords(s) { if (s.done) s.words.set = s.words.answer; }
function turnStone(s, i) { if (settled(s)) return; s.words.set ^= 1 << i; Snd.puff(260, .2, .25, 2); }
function pull(s) { if (settled(s)) return; s.pulled = time; Snd.puff(200, .35, .3, 1.5); const w = s.words; if (w.set === w.answer) solveSoon(s, 'It was true, or as true as it said it was. The door goes down.', 600); else { w.set = 0; setTimeout(() => { Snd.no(); caption('Something falls, a long way inside. The stones all lie down again.', 5); }, 500); } }
function wordsLook(s, n) { n.stone.forEach((m, i) => { const up = s.words.set >> i & 1; m.rotation.x = mix(m.rotation.x, up ? 0 : PI / 2, 1 - exp(-dt * 7)); m.position.y = mix(m.position.y, m.userData.p.p[1] + (up ? 0 : .03), 1 - exp(-dt * 7)); }); n.pull[0].rotation.x = 1.1 * exp(-(time - (s.pulled ?? -9)) * 2.2); }

/** Water goes where the gates send it. Only the run that reaches the wheel does any work. */
function turnGate(s, i) { if (s.done) return; s.works.set[i] ^= 1; Snd.puff(240, .3, .25, 4); setTimeout(() => Snd.puff(500, .22, .9, .6), 220); }
function startWorks(s) { if (!s.done) return; const w = s.works; for (let lv = 0, g = 0; lv < w.deep; lv++) { w.set[g] = w.goal >> (w.deep - 1 - lv) & 1; g = g * 2 + 1 + w.set[g]; } }
function waterworks(s, n) {
  const w = s.works, D = w.deep, on = new Set([0]); let g = 0, k = 0; s.flow ||= n.stream.map(() => 0); for (let lv = 0; lv < D; lv++) { on.add(1 + 2 * g + w.set[g]); k = k * 2 + w.set[g]; g = g * 2 + 1 + w.set[g]; }
  const order = [...on]; n.stream.forEach((m, i) => { const at = order.indexOf(i), fed = at <= 0 ? at === 0 : s.flow[order[at - 1]] > .85; s.flow[i] = clamp(s.flow[i] + dt * (at >= 0 && fed ? 1.1 : -1.4), 0, 1); m.visible = s.flow[i] > .02; m.scale.z = max(.02, s.flow[i]); }); n.gate.forEach((m, i) => { m.rotation.y = m.userData.p.ry + (w.set[i] ? .55 : -.55); }); n.lever.forEach((m, i) => { m.rotation.z = mix(m.rotation.z, w.set[i] ? -.22 : .22, min(1, dt * 6)); });
  const runs = k === w.goal && s.flow[order[order.length - 1]] > .9; s.turn = mix(s.turn || 0, runs ? 1 : 0, dt * .8); n.wheel[0].rotation.order = 'YXZ'; n.wheel[0].rotation.x += s.turn * dt * 2.2; if (runs && !s.done && s.turn > .6) solve(s, s.x + w.vault[0], s.z + w.vault[1], 'The wheel takes the weight, and the lid comes up.'); if (s.done) { s.lift = min(1, (s.lift || 0) + dt * .5); n.lid.forEach(m => { m.position.y = .8 + s.lift * .5; m.position.x = m.userData.p.p[0] + s.lift * 1.7 * cos(m.userData.p.ry); m.position.z = m.userData.p.p[2] - s.lift * 1.7 * sin(m.userData.p.ry); m.rotation.z = -s.lift * .5; }); }
}

