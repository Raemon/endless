// Whatever lives and is seen by several: whoever came upon it minds it, and tells the others what it is about.
// `by` is who minds it, or 0 for oneself; `heard` is when they last spoke of it; `led` is where they said it was.
const UNHEARD = 1500, ABANDONED = 6000, NOBODY_YET = -1;

const isNear = (w, one, r = 420) => hypot(w.x - one.x, w.z - one.z) < r;
const isUnheard = one => performance.now() - one.heard > UNHEARD;
const hasOnlookers = one => [...friends.values()].some(f => f.isSeen && !f.away && isNear(f, one, 600));

/** Its keeper has gone, and of those near this walker has been awake longest. */
function isMineNow(one) {
  if (!one.by) return false;
  if (!live || performance.now() - one.heard > ABANDONED) return true;
  return isUnheard(one) && isNear(me, one) && isEldest(f => f.isSeen && isNear(f, one));
}

/** Two may both think it theirs: it is the elder's. */
const isMineByAge = (one, id) => !one.by && playing && myTurn < friends.get(id)?.turn;

/** After a pause others may have been minding what was one's own. */
function doubtMinding() {
  if (live && friends.size) for (const one of [...herds, ...fiends]) Object.assign(one, { by: one.by || NOBODY_YET, heard: performance.now() });
}

function moveOn(led) {
  led.x += sin(led.dir) * led.sp * dt;
  led.z += cos(led.dir) * led.sp * dt;
}

function catchUpWith(one, led, haste) {
  const x = led.x - one.x, z = led.z - one.z, k = hypot(x, z) > 20 ? 1 : 1 - exp(-dt * haste);
  one.x += x * k;
  one.z += z * k;
}
