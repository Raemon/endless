// The others, as they are seen. Each sends how their own body stands, joint by joint, some times a second; here a copy of the climber's body is
// put in those postures, a moment late, so that there is always a next one to move towards. So hands lie on the very holds they were laid on.

/** The joints that are sent: those that hang from nothing, with where they are, and those that only turn on another. In the same order for everybody. */
const joints = (() => {
  let all = null; return () => {
    if (all) return all; const { body: B, hands: H, climbers } = body.figure, kit = climbers.active, turning = [];
    for (const h of H.hands) h.inner.traverse(o => { if (o.isGroup && o !== h.inner) turning.push(o); });
    return all = { loose: [B.chest, B.pelvis, B.head, ...B.legs.flatMap(g => [g.thigh, g.shin, g.foot]), ...H.hands.flatMap(h => [h.hand, h.fore, h.upper])], turning: [...turning, kit.tail, kit.sash, kit.rack, kit.pack, kit.neck, ...kit.legs.flatMap(l => [l.thigh, l.shin])] };
  };
})();
const MODES = ['loco', 'hang', 'mantle', 'wallrun', 'swim', 'dead', 'sit'], DEEDS = { hang: 'climbing', mantle: 'climbing', wallrun: 'running', swim: 'swimming', dead: 'fallen', sit: 'sitting' };

/* ---- A posture as bytes: when, where, doing what; then the loose joints, then the turning ones, if anyone is near enough to see them ---- */
const HEAD = 30, LOOSE = 10, TURN = 4, ROOT2 = Math.SQRT1_2;
/** A turn in four bytes: the largest of its four parts is left out, and the others say what it was. */
function packTurn(v, at, { x, y, z, w }) { const q = [x, y, z, w]; let big = 0; for (let i = 1; i < 4; i++) if (abs(q[i]) > abs(q[big])) big = i; const s = q[big] < 0 ? -1 : 1; let bits = big; for (let i = 0; i < 4; i++) if (i !== big) bits = bits * 1024 + clamp(round((q[i] * s / ROOT2 + 1) * 511.5), 0, 1023); v.setUint32(at, bits); }
function unpackTurn(v, at, out) { let bits = v.getUint32(at), sum = 0; const big = bits >>> 30, q = [0, 0, 0, 0]; for (let i = 3; i >= 0; i--) if (i !== big) { q[i] = ((bits & 1023) / 511.5 - 1) * ROOT2; bits >>>= 10; sum += q[i] * q[i]; } q[big] = sqrt(max(0, 1 - sum)); return out.set(...q); }
const spotNow = new Vector3(), turnNow = new THREE.Quaternion();
/** How they stand now; `detail` is 0 for only where, 1 for the body, 2 for the fingers too. */
function posture(detail) {
  const { loose, turning } = joints(), p = limb.pos, v = new DataView(new ArrayBuffer(HEAD + (detail > 0 ? loose.length * LOOSE : 0) + (detail > 1 ? turning.length * TURN : 0)));
  v.setFloat64(0, p.x); v.setFloat64(8, p.y); v.setFloat64(16, p.z); v.setUint32(24, performance.now()); v.setUint8(28, MODES.indexOf(me.sit ? 'sit' : limb.mode)); v.setUint8(29, detail); let at = HEAD;
  if (detail > 0) for (const o of loose) { const root = loose.indexOf(o) < 9 ? body.figure.body.root : body.figure.hands.root; spotNow.copy(o.position).applyQuaternion(root.quaternion).add(root.position); [spotNow.x - p.x, spotNow.y - p.y, spotNow.z - p.z].forEach((d, i) => v.setInt16(at + i * 2, clamp(round(d * 2000), -32767, 32767))); packTurn(v, at + 6, turnNow.copy(root.quaternion).multiply(o.quaternion)); at += LOOSE; }
  if (detail > 1) for (const o of turning) { packTurn(v, at, o.quaternion); at += TURN; }
  return v.buffer;
}
/** Someone's posture has come, with their number in front. */
function stoodSo(data) {
  const f = friends.get(new DataView(data).getUint32(0, true)); if (!f || data.byteLength < 4 + HEAD) return; const v = new DataView(data, 4), detail = v.getUint8(29), { loose, turning } = joints(); if (v.byteLength !== HEAD + (detail > 0 ? loose.length * LOOSE : 0) + (detail > 1 ? turning.length * TURN : 0)) return;
  const s = { t: v.getUint32(24), x: v.getFloat64(0), y: v.getFloat64(8), z: v.getFloat64(16), mode: MODES[v.getUint8(28)], at: null, turns: null, bends: null }; if (![s.x, s.y, s.z].every(Number.isFinite)) return; let at = HEAD;
  if (detail > 0) { s.at = []; s.turns = []; for (let i = 0; i < loose.length; i++, at += LOOSE) { s.at.push(new Vector3(v.getInt16(at), v.getInt16(at + 2), v.getInt16(at + 4)).divideScalar(2000)); s.turns.push(unpackTurn(v, at + 6, new THREE.Quaternion())); } }
  if (detail > 1) { s.bends = []; for (let i = 0; i < turning.length; i++, at += TURN) s.bends.push(unpackTurn(v, at, new THREE.Quaternion())); }
  const slip = performance.now() - s.t; f.slip = f.slip === undefined || abs(slip - f.slip) > 5000 ? slip : min(slip, f.slip + .5); // how far apart the two clocks are, going by the quickest that came
  const last = f.snaps[f.snaps.length - 1]; if (last && s.t < last.t && last.t - s.t < 5000) return; if (last && (s.t < last.t || hypot(s.x - last.x, s.y - last.y, s.z - last.z) > 25)) f.snaps.length = 0; f.snaps.push(s); if (f.snaps.length > 40) f.snaps.shift();
  if (f.snaps.length === 1) { Object.assign(f, { x: s.x, y: s.y, z: s.z, seen: true }); offerJoin(); }
}

