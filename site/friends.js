// The others: a copy of the climber's body, put in the postures they send, a moment late so that there is a next one to move to.
const friends = new Map();
const LATE = 220, FAR_HEAD = 18, OUT_OF_SIGHT = 480, JUMP = 25, SAME_SPOT = 14;
const DEEDS = { hang: 'climbing', mantle: 'climbing', wallrun: 'running', swim: 'swimming', dead: 'fallen', sit: 'sitting' }, LYING = new Set(['swim', 'dead']);
const NOTHING_WORN = { waist: null, shoulder: null, back: null };

/** Everybody who can be seen here, this one first, paused or not. */
const walkers = () => [me, ...[...friends.values()].filter(f => f.isSeen)];

const farFrom = f => hypot(f.x - me.x, f.z - me.z);
const nearestFriend = () => [...friends.values()].filter(f => f.isSeen).sort((a, b) => farFrom(a) - farFrom(b))[0];

/** Never the yellow of an errand. */
const hueOf = id => wrapTo(.18 + wrapTo(id * .381966, 1) * .89, 1);

/* ---- Coming and going ---- */

function befriend(id, gear = null, turn = 0) {
  if (friends.has(id)) return;
  const f = { id, gear, turn, get away() { return !this.turn; }, x: 0, y: 0, z: 0, vx: 0, vz: 0, sit: 0, yaw: 0, mode: 'loco', isSeen: false, postures: [], arrow: arrowFor(id), grp: put(new THREE.Group(), 0, 0, 0) };
  f.grp.visible = false;
  friends.set(id, f);
  countFriends();
}

function part(f) {
  f.isGone = true;
  friends.delete(f.id);
  f.paint?.dispose();
  drop(f.grp);
  f.arrow.remove();
  countFriends();
}

function countFriends() {
  $('folk').setAttribute('aria-label', `${friends.size} others`);
  offerJoin();
}

/* ---- Arrows towards them ---- */

function arrowFor(id) {
  const svg = $('arrow').content.firstElementChild.cloneNode(true);
  svg.style.color = `hsl(${round(hueOf(id) * 360)} 80% 70%)`;
  $('folk').append(svg);
  return svg;
}

function pointArrow(f) {
  const d = farFrom(f);
  f.arrow.toggleAttribute('hidden', d < SAME_SPOT && abs(f.y - me.y) < SAME_SPOT);
  f.arrow.classList.toggle('away', f.away);
  pointTo(f.arrow, f.x, f.z, mix(1, .7, smooth(60, 1500, d)));
}

/* ---- What comes from them ---- */

function stoodSo(data) {
  const f = friends.get(new DataView(data).getUint32(0, true)), p = readPosture(new DataView(data, 4));
  if (!f || !p) return;

  matchClocks(f, p.sentAt);
  const last = f.postures.at(-1);
  if (last && p.sentAt <= last.sentAt) return;
  if (last && hypot(p.x - last.x, p.y - last.y, p.z - last.z) > JUMP) f.postures.length = 0;
  f.postures.push(p);
  if (f.postures.length > 40) f.postures.shift();
  if (!f.isSeen) firstSeen(f, p);
}

/** The clocks differ by the quickest delivery; that may creep up, as clocks drift. */
function matchClocks(f, sentAt) {
  const slip = performance.now() - sentAt;
  f.slip = min(slip, (f.slip ?? Infinity) + .5);
}

function firstSeen(f, { x, y, z }) {
  Object.assign(f, { x, y, z, isSeen: true });
  offerJoin();
}

/* ---- What they are told of this one ---- */

const sending = { next: 0 };

function showMyself() {
  if (!live || !playing || performance.now() < sending.next) return;
  const [gap, detail] = howOften(nearestFriend());
  sending.next = performance.now() + gap;
  line.send(posture(detail));
}

/** To nobody, only so that Render does not put the server to sleep under a lone walker. */
function howOften(nearest) {
  if (!nearest) return friends.size ? [1000, ONLY_WHERE] : [5000, ONLY_WHERE];
  const d = farFrom(nearest);
  return d < 50 ? [110, WITH_FINGERS] : d < 420 ? [140, WITH_BODY] : [1000, ONLY_WHERE];
}

/** Whoever comes while this one is away sees them as they were left. */
const showLastPosture = () => { if (live) line.send(posture(WITH_FINGERS)); };

