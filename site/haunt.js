// The haunted wood, in worlds that have one: how far it has crept, and how dark and how corrupted a spot is.
// The generator plants it by the same sums (gen/src/haunt.rs), and rot.js has them for the shaders.
const { WOOD } = SHARED;

/** Its heart, its outline and its trees. Null where nothing is haunted, and then none of this does anything. */
let wood = null;

/** By how much of the daylight and lamplight horrors go: they come where it is darker than DARK, and stay out of what is lighter than LIGHT. */
const DARK = .6, LIGHT = .35;

/* ---- Where it is. It goes by the day alone, so that everybody has the same wood ---- */

const FIRST_MORNING = .12;
const lived = d => max(0, d - FIRST_MORNING);
const reachOf = d => WOOD.FIRST + WOOD.FURTHEST * (1 - exp(-lived(d) / WOOD.CREEP_DAYS));

/** Metres in from its edge; less than nothing outside. */
function woodIn(x, z, d = day) {
  const u = x - wood.x, v = z - wood.z, { phase } = wood, W_ = WOOD;
  const bays = W_.BAY * sin(u / W_.BAY_U + phase) * cos(v / W_.BAY_V + phase * W_.BAY_TURN);
  const ripples = W_.RIPPLE * sin((u + v) / W_.RIPPLE_UV + phase * W_.RIPPLE_TURN);
  return reachOf(d) + bays + ripples - hypot(u, v);
}

function gladeAt(x, z) {
  const u = x - wood.x, v = z - wood.z, { phase } = wood, W_ = WOOD;
  const open = sin(u / W_.GLADE_U + phase) * sin(v / W_.GLADE_V + phase * W_.GLADE_TURN);
  return smooth(W_.GLADE_FROM, W_.GLADE_FULL, open) * smooth(W_.HEART_FROM, W_.HEART_FULL, hypot(u, v));
}

/** Whether trees can stand there, 0 to 1: read off the generator's map just as a shader reads a texture. */
function crownsAt(x, z) {
  const n = WOOD.CROWNS, across = v => clamp((v / WOOD.BREADTH + .5) * n - .5, 0, n - 1.001);
  const a = across(x - wood.x), b = across(z - wood.z), i = floor(a), j = floor(b), at = j * n + i, { map } = wood;
  return mix(mix(map[at], map[at + 1], a - i), mix(map[at + n], map[at + n + 1], a - i), b - j) / 255;
}

/* ---- What it does to a spot, from 0 to 1 ---- */

const isHaunted = (x, z, d) => wood && woodIn(x, z, d) > 0;

/** How much daylight the crowns keep out. */
const gloomAt = (x, z, d = day) => isHaunted(x, z, d) ? smooth(WOOD.SHADE_FROM, WOOD.SHADE_FULL, woodIn(x, z, d)) * (1 - gladeAt(x, z)) * crownsAt(x, z) : 0;

/** Over how many metres in from the edge it goes from sound to rotten. */
const rotSpan = d => mix(210, 110, 1 - exp(-lived(d) / 4));
const rotAt = (x, z, d = day) => isHaunted(x, z, d) ? smooth(0, rotSpan(d), woodIn(x, z, d)) : 0;

/** How bad it is to be there: worse further in, and worse with every day. */
const menaceAt = (x, z) => 1 - (1 - .6 * rotAt(x, z)) * (1 - .65 * (1 - exp(-lived(day) / 4)));

/* ---- Light that people and fires give ---- */

const LAMPS_ABOUT = 170;
let lanterns = [], lanternsAt = -1;

function lampsAbout() {
  if (lanternsAt === time) return lanterns;
  lanternsAt = time;
  lanterns = fires.map(f => ({ x: f.x, z: f.z, r: 16, k: f.heat }));
  if (hearth) lanterns.push({ x: hearth.x, z: hearth.z, r: HEARTH_REACH, k: 1 });
  for (const s of sites.values()) if (s.lights && hypot(s.x - me.x, s.z - me.z) < LAMPS_ABOUT) lanterns.push(...lampsIn(s));
  return lanterns;
}

const lampsIn = s => s.lights.filter(l => !l.off).map(([x, , z, , r]) => ({ x, z, r, k: 1 }));

function lampAt(x, z) {
  let most = 0;
  for (const l of lampsAbout()) if (abs(l.x - x) < l.r * 1.1) most = max(most, l.k * (1 - smooth(l.r * .45, l.r * 1.1, hypot(l.x - x, l.z - z))));
  return most;
}

/** By night or under the crowns, whichever is darker, but not by a lamp. */
const darkAt = (x, z, d = day) => max(nightAt(d), gloomAt(x, z, d)) * (1 - lampAt(x, z));

const nextDawn = d => floor(d + .96) + .04;

/* ---- Beginning ---- */

/** Before anything else is asked about the land. Gives where one starts. */
async function haunt(d) {
  const coast = Gen.now.coast();
  wood = coast.wood;
  tellReach(reachStep(d));
  wood.map = (await Gen.ask('crowns')).map;
  paintCrowns();
  await Promise.all([growThings(), lightHearth(coast)]);
  return coast;
}
