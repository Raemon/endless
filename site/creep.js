// The haunted wood creeping outward: its trees, planted again as its edge goes by, and what comes up in ground gone bad.

/* ---- How far the generator has been told it reaches: in steps, for each means planting some squares again ---- */
const STEP = 6, COARSEST = 4;
const creeping = every(1);
let told = 0, replanting = 0;

const reachStep = d => floor(reachOf(d) / STEP) * STEP;

function tellReach(r) {
  told = r;
  Gen.tell('haunted', wood.x, wood.z, r, wood.phase, wood.i, wood.j);
}

/** However fast time goes, the next step waits until the last has been planted. */
function creep() {
  if (!creeping() || replanting || stalest()) return;
  const was = told, now = reachStep(day);
  if (now === was) return;
  tellReach(now);
  const inner = min(was, now) - 125, outer = max(was, now) + 45;
  for (const n of nodes.values()) if (n.g && n.l <= COARSEST && isCrossed(n, inner, outer)) n.stale = true;
}

/** Whether any of a square lies between two rings about the heart. */
function isCrossed({ l, x, z }, inner, outer) {
  const s = side(l), spans = [[x * s - wood.x, (x + 1) * s - wood.x], [z * s - wood.z, (z + 1) * s - wood.z]];
  const nearest = hypot(...spans.map(([a, b]) => max(a, 0, -b))), farthest = hypot(...spans.map(([a, b]) => max(abs(a), abs(b))));
  return nearest < outer && farthest > inner;
}

/* ---- Planting a square again. The old plants stay until all the new can be drawn, or it would blink ---- */

function stalest() {
  let best = null, least = Infinity;
  for (const n of nodes.values()) {
    if (!n.stale || !n.g || n.isReplanting) continue;
    const d = away(n.l, n.x, n.z) + n.l * 40;
    if (d < least) { least = d; best = n; }
  }
  return best;
}

async function replant() {
  const n = replanting < 2 && stalest(), left = uprootings;
  if (!n) return;
  Object.assign(n, { stale: false, isReplanting: true });
  replanting++;
  const { stands, lie } = await hereabouts(Gen.ask('replanted', n.x, n.z, side(n.l), CELLS, n.l)), held = await holdPlants(stands, !n.l);
  n.isReplanting = false;
  if (left === uprootings) replanting--;
  if (n.g) swapPlants(n, stands, lie);
  for (const s of held) s.uses--;
}

/** Holds on to them meanwhile, so that none is thrown away before it is planted. */
async function holdPlants(stands, near) {
  const held = stands.map(d => kindOf(d.i, d.j, d.slot, d.one));
  for (const s of held) s.uses++;
  for (const s of held) {
    if (near) s.leaf ??= leavesOf(s);
    await readyToDraw(s, near);
  }
  return held;
}

function swapPlants(n, stands, lie) {
  releasePlants(n);
  n.stands = stands;
  lies[n.l].get(lieAt(n.x, n.z)).lie = lie;
  plant(n);
  if (!n.l) trunkDue = true;
}

/* ---- What comes up in bad ground: the same in the same spots for everybody ---- */

M.growth = made('growth', 2, '.8', '1.2');
const GAP = 5.5, SIGHT = 58, MOST_OF_A_KIND = 90, growths = [], growing = every(2);
let grownAt = '';

async function growThings() {
  const kinds = [...Array(SHARED.GROWTHS * 2).keys()];
  const made_ = await Promise.all(kinds.map(k => Gen.ask('growth', k % SHARED.GROWTHS, k)));
  for (const { mesh } of made_) growths.push(manyOf(madeGeom(mesh)));
  scene.add(...growths);
}

function manyOf(shape) {
  const m = castsIn(new THREE.InstancedMesh(shape, M.growth, MOST_OF_A_KIND), 0);
  return Object.assign(m, { frustumCulled: false, castShadow: true, receiveShadow: true, count: 0, visible: false });
}

/** Set out again whenever the walker has gone some way; and now and then, for squares and places come late. */
function setOutGrowths() {
  const at = [round(me.x / 4), round(me.z / 4), org.x, org.z].join();
  if (at === grownAt && !growing()) return;
  grownAt = at;
  for (const m of growths) m.count = 0;
  if (woodIn(me.x, me.z) > -SIGHT - 40) eachCellAbout(SIGHT, growIn);
  for (const m of growths) { m.visible = m.count > 0; m.instanceMatrix.needsUpdate = true; }
}

function eachCellAbout(far, f) {
  for (let i = floor((me.x - far) / GAP); i * GAP < me.x + far; i++) for (let j = floor((me.z - far) / GAP); j * GAP < me.z + far; j++) f(i, j);
}

function growIn(i, j) {
  const x = (i + hash2(i, j + 77)) * GAP, z = (j + hash2(i + 77, j)) * GAP, off = hypot(x - me.x, z - me.z), chance = hash2(i * 7 + 1, j * 13 + 5);
  const due = rotAt(x, z) * .42 - chance;
  if (due <= 0 || off > SIGHT) return;
  const q = spotAt(x, z), m = growths[floor(hash2(i + 9, j + 31) * growths.length)];
  if (!m || m.count >= MOST_OF_A_KIND || !isOpen(q, .2, .9) || isBuiltOn(x, z)) return;
  const size = (.55 + 1.5 * hash2(i + 5, j + 3) ** 2) * smooth(0, .12, due) * smooth(SIGHT, SIGHT - 12, off);
  m.setMatrixAt(m.count++, m4.compose(v4.set(x - org.x, q.h - .04, z - org.z), q4.setFromEuler(e4.set(q.dx * .5, chance * 40, -q.dz * .5)), s4.setScalar(size)));
}

const isBuiltOn = (x, z) => [...sites.values()].some(s => s.r && hypot(s.x - x, s.z - z) < s.r + 1);

onLeaving(() => { replanting = 0; grownAt = ''; }, true);
