// A world that is a mountain to climb. There is no trail on it and nothing is said about the way: the generator makes the land (gen/src/mountain.rs), and this only sees to it
// that whoever is killed by a fall comes back to the last open ground they stood on.

/** Where one starts, and which way one looks; or null where there is no such mountain. */
let ascent = null;

async function raiseMountain() { return ascent = await Gen.raise(); }

const GENTLE = .45, LONG_ENOUGH = 2;
const resting = every(.5);
let calmFor = 0;

/** Open ground, not a ledge: level for a few strides about, and nothing overhead. */
const isOpenGround = () => limb.onGround && !onRock() && !isUnderground() && spotAt(me.x, me.z).slope < GENTLE;

function rememberGround() {
  if (!ascent || !resting()) return;
  calmFor = isOpenGround() ? calmFor + .5 : 0;
  if (calmFor >= LONG_ENOUGH) restAt(me.x, me.z);
}

/** Open ground near somebody on the mountain, who may have nothing under them. */
function groundNear({ x, z, y }) {
  return scout(80, x, z, 1.5, 40, q => isOpen(q, 1, GENTLE) && abs(q.h - y) < 25) ?? ascent;
}
