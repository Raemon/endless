// What comes out of the dark in a haunted world, and hunts. The generator makes each from a number (gen/src/horrors.rs).
// What changes about one is plain: x, z, dir, sp (speed), mode, t (how long yet) and after (whose id). hordes.js tells it to others.
const fiends = [], emerging = every(4, 6);
const MOST_NEAR = 8, MOST_MINDED = 9, NEAREST = 28, OUT_OF_MIND = 130;

/** How long yet nothing comes: nobody should be hunted from the moment they arrive. */
let respite = 20;

const ABOUT = { lurk: 'still', stalk: 'closer', chase: 'running', strike: 'here', seize: 'here', shrink: 'shrinking' };
const HUNTING = new Set(['chase', 'strike', 'seize']);

const farOff = (a, b) => hypot(a.x - b.x, a.z - b.z);
const wayFrom = (a, b) => atan2(b.x - a.x, b.z - a.z);

/* ---- Whom they are after ---- */

const isPrey = w => w === me ? !dying : !w.away && w.mode !== 'dead';
const quarry = () => playing && !travelling ? walkers().filter(isPrey) : [];

function nearestTo(f, all) {
  let best = null, least = Infinity;
  for (const w of all) {
    const d = farOff(f, w);
    if (d < least) { least = d; best = w; }
  }
  return best;
}

const isWatchedBy = (f, w, wide = .75) => abs(angTo(w.yaw, wayFrom(f, w))) < wide;

/** Whether nothing solid stands between it and somebody. */
function canReach(f, w) {
  const y = f.y + min(f.j.tall * .5, 1.2);
  return ground.raycast(f.x, y, f.z, w.x - f.x, w.y + 1 - y, w.z - f.z) >= 1;
}

/* ---- Coming and going ---- */

function come(all) {
  if (!all.includes(me)) return;
  respite -= dt;
  if (respite > 0 || !emerging()) return;
  const menace = menaceAt(me.x, me.z);
  emerging.after((3 + random() * 5) * (1 - .65 * menace));
  if (isCrowded(menace)) return;
  const spot = scout(10, me.x, me.z, NEAREST + 2, 45, q => isOpen(q, .2, .9) && darkAt(q.x, q.z) > DARK && all.every(w => farOff(w, q) > NEAREST));
  if (spot) spawn(numbered(greatness(menaceAt(spot.x, spot.z))), spot.x, spot.z);
}

const isCrowdedBy = (n, menace) => n >= min(MOST_NEAR, round(1.5 + 7 * menace ** 1.3));

function isCrowded(menace) {
  return isCrowdedBy(fiends.filter(f => farOff(f, me) < 110).length, menace) || fiends.filter(f => !f.by).length >= MOST_MINDED;
}

/** Mostly small at first and at the edge; there and then none is of the greatest. */
const greatness = menace => random() ** mix(1.9, .7, menace) * mix(.55, 1, menace);
const numbered = great => floor(random() * 4e6) * 1000 + round(clamp(great, 0, 1) * 999);

function spawn(seed, x, z) {
  const f = { seed, x, z, y: farH(x, z), dir: random() * 6.28, sp: 0, mode: 'lurk', t: 2 + random() * 5, gait: 0, age: 0, wits: seed / 1000 % 1 * 7.7 % 1, patience: 0 };
  fiends.push(f);
  horrid(seed).then(j => { if (!f.gone) Object.assign(f, { j, m: put(incarnate(j), f.x, f.y, f.z) }); });
  return f;
}

function banish(f) {
  f.gone = true;
  fiends.splice(fiends.indexOf(f), 1);
  if (!f.m) return;
  f.m.skeleton.dispose();
  drop(f.m);
}

/** Never while anybody is looking. */
function isDoneWith(f, all) {
  const w = nearestTo(f, all), d = w ? farOff(f, w) : 0;
  return d > OUT_OF_MIND || (f.mode === 'shrink' && f.age > 4 && d > 12 && !all.some(w => isWatchedBy(f, w, 1.2)));
}

/* ---- What each is about. Gives which way it would go, and how fast ---- */

function become(f, mode, t) {
  f.mode = mode;
  f.t = t;
}

