// Horrors in company: see minding.js. Everybody meets the same ones, but each page asks only for its own walker whether they are caught.
const fiendsOut = every(.12), MOST_MET = 16, FARTHEST_MET = 200;
const fiendOf = seed => fiends.find(f => f.seed === seed);

/** On the title page and in the pane the mind of them stands still, and is not to be told. */
function shareFiends() {
  if (!playing) return;
  for (const f of fiends) if (isMineNow(f)) Object.assign(f, { by: 0, led: null });
  if (!live) return;

  const mine = fiends.filter(f => !f.by && hasOnlookers(f)), isNews = mine.some(f => f.mode !== f.toldMode);
  if (!mine.length || !(isNews || fiendsOut())) return;
  for (const f of mine) f.toldMode = f.mode;
  tell('say', 'fiends', mine.map(f => [f.seed, f.mode, f.after ?? 0, ...[f.x, f.z, f.dir % (2 * PI), f.sp, f.t].map(cm)]));
}

const isFiend = ([seed, mode, after, ...at]) => Number.isInteger(seed) && seed >= 0 && seed < 4e9 && Object.hasOwn(ABOUT, mode) && Number.isInteger(after) && at.length === 5 && areNumbers(...at);

onWord('fiends', (id, all) => {
  if (!wood || travelling || (friends.get(id)?.away ?? true) || !all.every(isFiend)) return;
  for (const one of all) hearOfFiend(id, one);
});

function hearOfFiend(id, [seed, mode, after, x, z, dir, sp, t]) {
  const met = fiendOf(seed);
  if (met && isMineByAge(met, id)) return;
  const f = met ?? meetFiend(seed, x, z);
  if (!f || !isBelievable(f, mode)) return;
  if (f.j && f.mode !== mode) soundOf(f, mode);
  Object.assign(f, { by: id, heard: performance.now(), mode, after, t, led: { x, z, dir, sp: clamp(sp, 0, f.j?.run ?? 0) } });
  if (mode === 'seize') f.heldUntil = time + GRIP;
}

/** Nobody is seized out of nowhere. */
const isBelievable = (f, mode) => mode !== 'seize' || HUNTING.has(f.mode);

function meetFiend(seed, x, z) {
  const d = farOff(me, { x, z });
  if (!playing || fiends.length >= MOST_MET || d > FARTHEST_MET || d < NEAREST) return null;
  return spawn(seed, x, z);
}

function soundOf(f, mode) {
  const distance = hypot(f.x - me.x, f.z - me.z);
  if (mode === 'chase' && f.mode === 'stalk') cry(f, distance);
  if (mode === 'strike' && distance < 30) lash();
}

function followFiend(f) {
  const { led } = f;
  f.age += dt;
  f.to = f.after === myId ? me : friends.get(f.after) ?? null;
  if (!led) return;

  if (!isUnheard(f)) moveOn(led);
  catchUpWith(f, led, 9);
  f.dir += angTo(f.dir, led.dir) * (1 - exp(-dt * 9));
  f.sp = led.sp;
  tread(f);
}
