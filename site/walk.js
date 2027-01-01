// The walk itself: the climber moves the body and the eye; this tells them what is asked for and what is underfoot, and listens to what comes of it.
const key = {}, stick = { x: 0, y: 0 }, press = { jump: false, crouch: false, letGo: false, hands: [false, false] }; let quake = 0, indoors = false; const roofing = every(.35);
const underfoot = (x, z, y) => {
  let g = groundH(x, z); if (has(FLOATS)) { const l = waterH(x, z); if (l > g && y > l - .4) g = l + .02; }
  for (const t of stalks) if (!t.dead && hypot(x - t.sol.x, z - t.sol.z) < t.sol.a && y > t.sol.y1 - 3) g = max(g, t.sol.y1);
  for (const b of beasts) if (b.surf > g && y > b.surf - 1.2 && hypot(b.x - x, b.z - z) < b.r) g = b.surf; return g; };
const body = new Climb.Walk(underfoot, (x, z) => has(FLOATS) ? -999 : waterH(x, z)), ground = body.ground, limb = body.climber, was = { x: 0, z: 0 }; put(body.body, 0, 0, 0);
Object.defineProperties(me, { yaw: { get: () => body.view.yaw, set: v => { body.view.yaw = v; } }, pitch: { get: () => body.view.pitch, set: v => { body.view.pitch = clamp(v, -1.5, 1.5); } } });
const place = (x, y, z) => { me.x = was.x = x; me.y = y; me.z = was.z = z; me.vx = me.vy = me.vz = 0; body.put(x, y, z); };
const rest = { x: 0, z: 0 }, restAt = (x, z) => { rest.x = x; rest.z = z; };
/** Keeps them from going further into a trunk or a boulder; and if they came into it from above, as off the slope it lies on, they slide out of it this fast. */
const EASED_OUT = 1.5, offTrunk = (nx, nz, by, foot, top) => { const p = limb.pos, into = (me.x - p.x) * nx + (me.z - p.z) * nz; by = min(by, max(0, into) + EASED_OUT * dt); if (p.y < top - .3 && p.y + 1.6 > foot) body.push(nx * by, nz * by); };
/** Whether the rock has come that is about a body in a cave, as far as a frame may take it and over its head: where it has not, the hill is still solid. */
const ALL_ROUND = [[0, 0], [.8, 0], [-.8, 0], [0, .8], [0, -.8]].flatMap(([a, b]) => [-1, .1, 1.8].map(up => [a, up, b])), standsFirm = () => ALL_ROUND.every(([a, up, b]) => Rocks.isFirm(me.x + a, me.y + up, me.z + b));
/** For how long they have been held still because the floor under them has not come; and when to give up on it, and set them down where they last rested. */
let heldFor = 0; const LONGEST_HELD = 8;
let dying = 0; const safe = { x: 0, y: 0, z: 0 }; // where they last stood: what is saved, so nobody comes back in mid-air
function stride() {
  if (limb.mode === 'dead') { if (!dying) fallen(); }
  if (me.x !== was.x || me.z !== was.z) { body.carry(me.x - was.x, me.z - was.z); } // carried, on something's back
  let fx = (key.KeyD || key.ArrowRight ? 1 : 0) - (key.KeyA || key.ArrowLeft ? 1 : 0) + stick.x, fz = (key.KeyW || key.ArrowUp ? 1 : 0) - (key.KeyS || key.ArrowDown ? 1 : 0) - stick.y; const l = hypot(fx, fz); if (l > 1) { fx /= l; fz /= l; } if (l > .15 || press.jump || limb.mode === 'hang') me.sit = 0;
  const run = !!(key.ShiftLeft || key.ShiftRight) || hypot(stick.x, stick.y) > .93, crouch = !!(key.KeyC || key.ControlLeft || key.ControlRight || key.crouch);
  Climb.TUNE.runSpeed = has(GREAVES) ? 15 : 6.2; const glide = has(FEATHER) && !limb.onGround && limb.mode === 'loco' && key.Space && limb.vel.y < 0; if (glide) { limb.vel.y = max(limb.vel.y, -2.3); const k = 1 - exp(-dt * 1.4); limb.vel.x = mix(limb.vel.x, -sin(me.yaw) * 13, k); limb.vel.z = mix(limb.vel.z, -cos(me.yaw) * 13, k); }
  if (isUnderground() && !standsFirm()) { heldFor += dt; if (heldFor > LONGEST_HELD) { heldFor = 0; travel(rest.x, rest.z, true); } return; } heldFor = 0;
  body.advance({ forward: fz, right: fx, run, jump: !!key.Space, crouch, pressed: { ...press, hands: [...press.hands] } }, dt, cam.aspect); press.jump = press.crouch = press.letGo = false; press.hands = [false, false];
  const p = limb.pos; if (limb.mode === 'loco' && !limb.crouched) bumped(p, .3, offTrunk);
  if (limb.onGround || limb.mode === 'swim') Object.assign(safe, { x: p.x, y: p.y, z: p.z });
  me.x = was.x = p.x; me.y = p.y; me.z = was.z = p.z; me.vx = limb.vel.x; me.vy = limb.vel.y; me.vz = limb.vel.z; me.water = limb.mode === 'swim'; me.lake = waterH(me.x, me.z); me.wade = !has(FLOATS) && me.lake > me.y + .05;
  if (me.wade && me.lake > me.y + .3 && W.here) { const q = min(1, (me.lake - me.y) * 1.1) * 2.6; body.push(W.here.fx * q * dt, W.here.fz * q * dt); me.x = was.x = p.x; me.z = was.z = p.z; }
  let ride = null; if (limb.onGround) for (const b of beasts) if (abs(b.surf - me.y) < .15 && hypot(b.x - me.x, b.z - me.z) < b.r) ride = b; me.ride = ride;
  for (const e of body.events.splice(0)) heard(e); const scree = hypot(limb.scree.x, limb.scree.z); if (scree > .6 && random() < dt * 14) Snd.puff(300 + random() * 500, .08 * min(1, scree / 3), .16, 1.5);
  if (roofing()) { indoors = limb.mode !== 'dead' && [[0, 0], [.5, .4], [-.4, .5]].every(([a, b]) => ground.query(me.x + a - .05, me.y + 1.9, me.z + b - .05, me.x + a + .05, me.y + 14, me.z + b + .05, []).length > 0); }
  jets();
}
/** Geysers, which throw up whoever stands on them. */
function jets() {
  for (const s of sites.values()) if (s.jets) s.jets.forEach((j, i) => { const v = s.vents[i], c = (time + i * 2.7) % v[3], up = c < 1.3 ? sin(c / 1.3 * PI) : 0, h = up * v[2] * .75; j.tick(max(.1, h), 2.2, up * .8, 1.1); const d = hypot(s.x + v[0] - me.x, s.z + v[1] - me.z); if (c < dt * 1.5 && d < 90) Snd.puff(500, .3 * (1 - d / 90), 1.3, .5, 1800); if (c < .5 && d < 1.3 && me.y < s.y + 1.5) { limb.vel.y = v[2]; limb.onGround = limb.jumping = false; me.sit = 0; } });
}
/** In a cave. */
const isUnderground = () => me.y < groundH(me.x, me.z) - 1.5;
const onRock = () => me.y > groundH(me.x, me.z) + .05;
function footfall(run) { const h = W.here; Snd.step(me.wade || me.water, run ? 1 : 0, onRock() || isUnderground() || h && h.slope > .7 ? 'rock' : W.frost > .5 || (h && h.temp < .12) ? 'snow' : pal[4].r > .4 && moodNow.m < .2 ? 'sand' : 'grass'); }
function heard(e) {
  const t = e.type; if (t === 'step') footfall(e.speed > 4); else if (t === 'grab') { Snd.puff(e.cls === 2 ? 420 : 900, .17, .07, 2.5); } else if (t === 'release' && !e.quiet) Snd.puff(1500, .05, .05, 4); else if (t === 'land' && e.v > 5) { Snd.puff(140, min(.4, e.v * .02), .25); quake = max(quake, e.hard ? .5 : 0); }
  else if (t === 'mantle') Snd.puff(500, .13, .22, 1.5); else if (t === 'slip') Snd.puff(1100, .16, .3, 1); else if (t === 'exhaust') Snd.puff(260, .2, .3, 1); else if (t === 'lastHand') Snd.puff(1700, .09, .04, 4); else if (t === 'splash') Snd.puff(500, .4, .7, .5); else if (t === 'stroke') Snd.puff(700, .12, .3, 1); else if (t === 'kick' || t === 'wallJump' || t === 'wallrunStart') Snd.puff(300, .16, .1, 2);
}

