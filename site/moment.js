// A moment as text, to copy from the corner of the pane and go back to with tests/replay.py.
// Left out: chance, birds, crows over the dead, parcels just offered, the other walkers.

/** What is plain about a thing, leaving out what it refers to. */
const plainOf = o => Object.fromEntries(Object.entries(o).filter(([, v]) => v === null || typeof v !== 'object' && typeof v !== 'function' && v !== undefined));
const pick = (o, names) => names.map(k => typeof o[k] === 'number' ? +o[k].toFixed(3) : o[k] ?? 0);

/** What of an animal changes; the rest is bred again from the number of its herd. */
const OF_BEAST = ['x', 'y', 'z', 'dir', 'sp', 'gait', 'nod', 'look', 'crouch', 'up', 't', 'ox', 'oz', 'wait', 'go', 'aim', 'surf', 'dead', 'fallen', 'probe', 'bar', 'tilt'];

/** What was held when it was paused, which lets go of everything. */
let heldAtPause = {};
const noteHeld = () => { heldAtPause = { keys: Object.keys(key).filter(k => key[k]), stick: { ...stick } }; };

/* ---- Writing it down ---- */

const momentNow = () => ({
  ...keepsake(), ...stance(), time, weather: plainOf(W), respite,
  works: workings(), ...lives(), ...lying(), ...playedOn(),
});

const stance = () => ({
  x: me.x, y: me.y, z: me.z, pitch: me.pitch, sit: me.sit, safe: { ...safe }, held: heldAtPause,
  limb: limb.snapshot(), scree: { ...limb.scree }, notch: body.view.notch, bird: bird && plainOf(bird),
});

const playedOn = () => ({
  settings: { ...Q }, screen: [innerWidth, innerHeight, devicePixelRatio, touch], others: friends.size,
  commit: document.querySelector('meta[name=commit]').content,
});

const canBeHalfDone = q => WORK[q.how].follow && !WORK[q.how].always;
const workings = () => [...sites.values()].filter(s => s.grp).flatMap(s => s.secrets)
  .filter(q => !q.done && canBeHalfDone(q)).map(q => [q.key, toldOf(q), !!q.solving]);

const lives = () => ({
  herds: herds.map(h => ({
    ...plainOf(h), by: 0 /* minded here, whoever did */, from: h.from, goal: h.goal, fright: h.fright && plainOf(h.fright),
    prey: h.prey?.tag, mark: h.mark && [h.mark.h.tag, h.mark.h.all.indexOf(h.mark)], all: h.all.map(b => pick(b, OF_BEAST)),
  })),
  fiends: fiends.map(f => ({ ...plainOf(f), by: 0 })),
});

const lying = () => ({
  boulders: boulders.map(b => ({ ...plainOf(b), of: b.of, turned: b.m.quaternion.toArray() })),
  fires: fires.map(plainOf),
  vines: stalks.filter(t => !t.dead).map(t => ({ at: t.at, t: t.t })),
  tools: temp.filter(t => t.hot?.act === 'take').map(({ x, y, z, hot }) => [hot.d, x, y - .9, z, hot.look]), // `lie` holds them that much higher
});

const momentText = () => `endless ${whereabouts()} ${JSON.stringify(momentNow())}`;
const whereabouts = () => `${toHash(world)} @ ${[me.x, me.y, me.z].map(v => v.toFixed(2)).join(' ')}`;

/* ---- Going back to it. The page has begun from it as from any save (worlds.js); this does the rest ---- */

async function relive(m) {
  setScene(m);
  m.works.forEach(workAgain);
  await livesAgain(m);
  await liesAgain(m);
  await stand(m);
  if (m.bird) { await fly(); Object.assign(bird, m.bird); }
}

function setScene(m) {
  setTime(m.time);
  Object.assign(W, m.weather);
  Object.assign(safe, m.safe);
  respite = m.respite;
  setAll(m.settings);
  Q.auto = false; // or a slow machine would change them
}

function workAgain([key, state, isSolving]) {
  works.set(key, state);
  const q = secretOf(key);
  if (!q) return;
  follow(q, state);
  if (isSolving) solveSoon(q);
}

async function livesAgain(m) {
  for (const h of m.herds) await herdAgain(h);
  for (const h of m.herds) chaseAgain(h); // perhaps one that came after it
  for (const f of m.fiends) await fiendAgain(f);
}

async function liesAgain(m) {
  for (const b of m.boulders) await boulderAgain(b);
  for (const v of m.vines) await vineAgain(v);
  for (const thing of m.tools) await layDown(...thing);
  for (const f of m.fires) { fire(f.x, f.z, f.y); fires.at(-1).heat = f.heat; }
}

/** Waits, if not for ever, for what the hands held: on a slow machine it may still be coming. */
async function comeHolds(hands) {
  const isMissing = h => h.hold && !limb.holdAt(h.hold);
  for (let i = 0; i < 400 && hands.some(isMissing); i++) {
    siting.now();
    siteStream();
    Rocks.stream(true);
    settle(true);
    await wait(25);
  }
}

async function stand(m) {
  place(m.x, m.y, m.z);
  await comeHolds(m.limb.hands);
  limb.restore(m.limb);
  Object.assign(limb.scree, m.scree);
  me.sit = m.sit;
  me.yaw = m.yaw;
  me.pitch = m.pitch;
  body.view.zoomBy(m.notch - body.view.notch);
  body.view.settle(limb);
}

async function herdAgain({ all, prey, mark, ...h }) {
  const f = await here(fauna(...h.from)), herd = newHerd(f, h.tag, h.from, h.x, h.z, h);
  herd.all = all.map((of, i) => Object.assign(beast(f, herd, of[0], of[2], i), Object.fromEntries(OF_BEAST.map((k, n) => [k, of[n]]))));
}

function chaseAgain({ tag, prey, mark }) {
  const h = herdOf(tag);
  h.prey = herdOf(prey);
  h.mark = mark && herdOf(mark[0])?.all[mark[1]];
}

async function fiendAgain(was) {
  const f = spawn(was.seed, was.x, was.z);
  await horrid(was.seed);
  Object.assign(f, was);
}

async function boulderAgain({ turned, ...was }) {
  const b = Object.assign(await standStone(was.of, was.x, was.z, was.r), was);
  b.m.quaternion.fromArray(turned);
  shift(b.m, b.x, b.z);
  b.m.position.y = b.y;
}

async function vineAgain({ at, t }) {
  const s = await sprout(...at);
  s.t = t;
  s.tick(s);
}

/* ---- The line in the corner of the pane ---- */

function showMoment() {
  $('moment').hidden = !paused;
  if (paused) $('where').textContent = whereabouts();
}

$('moment').onclick = async () => {
  await copyAndSay($('where'), momentText());
  showMoment();
};