/** Closer than this it does not wait any longer. */
const berth = f => max(9, f.j.tall * 1.8);
const isShelteredIn = w => darkAt(w.x, w.z) < LIGHT;
const howLong = f => (9 + 14 * f.wits) * (1 - .55 * menaceAt(f.x, f.z));
const isInGrasp = (f, w, d) => d < f.j.reach + .5 && w.y - f.y < f.j.tall + .6 && f.y - w.y < 1.8 && canReach(f, w);

const MINDS = {
  lurk(f, w, d, to) {
    if (f.t < 0 && d < 80 && !isShelteredIn(w)) become(f, 'stalk', 40);
    return [to, 0];
  },

  stalk(f, w, d, to) {
    if (isShelteredIn(w)) { become(f, 'lurk', 5); return [to, 0]; }
    f.patience += dt * howLoud(w) * (d < 30 ? 1 : .3);
    if (d < berth(f) * .75 || f.patience > howLong(f)) { become(f, 'chase', 13 + 6 * f.wits); cry(f, d); return [to, f.j.run]; }
    if (f.wits > .35 && d < 45 && isWatchedBy(f, w)) return [to, 0];
    return [to + circling(f, d), f.j.run * (d > 40 ? .6 : .34)];
  },

  chase(f, w, d, to) {
    if (f.t < 0 || isShelteredIn(w)) { become(f, 'lurk', 7 + 5 * f.wits); f.patience = 0; return [to, 0]; }
    if (isInGrasp(f, w, d)) { become(f, 'strike', .32); lash(); }
    return [to, f.j.run];
  },

  strike(f, w, d, to) {
    if (f.t < 0) become(f, 'seize', GRIP);
    return [to, f.j.run * .5];
  },

  seize(f, w, d, to) {
    if (f.t < 0) become(f, 'chase', 6);
    return [to, f.j.run * .5];
  },

  /** Out of the light, by whichever way it is soonest dark. */
  shrink(f, w, d, to) {
    if (f.t < 0 && darkAt(f.x, f.z) >= LIGHT) become(f, 'lurk', 3);
    return [wayToDark(f) ?? to + PI, f.j.run * .7];
  },
};

const howLoud = w => hypot(w.vx, w.vz) > 4.5 ? 2 : w.sit ? 1.5 : 1;
const circling = (f, d) => d > berth(f) * 1.3 ? 0 : f.wits > .5 ? 1.35 : -1.35;

function plot(f, all) {
  f.t -= dt;
  f.age += dt;
  if (f.mode !== 'shrink' && darkAt(f.x, f.z) < LIGHT) become(f, 'shrink', 5);
  const w = nearestTo(f, all);
  if (!w) { if (f.mode !== 'shrink') f.mode = 'lurk'; return [f.dir, 0]; }
  Object.assign(f, { to: w, after: w.id ?? myId });
  return MINDS[f.mode](f, w, farOff(f, w), wayFrom(f, w));
}

function wayToDark(f) {
  if (f.soughtAt > time - .5) return f.darkWay;
  let most = LIGHT, way = null;
  for (let i = 0; i < 36; i++) {
    const a = floor(i / 3) * PI / 6, d = [8, 20, 40][i % 3], dark = darkAt(f.x + sin(a) * d, f.z + cos(a) * d) - d * .004;
    if (dark > most) { most = dark; way = a; }
  }
  return Object.assign(f, { soughtAt: time, darkWay: way }).darkWay;
}

/* ---- Moving ---- */

const TURNS = [0, .6, -.6, 1.2, -1.2, 1.9, -1.9];
const isAfloat = f => f.j.plan === 'Drifter';

function stir(f, all) {
  const [way, speed] = plot(f, all), turn = speed > .05 ? wayRound(f, way) : 0, v = turn === undefined ? 0 : speed;
  f.dir += clamp(angTo(f.dir, way + (turn ?? 0)), -1, 1) * dt * (v > 3 ? 4.5 : 2.2);
  f.sp = mix(f.sp, v, min(1, dt * (v > f.sp ? 2.4 : 5)));
  moveOn(f);
  bumped(f, min(.7, f.j.wide), (nx, nz, by) => nudge(f, nx * by, nz * by));
  for (const o of fiends) if (o !== f && o.j) keepApart(f, o);
  tread(f);
}

/** How far to turn aside from what it cannot cross; undefined if there is no way. */
function wayRound(f, way) {
  if (f.feltAt > time - .2) return f.aside;
  return Object.assign(f, { feltAt: time, aside: TURNS.find(turn => isWayOpen(f, way + turn)) }).aside;
}