/* ---- The end of a long fall ---- */
async function fallen() {
  dying = 1; Snd.puff(90, .6, .5, .7); quake = 1; await until(.5); fade(true, '#0a0807', 1.6); await until(1.9);
  job = null; aiming.now(); if (!live) day = wood ? nextDawn(day) : day + .22; await travel(rest.x, rest.z, true); dying = 0; pips();
}

/** How much of the way from a spot to a hold lies behind rock that is drawn, in metres; of what is `among`, if that is given. */
const rockBefore = ({ x, y, z }, q, among) => { const OFF = .03, dx = q.x + q.nx * OFF - x, dy = q.y + OFF - y, dz = q.z + q.nz * OFF - z, far = hypot(dx, dy, dz) || 1; return far - Rocks.along({ x, y, z, dx: dx / far, dy: dy / far, dz: dz / far, t: far }, among); };
/** What is drawn about where they look from, gathered anew once that has moved a little or the hold is further off, and now and then: stones may still be coming. */
let inReach = { x: 1e9, y: 0, z: 0, r: 0, at: 0, rock: [] };
const rockInReach = ({ x, y, z }, far) => { const ARMS = 2.6, MOVED = .3, moved = hypot(x - inReach.x, y - inReach.y, z - inReach.z); if (moved > MOVED || moved + far > inReach.r || floor(time) !== inReach.at) { const r = max(ARMS, far + MOVED); inReach = { x, y, z, r, at: floor(time), rock: Rocks.about(x, y, z, r) }; } return inReach.rock; };
/** A little may be in the way: fingers go over an edge, and holds are not quite where they are drawn. */
const HIDES = .08; ground.isHidden = (from, q) => rockBefore(from, q, rockInReach(from, hypot(q.x - from.x, q.y - from.y, q.z - from.z))) > HIDES;

