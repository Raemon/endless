// What comes out of the dark in a haunted world. The generator makes each from a number (gen/src/horrors.rs), and that number alone says what it looks like; here they are moved, and hunt.
// All that changes about one is a few plain things: `x`, `z`, the way it faces `dir`, how fast it goes `sp`, what it is about `mode`, how long yet `t`, and whom it is after, `after`.
// `plot` and `stir` are the mind of it and `writhe` only draws it, so one page can mind a horror and the rest be told; but whether somebody is caught each page asks for its own walker.

/** Flesh, wet, with its own faint edge of light so that it can be made out against the black; eyes shine. */
M.fiend = matter('fiend', { side: 2, head: 'attribute vec3 color3; attribute float glow; varying vec3 vC,vN,vO; varying float vGl;', vert: 'vC=color3; vGl=glow; vO=position; vN=normalize(mat3(modelMatrix)*objectNormal);', fhead: 'varying vec3 vC,vN,vO; varying float vGl;' + TEX,
  surf: /* glsl */`{ n=facing(vN); vec3 b=vec3(0.),b2=b; vec4 t,t2; vec3 on=lying(vO); stone(2.,vO+3.1,on,.9,b,t); stone(5.,vO.yxz+1.7,on,2.6,b2,t2); alb=vC*(.35+t.a*.9)*(.5+t2.a*.9); n=normalize(n+b*1.1+b2*.6); ao=.55+.5*t.b; gloss=.45+.35*t2.b; vec3 v=normalize(cameraPosition-vW); float edge=pow(1.-max(dot(v,n),0.),2.5); float D=distance(vW,cameraPosition);
    glow=vC*vGl*mix(1.3,2.2,uNight)+(vC*.35+vec3(.016,.018,.022))*edge*smoothstep(70.,14.,D); }` });
const NOUGHT = new Vector3(0, -1, 0);
/** One horror's shape, on one skin: every corner belongs to one bone. */
const horrid = keep(14, async seed => {
  const { json, parts } = await Gen.ask('horror', seed), n = parts.reduce((s, p) => s + (p ? p.glow.length : 0), 0), g = new THREE.BufferGeometry(), a = { position: new Float32Array(n * 3), normal: new Float32Array(n * 3), color3: new Float32Array(n * 3), glow: new Float32Array(n), skinIndex: new Uint16Array(n * 4), skinWeight: new Float32Array(n * 4) }; let o = 0;
  parts.forEach((p, k) => { if (!p) return; a.position.set(p.pos, o * 3); a.normal.set(p.nor, o * 3); a.color3.set(p.col, o * 3); a.glow.set(p.glow, o); for (let i = 0; i < p.glow.length; i++, o++) { a.skinIndex[o * 4] = k; a.skinWeight[o * 4] = 1; } });
  for (const k in a) g.setAttribute(k, new THREE.BufferAttribute(a[k], a[k].length / n)); g.boundingSphere = new THREE.Sphere(new Vector3(), 20); return { ...json, geo: g };
});
/** Hangs it on bones of its own. */
function incarnate(j) {
  const m = new THREE.SkinnedMesh(j.geo, M.fiend), bones = j.bones.map(b => { const o = new THREE.Bone(); o.position.set(...b.at); return o; }); j.bones.forEach((b, i) => (b.p < 0 ? m : bones[b.p]).add(bones[i])); m.bind(new THREE.Skeleton(bones, bones.map(() => new Matrix4())), new Matrix4()); m.frustumCulled = false; m.castShadow = m.receiveShadow = true; return castsIn(m, 0, 1);
}

