// What is made before anybody asks for it: the land about where one would start, for each kind of world and for where they last were, and the close-up materials.
// The workers do it while the title page is up, and it is kept in the browser's own store, so it is made once. It only ever saves time: whatever is not here is asked of the generator as always.
const Ahead = (() => {
  const SHED = 'endless-ahead', CLOSE_UPS = { id: 'close-ups', keys: Array.from({ length: SHARED.LAYERS }, (_, i) => ['texture', i]) };
  const keyOf = JSON.stringify, hashOf = text => { let h = 0x811c9dc5; for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 0x01000193); return (h >>> 0).toString(36); };
  /** Says which generator it was made by: another may make another land. */
  const maker = once(() => hashOf(GENERATOR_WASM) + hashOf(shaping + Gen.source));
  const nameOf = e => [maker(), e.id, hashOf(keyOf([e.tells, e.keys]))].join(' ');

  /* ---- The store. Where there is none, or it is full, things are made again each time ---- */
  let kept = new Set();
  const answered = ask => new Promise((ok, no) => { ask.onsuccess = () => ok(ask.result); ask.onerror = ask.onblocked = () => no(ask.error); });
  const shed = once(async () => { try { const ask = indexedDB.open(SHED, 1); ask.onupgradeneeded = () => ask.result.createObjectStore('made'); const db = await answered(ask); kept = new Set(await answered(db.transaction('made').objectStore('made').getAllKeys())); return db; } catch { return null; } });
  const inShed = async (how, f) => { const db = await shed(); return db && answered(f(db.transaction('made', how).objectStore('made'))); };
  const fetched = name => inShed('readonly', s => s.get(name)).catch(() => null);
  async function put(name, made) { try { await inShed('readwrite', s => s.put(made, name)); kept.add(name); } catch { /* fine without */ } }
  const clearOut = wanted => { for (const name of kept) if (!wanted.has(name)) { kept.delete(name); inShed('readwrite', s => s.delete(name)).catch(() => {}); } };

  /* ---- Making ---- */
  let last = null, offered = null, held = null, common = null, isStopped = false, isRunning = false, interrupt = () => {};
  const shown = Object.values(SHOWN).filter(e => e.keys).map(e => ({ id: e.world, tells: e.tells, keys: e.keys }));
  const entryOf = id => last?.id === id ? last : shown.find(e => e.id === id) ?? null;
  /** As the settings are now, which say how many leaves are made. */
  const asSet = e => ({ ...e, keys: e.keys.map(([op, ...args]) => op === 'species' ? [op, ...args.slice(0, 4), leafShare()] : [op, ...args]) });

  /** Has the workers make it. Gives a promise for each answer, and for all of them. */
  function make(e) {
    if (e.id !== CLOSE_UPS.id) { const { seed, laws } = fromHash(e.id); Gen.gather(e.id, seed, laws, e.tells); }
    const answers = new Map(e.keys.map(([op, ...args], i) => [keyOf([op, ...args]), Gen.work(i, op, args)]));
    return { answers, all: Promise.all([...answers].map(async ([k, v]) => [k, await v])) };
  }
  /** Fetches or makes one, and puts what is made away. `hold` is told of it as soon as there is anything to be had. */
  async function prepare(e, hold) {
    const name = nameOf(e), was = kept.has(name) && await fetched(name);
    if (was) { hold?.({ tells: e.tells, answers: was }); return; }
    if (isStopped || !await Gen.crewed()) return;
    const { answers, all } = make(e); hold?.({ tells: e.tells, answers });
    const made = new Map(await all); if (!isStopped) await put(name, made);
  }
  async function run() {
    if (isRunning) return; isRunning = true; await shed();
    clearOut(new Set([CLOSE_UPS, last, ...shown].filter(Boolean).map(e => nameOf(asSet(e)))));
    while (!isStopped) {
      const isMade = e => kept.has(nameOf(asSet(e))), want = offered && held?.id !== offered.id ? offered : !common ? CLOSE_UPS : touch ? null : [last, ...shown].find(e => e && !isMade(e) && !tried.has(e.id)); if (!want) break;
      tried.add(want.id); let hold = null; // told of nothing at the end, if there has been nothing until then
      if (want === offered) { let ok; held = { id: want.id, ready: new Promise(r => { ok = r; }) }; hold = ok; } else if (want === CLOSE_UPS) hold = made => { common ??= made ?? {}; };
      await Promise.race([prepare(asSet(want), hold).catch(() => {}).then(() => hold?.(null)), new Promise(r => { interrupt = r; })]);
    }
    isRunning = false;
  }
  const tried = new Set();

  return {
    /** What was kept of where they last were, as `placeNow` gives it. */
    remember(place) { last = place; },
    /** A world is on the title page: what is known of it goes before all else. */
    offer(id) { const e = entryOf(id); if (isStopped || e === offered) return; offered = e; if (e && held?.id !== e.id) { held = null; interrupt(); } run(); },
    /** They are going to one. Nothing else is made from now on. Gives what there is of it, some of which may still be being made. */
    async take(id) {
      isStopped = true; const mine = held?.id === id ? await held.ready : null; if (!mine) interrupt();
      const e = !mine && entryOf(id), name = e && nameOf(asSet(e)), was = e && kept.has(name) && await fetched(name); held = null;
      return [mine ?? (was ? { tells: e.tells, answers: was } : null), common?.answers ? common : null].filter(Boolean);
    },
    get state() { return { kept: kept.size, held: held?.id, hasCommon: !!common?.answers, isRunning }; },
  };
})();

/** What would be asked of the generator by somebody who arrives where they are now, for what is close by. */
function placeNow(near = 100) {
  const keys = [], add = (...key) => { keys.push(key); }, seen = new Set(), x = floor(me.x / 2) * 2 - PN, z = floor(me.z / 2) * 2 - PN;
  const about = [...nodes.values()].filter(n => n.g && away(n.l, n.x, n.z) < near && !splits(n.l, n.x, n.z)).sort((a, b) => away(a.l, a.x, a.z) - away(b.l, b.x, b.z));
  for (const n of about) add('chunk', n.x, n.z, side(n.l), CELLS, n.l);
  add('patch', x, z, 2, PN); Rocks.keys(near).forEach(key => add(...key));
  for (const s of sites.values()) if (s.grp && farOfCell(s.i, s.j) < near) add('site', s.i, s.j);
  for (const k of domains.keys()) { const [i, j] = k.split(',').map(Number); if (hypot((i + .5) * SPAN * CELL - me.x, (j + .5) * SPAN * CELL - me.z) < (IN_SIGHT + SPAN) * CELL) add('kinds', i, j); }
  for (const n of about) for (const { i, j, slot, one } of n.stands) for (const key of [['species', i, j, slot, one, leafShare()], ...slot < 5 ? [['leaves', i, j, slot, slot < 3 ? 0 : floor(one / SHARED.EACH), n.l ? 2 : 0]] : []]) { const k = key.join(); if (!seen.has(k)) { seen.add(k); add(...key); } }
  if (wood) { add('crowns'); add('hearth'); }
  return { id: toHash(world), tells: Gen.told, keys };
}
