// A world that is a mountain to climb: where its trail is, how far up it one has got, and what the section ahead asks for.
// The generator lays the trail (gen/src/mountain.rs).

/** Null where there is no such mountain, and then none of this does anything. */
let ascent = null;

/** Which keys each move takes, and what does it by touch. */
const ASKS = {
  climb: ['clicks', 'tap'],
  jump: ['shift + space', 'run + jump'],
  crawl: ['ctrl', 'crouch'],
  run: ['shift + space, along the wall', 'run + jump, along the wall'],
  tips: ['clicks, fast', 'tap, fast'],
  leap: ['hold space', 'hold jump'],
};
const AT_SECTION = 7, AT_SAME_HEIGHT = 3, ALONGSIDE = 9;
const checking = every(.25);

/** `upTo` is the furthest section they have come to, from 0; -1 is the shore. */
function raiseMountain(upTo = -1) {
  ascent = { ...Gen.tell('mountain'), upTo };
  return ascent;
}

const isAt = s => hypot(s.x - me.x, s.z - me.z) < AT_SECTION && abs(s.y - me.y) < AT_SAME_HEIGHT;

/** Nobody is sent back further than the foot of the section they fell from. */
function climbTrail() {
  if (!ascent || !checking() || !limb.onGround) return;
  const here = ascent.sections.findIndex(isAt);
  if (here > ascent.upTo) { reachSection(here); Snd.chord(0); }
}

function reachSection(i) {
  const s = ascent.sections[i];
  ascent.upTo = i;
  restAt(s.x, s.z);
}

/** Whoever joins a friend on the mountain comes to the foot of the section the friend is in, since there may be nothing under the friend. */
function footNear({ y }) {
  const i = ascent.sections.findLastIndex(s => s.y < y + AT_SAME_HEIGHT);
  if (i >= 0) reachSection(i); else restAt(ascent.x, ascent.z);
  return rest;
}

/** Someone put back at the foot of a section faces up it. */
const faceTrail = () => { if (ascent) me.yaw = (ascent.sections[ascent.upTo] ?? ascent).yaw; };

/** What the section they are in asks for, until they are through it. */
function whatIsAsked() {
  const s = ascent?.sections[ascent.upTo];
  if (!s || !isWithin(s)) return '';
  return s.moves.map(m => ASKS[m][touch ? 1 : 0]).join(' · ');
}

function isWithin(s) {
  const dx = me.x - s.x, dz = me.z - s.z, along = -dx * sin(s.yaw) - dz * cos(s.yaw), aside = dx * cos(s.yaw) - dz * sin(s.yaw);
  return along > -AT_SECTION && along < s.long && abs(aside) < ALONGSIDE;
}