const fiends = [], emerging = every(4, 6), MOST = 6; let respite = 20, hush = 0; // `respite`: how long yet nothing comes, so that nobody is hunted from the moment they arrive
/** Everyone there is to hunt: where they are, how they move and which way they look. */
const quarry = () => playing && !travelling ? walkers().filter(w => w === me ? !dying : !w.away && w.mode !== 'dead') : [];
const nearestOf = (x, z, all) => { let best = null, d = 1e9; for (const w of all) { const e = hypot(w.x - x, w.z - z); if (e < d) { d = e; best = w; } } return best; };
/** Whether somebody has a spot before their eyes. */
const watched = (x, z, all, wide = .75) => all.some(w => abs(angTo(w.yaw, atan2(w.x - x, w.z - z))) < wide);
/** DARK: darker than this one comes, and hunts. LIGHT: lighter than this none will go. */
const DARK = .6, LIGHT = .35;
/** A number for a horror so great, from 0 to 1. */
const numbered = great => floor(random() * 4e6) * 1000 + round(clamp(great, 0, 1) * 999);
/** Only ever in the dark, and out of reach. */
function come(all) {
  if (!all.includes(me)) return; respite -= dt; if (respite > 0 || !emerging()) return; emerging.after(3 + random() * 5); const w = me, bad = rotAt(w.x, w.z), most = min(MOST, round(1.6 + 4.5 * bad)); if (fiends.filter(f => hypot(f.x - w.x, f.z - w.z) < 110).length >= most || fiends.length >= MOST) return;
  const q = scout(10, w.x, w.z, 30, 45, q => q.h > q.level + .2 && q.slope < .9 && darkAt(q.x, q.z) > DARK && all.every(w => hypot(w.x - q.x, w.z - q.z) > 28)); if (q) spawn(numbered(random() ** 1.5 * .75 + .45 * rotAt(q.x, q.z) * random()), q.x, q.z);
}
function spawn(seed, x, z) { const f = { seed, x, z, y: farH(x, z), dir: random() * 6.28, sp: 0, mode: 'lurk', t: 2 + random() * 5, gait: 0, age: 0, wits: seed / 1000 % 1 * 7.7 % 1, patience: 0 }; fiends.push(f); horrid(seed).then(j => { if (f.gone) return; f.j = j; f.m = put(incarnate(j), f.x, f.y, f.z); }); return f; }
function banish(f) { f.gone = true; fiends.splice(fiends.indexOf(f), 1); if (f.m) { f.m.skeleton.dispose(); drop(f.m); } }