/* ---- Every frame ---- */

function seeFriends() {
  mindTheLine();
  tellGear();
  showMyself();
  for (const f of friends.values()) if (f.isSeen) moveFriend(f);
}

function moveFriend(f) {
  const [a, b, k] = posturesNow(f);
  moveAlong(f, a, b, k);
  pointArrow(f);

  f.grp.visible = !!a.loose && farFrom(f) < OUT_OF_SIGHT;
  if (!f.grp.visible) return;
  if (!f.loose) embody(f);
  bendJoints(f, a, b, k);
  dressFor(f, farFrom(f));
}

/** The posture just past, the one to come, and how far it is from the one to the other. */
function posturesNow(f) {
  const { postures } = f, now = performance.now() - f.slip - LATE;
  while (postures.length > 1 && postures[1].sentAt <= now) postures.shift();
  const [a, b = a] = postures;
  return [a, b, a === b ? 0 : clamp((now - a.sentAt) / (b.sentAt - a.sentAt), 0, 1)];
}

function moveAlong(f, a, b, k) {
  const seconds = max(.05, (b.sentAt - a.sentAt) / 1000);
  Object.assign(f, { x: mix(a.x, b.x, k), y: mix(a.y, b.y, k), z: mix(a.z, b.z, k), vx: (b.x - a.x) / seconds, vz: (b.z - a.z) / seconds, mode: a.mode, yaw: b.yaw, sit: +(a.mode === 'sit') });
  shift(f.grp, f.x, f.z);
  f.grp.position.y = f.y;
}

function bendJoints(f, a, b, k) {
  const next = b.loose ? b : a;
  f.loose.forEach((o, i) => {
    o.position.lerpVectors(a.loose[i].at, next.loose[i].at, k);
    o.quaternion.slerpQuaternions(a.loose[i].turn, next.loose[i].turn, k);
  });
  if (!a.turning) return;
  const nextTurning = b.turning ?? a.turning;
  f.turning.forEach((o, i) => o.quaternion.slerpQuaternions(a.turning[i], nextTurning[i], k));
}

function dressFor(f, distance) {
  const isNear = distance < FAR_HEAD;
  for (const o of f.head) o.visible = isNear;
  f.farHead.visible = !isNear;
  if (isNear) blink(f);
  if (distance < 60) f.coat.fit({ chest: f.loose[CHEST], pelvis: f.loose[PELVIS] });
  f.paint.userData.floor.value = f.y + min(...FEET.map(i => f.loose[i].position.y)) - .09;
}

const blink = f => { f.face.morphTargetInfluences[2] = smooth(.12, .02, abs(wrapTo(time + f.id * 1.7, 4.3) - 2)); };

/* ---- A body for each ---- */

function embody(f) {
  const { loose, turning } = joints(), kit = body.figure.climbers.active, copies = new Map(), copyOf = o => copies.get(o);
  f.paint = dress(body.figure.paint());
  for (const o of loose) f.grp.add(copyLimb(o, copies, f.paint));

  Object.assign(f, { loose: loose.map(copyOf), turning: turning.map(copyOf), meshes: kit.meshes.map(copyOf), face: copyOf(kit.face), head: [kit.face, kit.hair, kit.tail, ...kit.eyes].map(copyOf) });
  f.farHead = shaded(new THREE.Mesh(farHead(), M.thing));
  f.loose[SKULL].add(f.farHead);
  ownClothes(f, kit);
  equip(f);
}

const shaded = m => { castsIn(m, 0, 1).castShadow = m.receiveShadow = true; return m; };

/** Not what is in the hands, nor the clothes of the rig's plain figure. */
const isWorn = o => skins.includes(o) && !body.figure.climbers.classic.includes(o);

function copyLimb(o, copies, paint) {
  const copy = o.isMesh ? copyMesh(o, paint) : new THREE.Group();
  copy.rotation.order = o.rotation.order;
  copy.position.copy(o.position);
  copy.quaternion.copy(o.quaternion);
  copy.scale.copy(o.scale);
  copies.set(o, copy);
  for (const c of o.children) if (c.isMesh ? isWorn(c) : c.isGroup) copy.add(copyLimb(c, copies, paint));
  return copy;
}

function copyMesh(o, paint) {
  const copy = shaded(new THREE.Mesh(o.geometry, body.figure.climbers.active.meshes.includes(o) ? paint : o.material));
  o.geometry.userData.shared = true;
  copy.name = o.name;
  return copy;
}

