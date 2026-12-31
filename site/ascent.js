// A world that is a mountain to climb: where its trail is, how far up it one has got, and what the section ahead asks for.
// The generator lays the trail (gen/src/mountain.rs).

/** Null where there is no such mountain, and then none of this does anything. */
let ascent = null;

const ASKS = {
  climb: ['clicks', 'tap holds'],
  jump: ['shift + space', 'run + jump'],
  crawl: ['ctrl', 'crouch'],
  run: ['shift + space, beside the wall', 'run + jump, beside the wall'],
  tips: ['red edges, quickly', 'red edges, quickly'],
  leap: ['hold space, let go', 'hold jump, let go'],
};
const AT_SECTION = 7, AT_SAME_HEIGHT = 3, ALONGSIDE = 9;
const checking = every(.25);

function raiseMountain() {
  ascent = Gen.tell('mountain');
  return ascent;
}

/** The section whose foot they last rested at, or the shore. */
const reached = () => ascent.sections.findIndex(s => hypot(s.x - rest.x, s.z - rest.z) < 1);

const isAt = s => hypot(s.x - me.x, s.z - me.z) < AT_SECTION && abs(s.y - me.y) < AT_SAME_HEIGHT;

/** Nobody is sent back further than the foot of the section they fell from. */
function climbTrail() {
  if (!ascent || !checking() || !limb.onGround) return;
  const here = ascent.sections.findIndex(isAt);
  if (here > reached()) reachSection(ascent.sections[here]);
}

function reachSection(s) {
  restAt(s.x, s.z);
  Snd.chord(0);
}

/** Someone put back at the foot of a section faces up it. */
const faceTrail = () => { const s = ascent?.sections[reached()]; if (s) me.yaw = s.yaw; };

/** What the section they are in asks for, until they are through it. */
function whatIsAsked() {
  const s = ascent?.sections[reached()];
  if (!s || !isWithin(s)) return '';
  return s.moves.map(m => ASKS[m][touch ? 1 : 0]).join(' · ');
}

function isWithin(s) {
  const dx = me.x - s.x, dz = me.z - s.z, along = -dx * sin(s.yaw) - dz * cos(s.yaw), aside = dx * cos(s.yaw) - dz * sin(s.yaw);
  return along > -AT_SECTION && along < s.long && abs(aside) < ALONGSIDE;
}
