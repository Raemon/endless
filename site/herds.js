// Herds in company. Whoever came upon a herd minds it, and tells the others what it is about; `h.by` is who that is, or 0 for oneself.
const herdsOut = every(.25), coming = new Set(), MOST_COMING = 8, MOST_LED = 12;
const UNHEARD = 1500, ABANDONED = 6000, NOBODY_YET = -1;

const isNear = (w, h, r = 420) => hypot(w.x - h.x, w.z - h.z) < r;
const herdOf = tag => herds.find(h => h.tag === tag);
const cm = v => round(v * 100) / 100;

/* ---- Telling ---- */

function shareHerds() {
  if (!live) { for (const h of herds) if (h.by) takeOn(h); return; }
  if (!herdsOut()) return;
  for (const h of herds) {
    if (h.by && isMineNow(h)) takeOn(h);
    if (!h.by && hasOnlookers(h)) tellHerd(h);
  }
}

const hasOnlookers = h => [...friends.values()].some(f => f.isSeen && !f.away && isNear(f, h, 600));

function isMineNow(h) {
  const silence = performance.now() - h.heard;
  if (silence > ABANDONED) return true;
  return silence > UNHEARD && isNear(me, h) && isEldest(f => f.isSeen && isNear(f, h));
}

/** Hunters begin again, since whom they were after is not told. */
function takeOn(h) {
  h.by = 0;
  h.t = 2;
  for (const b of h.all) b.led = null;
  if (h.f.role && h.mode !== 'eat') h.mode = 'rest';
}

/** After a pause others may have been minding what was one's own. */
function doubtHerds() {
  if (live && friends.size) for (const h of herds) Object.assign(h, { by: h.by || NOBODY_YET, heard: performance.now() });
}

function tellHerd(h) {
  const { x, z } = h.fright ?? h, at = [h.x, h.z, h.goal.x, h.goal.z, x, z].map(cm);
  tell('say', 'herd', h.tag, h.from, h.mode, at, h.all.map(b => [cm(b.x), cm(b.z), cm(b.dir % (2 * PI)), cm(b.sp), +!!b.dead]));
}

/* ---- Hearing ---- */

const isHerd = (tag, mode, at, all) => areNumbers(tag, ...at) && at.length === 6 && Object.hasOwn(DOING, mode) && all.length > 0 && all.length <= 60 && all.every(b => b.length === 5 && areNumbers(...b));
const isOrigin = ([where, role, kin]) => /^-?\d{1,7},-?\d{1,7}$/.test(where) && [0, 1].includes(role) && [0, 1, 2].includes(kin);

onWord('herd', async (id, tag, from, mode, at, all) => {
  if (travelling || !friends.has(id) || !isHerd(tag, mode, at, all)) return;
  const h = herdOf(tag) ?? await meetHerd(tag, from, at, all);
  if (h && !isMineByAge(h, id)) followHerd(h, id, mode, at, all);
});

/** Two may both think a herd theirs: it is the elder's. */
const isMineByAge = (h, id) => !h.by && playing && myTurn < friends.get(id)?.turn;

async function meetHerd(tag, from, [x, z], all) {
  if (!playing || coming.has(tag) || coming.size > MOST_COMING || herds.filter(h => h.by).length > MOST_LED || !isNear(me, { x, z }, 400) || !isOrigin(from)) return null;

  coming.add(tag);
  const f = await here(fauna(...from));
  coming.delete(tag);
  if (herdOf(tag)) return null;
  const h = newHerd(f, tag, from, x, z);
  h.all = all.map(([bx, bz, dir], i) => Object.assign(beast(f, h, bx, bz, i), { dir }));
  return h;
}

onLeaving(() => coming.clear());

function followHerd(h, id, mode, [, , goalX, goalZ, frightX, frightZ], all) {
  Object.assign(h, { by: id, heard: performance.now(), mode, goal: { x: goalX, z: goalZ }, fright: { x: frightX, z: frightZ } });
  h.all.forEach((b, i) => { if (all[i]) leadBeast(b, all[i]); });
}

function leadBeast(b, [x, z, dir, sp, isDead]) {
  b.led = { x, z, dir, sp };
  if (isDead && !b.dead) fall(b);
}

onWord('kill', (_, tag, i) => {
  const b = herdOf(tag)?.all[i];
  if (b && !b.h.by && !b.dead) fall(b);
});

onWord('alarm', (_, x, z, r, why) => { if (areNumbers(x, z, r)) alarm(x, z, min(r, 300), why); });

/* ---- Following ---- */

/** Which way a beast goes that is minded elsewhere, and how fast: towards where it should be by now. */
function ledBy(b) {
  const { led } = b;
  if (!led) return { w: b.dir, v: 0, nod: 0 };
  if (performance.now() - b.h.heard < UNHEARD) { led.x += sin(led.dir) * led.sp * dt; led.z += cos(led.dir) * led.sp * dt; }

  catchUpWith(b, led);
  return { w: led.dir, v: led.sp, nod: led.sp > .3 ? 0 : HOLDS[b.h.mode]?.nod ?? 0 };
}

function catchUpWith(b, led) {
  const x = led.x - b.x, z = led.z - b.z, k = hypot(x, z) > 20 ? 1 : 1 - exp(-dt * 3);
  b.x += x * k;
  b.z += z * k;
}