/* ---- A body for each ---- */
/** Seen from here on, a head is a few dots high, and this one has a thousandth of the triangles. */
const FAR_HEAD = 18, farHead = (() => { let g = null; return () => { if (g) return g; const at = [], nor = [], col = [], c = new Color(); for (const [r, y, z, hex] of [[.094, .012, -.022, 0xf6cbb1], [.108, .034, .018, 0x9a3812]]) { const s = new THREE.SphereGeometry(r, 12, 9).toNonIndexed(); s.translate(0, y, z); at.push(...s.attributes.position.array); nor.push(...s.attributes.normal.array); c.set(hex); for (let i = 0; i < s.attributes.position.count; i++) col.push(c.r, c.g, c.b); } g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(at, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(nor, 3)); g.setAttribute('color3', new THREE.Float32BufferAttribute(col, 3)); g.setAttribute('glow', new THREE.BufferAttribute(new Float32Array(at.length / 3), 1)); g.userData.shared = true; return g; }; })();
const bare = { waist: null, shoulder: null, back: null }, hueOf = id => wrapTo(id * .381966 + .02, 1);
function embody(f) {
  const { figure } = body, { climbers } = figure, kit = climbers.active, classic = new Set(climbers.classic), ours = new Set(skins.filter(o => !classic.has(o))), kitted = new Set(kit.meshes), of = new Map(), { loose, turning } = joints(), paint = f.paint = dress(figure.paint());
  const copy = (o, to) => { for (const c of o.children) { if (c.isMesh ? !ours.has(c) : !c.isGroup) continue; const n = c.isMesh ? new THREE.Mesh(c.geometry, kitted.has(c) ? paint : c.material) : new THREE.Group(); n.name = c.name; n.rotation.order = c.rotation.order; n.position.copy(c.position); n.quaternion.copy(c.quaternion); n.scale.copy(c.scale); of.set(c, n); if (c.isMesh) { c.geometry.userData.shared = true; castsIn(n, 0, 1).castShadow = n.receiveShadow = true; } to.add(n); copy(c, n); } };
  for (const o of loose) { const g = new THREE.Group(); g.scale.copy(o.scale); of.set(o, g); f.grp.add(g); copy(o, g); }
  f.loose = loose.map(o => of.get(o)); f.turning = turning.map(o => of.get(o)); f.meshes = kit.meshes.map(o => of.get(o)); f.face = of.get(kit.face); f.head = [kit.face, kit.hair, kit.tail, ...kit.eyes].map(o => of.get(o)); f.far = castsIn(new THREE.Mesh(farHead(), M.thing), 0, 1); f.far.castShadow = f.far.receiveShadow = true; f.loose[2].add(f.far);
  // the coat bends with the waist, and is of their own colour; straps show only what they carry
  for (const m of f.meshes) { const part = m.name.split('/')[1]; if (!STRAPS[part]) continue; const was = m.geometry, own = {}; for (const k of part === 'shell' ? ['position', 'normal', 'color'] : []) own[k] = was.attributes[k].clone(); m.geometry = twin(was, own); m.geometry.userData.all = was.userData.all ||= was.index.array.slice(); if (part === 'shell') { dye(own.color, hueOf(f.id)); f.coat = Object.assign(Object.create(Object.getPrototypeOf(kit.jacket)), kit.jacket, { geometry: m.geometry }); m.frustumCulled = false; } }
  strapOn(f.meshes, bare); if (f.gear) equip(f);
}
/** Turns a cloth to another hue, keeping its light and shade. */
function dye({ array: a }, hue) { const c = new Color(), hsl = {}; for (let i = 0; i < a.length; i += 3) { c.setRGB(a[i], a[i + 1], a[i + 2]).getHSL(hsl); c.setHSL(hue, clamp(hsl.s, .3, .62), hsl.l); a[i] = c.r; a[i + 1] = c.g; a[i + 2] = c.b; } }