/** The way from a spot in which it gets darkest soonest. */
function darkest(f) { let best = -1, to = f.dir; for (let i = 0; i < 12; i++) { const a = i * PI / 6; for (const d of [8, 20, 40]) { const k = darkAt(f.x + sin(a) * d, f.z + cos(a) * d) - d * .004; if (k > best) { best = k; to = a; } } } return best > LIGHT ? to : null; }
/** Whether nothing solid stands between it and somebody. */
const canReach = (f, w) => { const y = f.y + min(f.j.tall * .5, 1.2), dy = w.y + 1 - y; return ground.raycast(f.x, y, f.z, w.x - f.x, dy, w.z - f.z) >= 1; };
/** What it does next. Gives the way it would go and how fast. */
function plot(f, all) {
  const { j } = f, w = nearestOf(f.x, f.z, all), lit_ = darkAt(f.x, f.z) < LIGHT; f.t -= dt; f.age += dt; if (lit_ && f.mode !== 'shrink') { f.mode = 'shrink'; f.t = 5; }
  if (!w) { if (f.mode !== 'shrink') f.mode = 'lurk'; return [f.dir, 0]; } const d = hypot(w.x - f.x, w.z - f.z), to = atan2(w.x - f.x, w.z - f.z), safe_ = darkAt(w.x, w.z) < LIGHT, keep_ = max(9, j.tall * 1.8); f.to = w; f.after = w.id ?? myId;
  if (f.mode === 'shrink') { const a = darkest(f); if (!lit_ && f.t < 0) { f.mode = 'lurk'; f.t = 3; } return [a ?? to + PI, j.run * .7]; }
  if (f.mode === 'lurk') { if (f.t < 0 && d < 80 && !safe_) { f.mode = 'stalk'; f.t = 40; } return [to, 0]; }
  if (f.mode === 'stalk') { // closer while it is not looked at; sooner or later that is not enough
    if (safe_) { f.mode = 'lurk'; f.t = 5; return [to, 0]; } const seen = watched(f.x, f.z, [w]) && d < 45, loud = hypot(w.vx, w.vz) > 4.5 ? 2 : w.sit ? 1.5 : 1; f.patience += dt * loud * (d < 30 ? 1 : .3); if (d < keep_ * .75 || f.patience > 9 + 14 * f.wits) { f.mode = 'chase'; f.t = 13 + 6 * f.wits; cry(f, d); return [to, j.run]; }
    if (seen && f.wits > .35) return [to, 0]; const round_ = d < keep_ * 1.3 ? (f.wits > .5 ? 1 : -1) * 1.35 : 0; return [to + round_, j.run * (d > 40 ? .6 : .34)];
  }
  if (f.mode === 'strike') { if (f.t < 0) { f.mode = 'seize'; f.t = .25; } return [to, j.run * .5]; }
  if (f.mode === 'seize') { if (f.t < 0) { f.mode = 'chase'; f.t = 6; } return [to, j.run * .5]; }
  if (f.t < 0 || safe_) { f.mode = 'lurk'; f.t = 7 + 5 * f.wits; f.patience = 0; return [to, 0]; } // spent, or shut out
  if (d < j.reach + .5 && w.y - f.y < j.tall + .6 && f.y - w.y < 1.8 && canReach(f, w)) { f.mode = 'strike'; f.t = .32; lash(); } return [to, j.run];
}
/** Whether one has hold of the walker of this page. Each page asks for its own, whoever minds the horror. */
const isCaught = f => f.mode === 'seize' && darkAt(me.x, me.z) >= LIGHT && hypot(me.x - f.x, me.z - f.z) < f.j.reach + 1 && abs(me.y - f.y) < f.j.tall + 1 && canReach(f, me);
function getCaught() { bird = null; Snd.puff(120, .7, .5, .8, 50); Snd.puff(1700, .25, .25, 3, 300); body.climber.die('fall'); }
const lash = () => Snd.puff(700, .3, .2, 1.5, 200);
function cry(f, d) { const low = 420 / (1 + f.j.tall * .8), v = .5 * smooth(90, 8, d); Snd.puff(low, v, 1.1, 5, low * .45); Snd.puff(low * 3.1, v * .4, .8, 8, low * 1.6); alarm(f.x, f.z, 70, 'hunter', f); }
function stir(f, all) {
  const { j } = f, floats = j.plan === 'Drifter'; let [w, v] = plot(f, all); if (f.gone) return;
  if (v > .05) { // round what it cannot cross, and never out of the dark
    if ((f.feel = (f.feel || 0) - dt) < 0) { f.feel = .2; f.turn = null; const ok = a => { const x = f.x + sin(a) * (1.5 + j.wide), z = f.z + cos(a) * (1.5 + j.wide), q = spotAt(x, z); return (floats || q.h > q.level - .5) && q.slope < 1.5 && (f.mode === 'shrink' || darkAt(x, z) >= LIGHT) && (hypot(x - me.x, z - me.z) > 60 || ground.raycast(f.x, f.y + .8, f.z, x - f.x, 0, z - f.z) >= 1); }; if (!ok(w)) { f.turn = [.6, -.6, 1.2, -1.2, 1.9, -1.9].find(a => ok(w + a)) ?? NaN; } }
    if (f.turn) w += f.turn; else if (f.turn !== null && f.turn !== undefined) v = 0; // nowhere to go
  }
  f.dir += clamp(angTo(f.dir, w), -1, 1) * dt * (v > 3 ? 4.5 : 2.2); f.sp = mix(f.sp, v, min(1, dt * (v > f.sp ? 2.4 : 5))); f.x += sin(f.dir) * f.sp * dt; f.z += cos(f.dir) * f.sp * dt;
  const p = { x: f.x, z: f.z }; bumped(p, min(.7, j.wide), (nx, nz, by) => { f.x += nx * by; f.z += nz * by; }); for (const o of fiends) if (o !== f && o.j) { const dx = f.x - o.x, dz = f.z - o.z, d = hypot(dx, dz), s = j.wide + o.j.wide + .5; if (d < s && d > .01) { f.x += dx / d * (s - d) * .5; f.z += dz / d * (s - d) * .5; } }
  tread(f);
}
/** Stands it on the ground, and lets its steps be heard. */
function tread(f) {
  const { j } = f, floats = j.plan === 'Drifter', near = hypot(f.x - me.x, f.z - me.z) < 70, g = near ? groundH(f.x, f.z) : farH(f.x, f.z), l = floats ? waterH(f.x, f.z) : -999; f.y = mix(f.y, max(g, l), min(1, dt * 9)); const was = f.gait; f.gait += f.sp * dt / j.stride; if (!floats && j.tall > 2.4 && f.sp > .4 && floor(f.gait * 2) !== floor(was * 2)) { const d = hypot(f.x - me.x, f.z - me.z); if (d < 60) { Snd.puff(48, .32 * (1 - d / 60), .35, .8); quake = max(quake, .12 * (1 - d / 40)); } }
}
const pole = new Vector3(), hipAt = new Vector3(), footAt = new Vector3(), kneeAt = new Vector3(), wayTo = new Vector3();
/** Puts a leg's two bones between the hip and where the foot is to be, the knee toward `pole`. All in the space of the trunk. */
function bend(a, b, L) { wayTo.subVectors(footAt, hipAt); const d = min(wayTo.length(), L * 1.98), k = sqrt(max(0, L * L - d * d / 4)); wayTo.normalize(); pole.addScaledVector(wayTo, -pole.dot(wayTo)).normalize(); kneeAt.copy(hipAt).addScaledVector(wayTo, d / 2).addScaledVector(pole, k); footAt.copy(hipAt).addScaledVector(wayTo, d); a.position.copy(hipAt); a.quaternion.setFromUnitVectors(NOUGHT, v4.subVectors(kneeAt, hipAt).normalize()); b.position.copy(kneeAt); b.quaternion.setFromUnitVectors(NOUGHT, v4.subVectors(footAt, kneeAt).normalize()); }
/** Poses it as it is now. */
function writhe(f) {
  const { j, m } = f, { bones } = m.skeleton, { plan } = j, t = time + f.wits * 50, G = f.gait * 2 * PI, go = min(1, f.sp / 1.2), hunt = f.mode === 'chase' || f.mode === 'strike' || f.mode === 'seize' ? 1 : 0, S = f.fury = mix(f.fury || 0, hunt, min(1, dt * 5)); shift(m, f.x, f.z); m.position.y = f.y; m.rotation.y = f.dir; const c = cos(f.dir), s = sin(f.dir), near = hypot(f.x - me.x, f.z - me.z) < 50;
  const w = f.to, look = w ? clamp(angTo(f.dir, atan2(w.x - f.x, w.z - f.z)), -1.3, 1.3) : 0, up = w ? clamp(atan2(w.y + 1.4 - f.y - j.tall * .85, max(1, hypot(w.x - f.x, w.z - f.z))), -.9, .9) : 0, tic = sin(t * 23) * smooth(.93, 1, sin(t * .9 + sin(t * .37) * 3)) * .5;
  j.bones.forEach((b, i) => {
    const o = bones[i], k = b.k; switch (b.role) {
      case 'Trunk': o.position.y = b.at[1] * (1 - .12 * S * (plan === 'Gaunt' ? 1 : .5)) + (plan === 'Drifter' ? .16 * j.tall * sin(t * .8) * .5 : abs(sin(G)) * .03 * j.tall * go) + .008 * j.tall * sin(t * 1.4); o.rotation.set(plan === 'Gaunt' ? .06 + .22 * S : plan === 'Drifter' ? .12 * go : 0, plan === 'Worm' ? .22 * sin(G) * go : 0, .05 * sin(G) * go + tic * .1); break;
      case 'Spine': if (plan === 'Worm') o.rotation.set(.1 * sin(G * 1 - k * .9) * go, .34 * sin(G - k * .85) * (.25 + go) + .1 * sin(t * .7 - k), 0); else if (plan === 'Gaunt') o.rotation.set(.1 + .14 * S + .03 * sin(t * 1.2 - k), .07 * sin(G) * go, .03 * sin(t * .8 + k)); else o.rotation.set(plan === 'Hound' ? .14 * sin(G * 1 + k) * go : .05 * sin(t * 1.1 + k), .07 * sin(G - k) * go, .04 * sin(t * .9 + k * 2)); break;
      case 'Head': o.rotation.set(-up - (plan === 'Gaunt' ? .3 * S + .25 : 0) + .05 * sin(t * 1.3), look * .8 + b.s * .35 + .12 * sin(t * .6 + k * 2), tic + .16 * sin(t * .45 + k) + b.s * .2, 'YXZ'); break;
      case 'Jaw': o.rotation.x = .12 + .08 * sin(t * 2) + .55 * S * (.7 + .3 * sin(t * 11)); break;
      case 'Arm': { const side_ = b.s || 1, swing = sin(G + (side_ > 0 ? PI : 0) + k) * go; if (plan === 'Heap' || plan === 'Worm') o.rotation.set(-.75 - .5 * swing - .3 * S, 0, side_ * (.75 - .3 * swing) + .05 * sin(t + k)); else o.rotation.set(mix(.1 - .35 * swing, -1.35 + .3 * sin(t * 9 + side_ * 2), S), 0, side_ * (.13 + .15 * S + .05 * sin(t * .9 + k))); break; }
      case 'Fore': { const side_ = b.s || 1; o.rotation.set(-.3 - .25 * sin(t * .8 + side_) * .5 - (plan === 'Heap' ? .5 : .45 * S * (1 + sin(t * 8 + side_))), 0, 0); break; }
      case 'Frond': { const wave = .2 * sin(t * 1.6 - k * .8 + b.s * 3); if (!k) { const tilt = { Drifter: .25, Heap: 1.25, Worm: 1.9, Hound: 1.05 }[plan] ?? 1.7; if (plan === 'Hound') o.rotation.set(tilt, 0, sin(b.s) * .5); else o.rotation.set(-cos(b.s) * tilt * (plan === 'Worm' || plan === 'Heap' || plan === 'Drifter' ? 1 : -1), 0, sin(b.s) * tilt); } else o.rotation.set(wave + (plan === 'Drifter' ? .1 * go : plan === 'Heap' ? .18 : 0), 0, .2 * cos(t * 1.3 - k * .7 + b.s * 5)); break; }
      case 'Thigh': { const L = b.long, shin = bones[i + 1], bug = plan === 'Crawler', ph = wrapTo(f.gait + (b.s > 0 ? .5 : 0) + k * (bug ? .37 : .5 + .08 * S), 1), st = .6, R_ = min(j.stride * st, L * 1.1) * go; let z = 0, lift = 0; if (ph < st) z = R_ * (.5 - ph / st); else { const q = (ph - st) / (1 - st); z = R_ * (-.5 + smooth(0, 1, q)); lift = sin(q * PI) * L * .4 * go; }
        const trunk = bones[b.p], lx = b.at[0] + b.s * (bug ? L * (.75 + .1 * sin(k * 5)) : L * .1), lz = b.at[2] + z + (bug ? (b.at[2]) * .55 : 0), wx = f.x + c * lx + s * lz, wz = f.z - s * lx + c * lz, fy = (near ? groundH(wx, wz) : f.y) - f.y + lift; hipAt.set(...b.at); footAt.set(lx, fy - trunk.position.y, lz); pole.set(bug ? b.s * .35 : b.s * .15, bug ? 1 : 0, bug ? 0 : plan === 'Hound' && b.at[2] < 0 ? -1 : 1); bend(o, shin, L); break; }
    }
  });
}
/** What it is about, in a word. */
const ABOUT = { lurk: 'still', stalk: 'closer', chase: 'running', strike: 'here', seize: 'here', shrink: 'shrinking' };
function haunted() {
  if (!wood) return; const all = quarry(); shareFiends(); come(all); let close = 1e9;
  for (const f of [...fiends]) { if (!f.j) continue; if (f.by) followFiend(f); else stir(f, all); if (f.gone) continue; const w = nearestOf(f.x, f.z, all), d = w ? hypot(w.x - f.x, w.z - f.z) : 0; if (d > 130 || f.mode === 'shrink' && f.age > 4 && d > 12 && !watched(f.x, f.z, all, 1.2)) { banish(f); continue; } if (hypot(f.x - me.x, f.z - me.z) < 130) writhe(f); if (f.mode === 'chase' || f.mode === 'stalk') close = min(close, hypot(f.x - me.x, f.z - me.z) * (f.mode === 'chase' ? 1 : 2)); }
  if (playing && !dying && !travelling && fiends.some(f => f.j && isCaught(f))) getCaught();
  hush -= dt; if (close < 40 && hush < 0) { hush = mix(.42, 1.1, close / 40); const v = .34 * smooth(42, 6, close); Snd.puff(52, v, .12, 1); later(.16, () => Snd.puff(46, v * .7, .12, 1)); } // one's own heart
}
onLeaving(() => { [...fiends].forEach(banish); respite = 25; });