/** Where a free hand would take hold, or would if it reached so far (half as clear): a thin strip folded over the very edge, as it is drawn. And how long the hands have left. */
const markShape = (() => { const g = new THREE.BufferGeometry(), at = [], face = (...q) => { for (const i of [0, 1, 2, 0, 2, 3]) at.push(...q[i]); }, l = .5, back = -.024, down = -.015, o = .003; // along x, up y, out from the rock z
  face([-l, o, o], [l, o, o], [l, o, back], [-l, o, back]); face([-l, down, o], [l, down, o], [l, o, o], [-l, o, o]); g.setAttribute('position', new THREE.Float32BufferAttribute(at, 3)); return g; })();
const IN_REACH = .85, HOLD = new Color(3, 1.9, .5), TIPS_ONLY = new Color(3, .55, .25); // an edge with room for fingertips only will not be held for long
const gripMarks = [0, 1].map(() => { const m = new THREE.Mesh(markShape, new THREE.MeshBasicMaterial({ color: HOLD.clone(), transparent: true, side: 2, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -8 })); m.renderOrder = 9; m.visible = false; put(m, 0, 0, 0); m.userData.on = ''; return m; });
/** The edge a hold is on, felt for on what is drawn, as far as a few fingers' breadth to either side: from where to where, and which way the rock faces. */
function edgeOf(q) {
  const { sides } = q.L.box, { nx, nz } = Climb.facing(q.L), half = min(.055, (q.L.hi - q.L.lo) / 2), OUT = .16, OVER = .1, rock = sides && Rocks.about(q.x, q.y, q.z, .26);
  const at = [-half, 0, half].map(a => [q.x + nz * a, q.y, q.z - nx * a]); if (!sides) return { ends: [at[0], at[2]], nx, nz }; // what people build is drawn just as it is held
  const felt = at.map(([x, y, z]) => {
    const k = Rocks.along({ x: x + nx * OUT, y: y - .025, z: z + nz * OUT, dx: -nx, dy: 0, dz: -nz, t: .36 }, rock); if (k >= .36) return null; const f = OUT - k;
    const d = Rocks.along({ x: x + nx * (f - .012), y: y + OVER, z: z + nz * (f - .012), dx: 0, dy: -1, dz: 0, t: .2 }, rock); return d < .2 ? [x + nx * f, y + OVER - d, z + nz * f] : null;
  }).filter(Boolean);
  if (!felt.length) return { ends: [at[0], at[2]], nx, nz }; const far = (p, o) => hypot(p[0] - o[0], p[1] - o[1], p[2] - o[2]), mid = felt[felt.length >> 1], near = felt.filter(p => far(p, mid) < half * 1.5); // the rest are on another stone
  if (near.length > 1) return { ends: [near[0], near[near.length - 1]], nx, nz }; const w = half * .35; return { ends: [-w, w].map(a => [mid[0] + nz * a, mid[1], mid[2] - nx * a]), nx, nz };
}
const markX = new Vector3(), markY = new Vector3(), markZ = new Vector3(), markTurn = new Matrix4();
function layMark(m, q) {
  const on = [q.x, q.y, q.z].map(v => v.toFixed(2)) + '|' + floor(time); if (on === m.userData.on) return; m.userData.on = on; // stones may still be coming
  const { ends: [a, b], nx, nz } = edgeOf(q); markX.set(b[0] - a[0], b[1] - a[1], b[2] - a[2]); const long = markX.length() || .1; markX.divideScalar(long); markZ.set(nx, 0, nz); markY.crossVectors(markZ, markX).normalize(); markZ.crossVectors(markX, markY); m.quaternion.setFromRotationMatrix(markTurn.makeBasis(markX, markY, markZ)); m.scale.set(long, 1, 1); shift(m, (a[0] + b[0]) / 2, (a[2] + b[2]) / 2); m.position.y = (a[1] + b[1]) / 2;
}
function grips() {
  { const h = playing && !bird && !travelling ? body.holds() : []; gripMarks.forEach((m, i) => { const q = h.find(o => o.hand === i); m.visible = !!q; if (q) { layMark(m, q); m.material.opacity = q.isTooFar ? IN_REACH / 2 : IN_REACH; m.material.color.copy(Climb.isCrimp(q) ? TIPS_ONLY : HOLD); } }); }
  const k = limb.stamina, e = $('grip'); e.style.opacity = limb.mode === 'hang' || k < .98 ? 1 : 0; e.firstChild.style.transform = `scaleX(${k})`; e.classList.toggle('low', k < .25);
}