/* ---- What they carry ---- */
const isLook = l => Array.isArray(l) && l.length === 3 && l.every(Number.isInteger), gearNow = () => { const id = inHand(); return [id, bag.looks[id] ?? null, job?.look ?? null, bag.worn.waist, bag.worn.shoulder, bag.worn.back]; };
let gearTold = ''; const gearing = every(.5); function tellGear() { if (!live || !gearing()) return; const g = gearNow(), s = JSON.stringify(g); if (s === gearTold) return; gearTold = s; tell('gear', g); }
async function equip(f) {
  if (!f.loose) return; const n = f.dressed = (f.dressed || 0) + 1, [id, look, wrapped, waist, shoulder, back] = f.gear, worn = v => Number.isInteger(v) && v >= 0 && v < WEAR.length ? v : null; strapOn(f.meshes, { waist: worn(waist), shoulder: worn(shoulder), back: worn(back) });
  const [tool, load] = await Promise.all([Number.isInteger(id) && id >= 0 && id < TOOLS.length && isLook(look) ? giftMesh(id, look) : null, isLook(wrapped) ? giftMesh(WRAPPED, wrapped) : null]); if (n !== f.dressed || f.gone) return; f.held?.forEach(m => m.removeFromParent()); f.held = [tool, load].filter(Boolean);
  if (tool) { tool.scale.setScalar(.2); tool.position.set(0, -.045, -.1); tool.rotation.set(-1.2, 0, 0); f.loose[12].add(tool); } if (load) { load.scale.setScalar(.7); load.position.set(0, -.2, 0); f.loose[9].add(load); } for (const m of f.held) castsIn(m, 0, 1).castShadow = true;
}

