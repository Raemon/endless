// What a haunted world does to whoever walks there: the light, the sounds, and the fire they start by.

/* ---- The fire. The wood may grow over it, but nothing comes into its light, and it never goes out ---- */
const HEARTH_REACH = 17;
let hearth = null;

async function lightHearth({ x: startX, z: startZ, yaw }) {
  const { pit, flame } = await Gen.ask('hearth'), x = startX + cos(yaw) * 3.4 - sin(yaw) * 2, z = startZ - sin(yaw) * 3.4 - cos(yaw) * 2, y = Gen.now.height(x, z);
  const smoke = plume(16, .5, 0x9a9690), fire_ = new THREE.Mesh(madeGeom(flame), M.thing), group = put(new THREE.Group(), x, y, z);
  group.add(castsIn(new THREE.Mesh(madeGeom(pit), M.thing), 0, 1), fire_, smoke);
  smoke.position.y = .8;
  hearth = { x, y, z, flame: fire_, smoke, light: [x, y + .8, z, [1, .42, .12], HEARTH_REACH, 3.6] };
}

function tendHearth() {
  const d = hypot(hearth.x - me.x, hearth.z - me.z);
  if (d > 260) return;
  hearth.flame.scale.set(1 + .12 * sin(time * 11), 1 + .16 * sin(time * 9.1), 1 + .12 * cos(time * 13));
  hearth.smoke.tick(14, 2.6, .3, .1);
  crackle(hearth.x, hearth.z, .035, 14);
  if (d < 6 && playing && limb.onGround) restAt(me.x, me.z);
}

/* ---- Every frame, after the light has been worked out ---- */
let gloom = 0;
/** How much of what lives keeps quiet here, 0 to 1. */
const dreadHere = () => wood ? max(gloom, rotAt(me.x, me.z)) : 0;

function brood() {
  if (!wood) return;
  placeInShaders();
  if (!moodNow) return;
  gloom = mix(gloom, gloomAt(me.x, me.z), eased(.8));
  darken();
  creep();
  replant();
  setOutGrowths();
  tendHearth();
  whispers();
}

/** An eye gets used to the dark, but never quite; and what colour there was goes. */
function darken() {
  const { ex, tint } = Film.uC, night = U.uNight.value, rot = rotAt(me.x, me.z);
  ex.value *= 1 + gloom * .9 * (1 - night);
  tint.value.x *= 1 + .05 * rot;
  tint.value.y *= 1 - .05 * rot;
  U.uFog.value *= 1 + 2.5 * max(gloom, night * .6);
  U.uSkyH.value.multiplyScalar(1 - .35 * night);
  W.mist = max(W.mist, .22 * smooth(-60, 40, woodIn(me.x, me.z)), .3 * night);
}

/* ---- Sounds that nobody could be sure of ---- */
const whispering = every(6, 9);

const WHISPERS = [
  k => Snd.puff(70, .2 * k, 3.5, 2, 48, random() * 2 - 1),
  k => { const side = random() * 2 - 1; for (let i = 0; i < 3; i++) Snd.puff(1500 + random() * 700, .03 * k, .05, 9, 0, side, i * .17 + random() * .1); },
  k => { Snd.note(-9, .05 * k, random() * 2 - 1, 2); Snd.note(-9, .05 * k, 0, 2, .2, 58.3); },
  k => Snd.puff(420, .05 * k, 1.8, 6, 260, random() * 2 - 1),
];

function whispers() {
  if (!playing || !whispering()) return;
  whispering.after(4 + random() * 11);
  const k = max(rotAt(me.x, me.z), U.uNight.value * .4);
  if (random() < k) WHISPERS[floor(random() * WHISPERS.length)](k);
}