/** Straps show what they carry; and the coat bends with their waist, and is of their colour. */
function ownClothes(f, kit) {
  for (const m of f.meshes) {
    const part = m.name.split('/')[1];
    if (STRAPS[part]) ownStraps(m, part === 'shell' ? ['position', 'normal', 'color'] : []);
    if (part === 'shell') ownCoat(f, m, kit.jacket);
  }
}

function ownStraps(m, owned) {
  const { geometry: was } = m;
  m.geometry = twin(was, Object.fromEntries(owned.map(k => [k, was.attributes[k].clone()])));
  m.geometry.userData.all = was.userData.all ||= was.index.array.slice();
}

function ownCoat(f, m, jacket) {
  m.frustumCulled = false; // its bounds would be those of a coat that hangs straight
  dye(m.geometry.attributes.color.array, hueOf(f.id));
  f.coat = Object.assign(Object.create(Object.getPrototypeOf(jacket)), jacket, { geometry: m.geometry });
}

function dye(rgb, hue) {
  const c = new Color(), hsl = {};
  for (let i = 0; i < rgb.length; i += 3) {
    c.fromArray(rgb, i).getHSL(hsl);
    c.setHSL(hue, clamp(hsl.s, .3, .62), hsl.l).toArray(rgb, i);
  }
}

/** A head is most of the body's triangles, and from FAR_HEAD metres a few dots high. */
const farHead = once(() => {
  const face = paintedBall(.094, .012, -.022, 0xf6cbb1), hair = paintedBall(.108, .034, .018, 0x9a3812);
  const both = k => Float32Array.from([...face[k], ...hair[k]]);
  const g = madeGeom({ pos: both('pos'), nor: both('nor'), col: both('col'), glow: new Float32Array(both('pos').length / 3), ball: [0, .03, 0, .15] });
  g.userData.shared = true;
  return g;
});

function paintedBall(radius, y, z, hex) {
  const { position, normal } = new THREE.SphereGeometry(radius, 12, 9).toNonIndexed().translate(0, y, z).attributes, { r, g, b } = new Color(hex);
  return { pos: position.array, nor: normal.array, col: Array.from({ length: position.count }, () => [r, g, b]).flat() };
}

/* ---- What they carry ---- */

const isLook = l => Array.isArray(l) && l.length === 3 && l.every(Number.isInteger);
const gearing = every(.5);
let gearTold = '';

function tellGear() {
  if (!live || !gearing()) return;
  const id = inHand(), { waist, shoulder, back } = bag.worn, gear = [id, bag.looks[id] ?? null, job?.look ?? null, waist, shoulder, back];
  if (JSON.stringify(gear) === gearTold) return;
  gearTold = JSON.stringify(gear);
  tell('gear', gear);
}

async function equip(f) {
  if (!f.loose) return;
  const [id, look, parcelLook, ...worn] = f.gear ?? [], [waist, shoulder, back] = worn.map(v => isIndex(v, WEAR) ? v : null);
  strapOn(f.meshes, f.gear ? { waist, shoulder, back } : NOTHING_WORN);

  const asked = f.gear;
  const [tool, load] = await Promise.all([isIndex(id, TOOLS) && isLook(look) && giftMesh(id, look), isLook(parcelLook) && giftMesh(WRAPPED, parcelLook)]);
  if (f.isGone || f.gear !== asked) return;
  f.held?.forEach(m => m.removeFromParent());
  f.held = [tool, load].filter(Boolean).map(shaded);
  if (tool) f.loose[RIGHT_HAND].add(inGrip(tool));
  if (load) f.loose[LEFT_HAND].add(underArm(load));
}

/* ---- Looked at ---- */

const deedOf = f => f.away ? 'away' : DEEDS[f.mode] || (hypot(f.vx, f.vz) > .3 ? 'walking' : 'standing');

function rayFriends() {
  for (const f of friends.values()) {
    if (!f.grp.visible) continue;
    const reach_ = .3 + .002 * farFrom(f), at = (LYING.has(f.mode) ? [.4] : [.4, 1, 1.55]).map(up => near(f.x, f.y + up, f.z, reach_)).filter(t => t > 0);
    if (at.length) found(min(...at), 'person', deedOf(f));
  }
}