/* ---- Coming, going, and every frame ---- */
function befriended(id, gear = null, away = true) { if (friends.has(id)) return; const f = { id, gear, away, snaps: [], x: 0, y: 0, z: 0, vx: 0, vz: 0, sit: 0, mode: 'loco', seen: false, grp: put(new THREE.Group(), 0, 0, 0) }; f.grp.visible = false; friends.set(id, f); f.arrow = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); f.arrow.setAttribute('viewBox', '0 0 18 18'); f.arrow.innerHTML = '<path d="M9 1 15 16 9 12.5 3 16Z"/>'; f.arrow.style.fill = `hsl(${round(hueOf(id) * 360)} 75% 68%)`; f.arrow.style.display = 'none'; $('folk').append(f.arrow); offerJoin(); }
function parted(f) { f.gone = true; friends.delete(f.id); f.paint?.dispose(); drop(f.grp); f.arrow.remove(); offerJoin(); }
/** Everybody who walks here, this one first: what startles an animal, or stands in the way. */
const walkers = () => { const all = [me]; for (const f of friends.values()) if (f.seen && !f.away) all.push(f); return all; };
/** Behind the newest posture by so many milliseconds. */
const LAG = 170, sending = { next: 0 };
function befriend() {
  tellGear(); if (live && playing && performance.now() >= sending.next) { let d = Infinity; for (const f of friends.values()) if (f.seen) d = min(d, hypot(f.x - me.x, f.z - me.z)); const [gap, detail] = d < 50 ? [75, 2] : d < 420 ? [120, 1] : friends.size ? [900, 0] : [5000, 0]; sending.next = performance.now() + gap; line.send(posture(detail)); }
  for (const f of friends.values()) if (f.seen) stand(f);
}
function stand(f) {
  const { snaps } = f, now = performance.now() - f.slip - LAG; while (snaps.length > 1 && snaps[1].t <= now) snaps.shift(); const a = snaps[0], b = snaps[1] || a, k = b === a ? 0 : clamp((now - a.t) / (b.t - a.t), 0, 1), px = f.x, pz = f.z;
  f.x = mix(a.x, b.x, k); f.y = mix(a.y, b.y, k); f.z = mix(a.z, b.z, k); f.mode = a.mode; f.sit = a.mode === 'sit' ? 1 : 0; const v = hypot(b.x - a.x, b.z - a.z) / max(.05, (b.t - a.t) / 1000); f.vx = b === a ? 0 : (b.x - a.x) / max(1e-3, hypot(b.x - a.x, b.z - a.z)) * v; f.vz = b === a ? 0 : (b.z - a.z) / max(1e-3, hypot(b.x - a.x, b.z - a.z)) * v;
  const d = hypot(f.x - me.x, f.z - me.z), up = f.y - me.y; f.arrow.style.display = d > 14 || abs(up) > 14 ? '' : 'none'; f.arrow.style.opacity = f.away ? .35 : mix(1, .6, smooth(60, 1500, d)); f.arrow.style.transform = `rotate(${atan2(f.x - me.x, me.z - f.z) + me.yaw}rad)`;
  if (!a.at || d > 480) { f.grp.visible = false; return; } if (!f.loose) embody(f); f.grp.visible = true; shift(f.grp, f.x, f.z); f.grp.position.y = f.y;
  const c = b.at ? b : a; f.loose.forEach((o, i) => { o.position.lerpVectors(a.at[i], c.at[i], k); o.quaternion.slerpQuaternions(a.turns[i], c.turns[i], k); }); if (a.bends) { const e = c.bends || a.bends; f.turning.forEach((o, i) => { o.quaternion.slerpQuaternions(a.bends[i], e[i], k); }); }
  const near = d < FAR_HEAD; for (const o of f.head) o.visible = near; f.far.visible = !near; if (near) f.face.morphTargetInfluences[2] = smooth(.12, .02, abs(wrapTo(time + f.id * 1.7, 4.3) - 2)); if (d < 60) f.coat.fit({ chest: f.loose[0], pelvis: f.loose[1] });
  f.paint.userData.floor.value = min(f.loose[5].position.y, f.loose[8].position.y) + f.y - .09;
}