function isWayOpen(f, way) {
  const far = 1.5 + f.j.wide, x = f.x + sin(way) * far, z = f.z + cos(way) * far, q = spotAt(x, z);
  if (!isOpen(q, isAfloat(f) ? -Infinity : -.5, 1.5)) return false;
  if (f.mode !== 'shrink' && darkAt(x, z) < LIGHT) return false;
  return farOff(f, me) > 60 || ground.raycast(f.x, f.y + .8, f.z, x - f.x, 0, z - f.z) >= 1;
}

function nudge(f, x, z) {
  f.x += x;
  f.z += z;
}

function keepApart(f, o) {
  const x = f.x - o.x, z = f.z - o.z, d = hypot(x, z), room_ = f.j.wide + o.j.wide + .5;
  if (d < room_ && d > .01) nudge(f, x / d * (room_ - d) * .5, z / d * (room_ - d) * .5);
}

/** Stands it on the ground, and lets its steps be heard. */
function tread(f) {
  const isNear_ = farOff(f, me) < 70, floor_ = isNear_ ? groundH(f.x, f.z) : farH(f.x, f.z), was = f.gait;
  f.y = mix(f.y, isAfloat(f) ? max(floor_, waterH(f.x, f.z)) : floor_, min(1, dt * 9));
  f.gait += f.sp * dt / f.j.stride;
  if (!isAfloat(f) && f.j.tall > 2.4 && f.sp > .4 && floor(f.gait * 2) !== floor(was * 2)) thud(f);
}

/* ---- Being caught. Each page asks for its own walker, whoever minds the horror ---- */

/** How long it has hold, in seconds. In company it may be over before a frame has seen it, so that is noted: `heldUntil`. */
const GRIP = .25;
const hasHold = f => f.mode === 'seize' || time < f.heldUntil;
const isCaughtBy = f => hasHold(f) && !isShelteredIn(me) && farOff(f, me) < f.j.reach + 1 && abs(me.y - f.y) < f.j.tall + 1 && canReach(f, me);

function getCaught() {
  if (bird) { drop(bird.m); bird = null; }
  me.sit = 0;
  Snd.puff(120, .7, .5, .8, 50);
  Snd.puff(1700, .25, .25, 3, 300);
  body.climber.die('fall');
}

/* ---- Sounds ---- */

const lash = () => Snd.puff(700, .3, .2, 1.5, 200);

function cry(f, d) {
  const low = 420 / (1 + f.j.tall * .8), v = .5 * smooth(90, 8, d), side = sideOf(f.x, f.z);
  Snd.puff(low, v, 1.1, 5, low * .45, side);
  Snd.puff(low * 3.1, v * .4, .8, 8, low * 1.6, side);
  alarm(f.x, f.z, 70, 'hunter', f);
}

/** Something heavy puts a foot down. */
function thud(f) {
  const d = farOff(f, me);
  if (d > 60) return;
  Snd.puff(48, .32 * (1 - d / 60), .35, .8, 0, sideOf(f.x, f.z));
  quake = max(quake, .12 * (1 - d / 40));
}

/** One's own heart, by how near the nearest is that hunts. */
let nextBeat = 0;
function heartbeat() {
  const close = min(...fiends.filter(f => f.mode === 'stalk' || f.mode === 'chase').map(f => farOff(f, me) * (f.mode === 'chase' ? 1 : 2)));
  if (close > 40 || time < nextBeat) return;
  nextBeat = time + mix(.42, 1.1, close / 40);
  const v = .34 * smooth(42, 6, close);
  Snd.puff(52, v, .12, 1);
  later(.16, () => Snd.puff(46, v * .7, .12, 1));
}

/* ---- Every frame ---- */

function haunted() {
  if (!wood) return;
  const all = quarry();
  shareFiends();
  come(all);
  for (const f of [...fiends]) if (f.j) carryOn(f, all);
  if (all.includes(me) && fiends.some(f => f.j && isCaughtBy(f))) getCaught();
  heartbeat();
}

function carryOn(f, all) {
  if (f.by) followFiend(f); else stir(f, all);
  if (isDoneWith(f, all)) banish(f);
  else if (farOff(f, me) < OUT_OF_MIND) writhe(f);
}

onLeaving(() => { [...fiends].forEach(banish); respite = 25; });
