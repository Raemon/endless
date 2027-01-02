/* ---- Beginning. A world is a seed, and any laws set by hand; both are in the address. ---- */
const { LAWS } = SHARED; // the letter of each in an address, and its name
const WORLD_MODES = { normal: '', mountain: '.u1', horror: '.n1' }; // what follows the laws in the address of each kind of world
const NONE = () => LAWS.map(() => -1), toHash = w => 'w' + w.seed + w.laws.map((v, i) => v < 0 ? '' : '.' + LAWS[i][0] + round(v * 100)).join('') + WORLD_MODES[w.mode], fromHash = h => { const m = /^#?w(\d+)((?:\.[a-z]\d+)*)$/.exec(h); if (!m) return null; const laws = NONE(), all = m[2].split('.').slice(1); for (const q of all) { const i = LAWS.findIndex(l => l[0] === q[0]); if (i >= 0) laws[i] = min(100, +q.slice(1)) / 100; } return { seed: +m[1] >>> 0, laws, mode: Object.keys(WORLD_MODES).find(k => all.includes(WORLD_MODES[k].slice(1))) || 'normal' }; };
const LAND = 2; // goes up when the land is no longer what it was: whoever saved before that is set down on it afresh
const LAST = 'endless-last', storeOf = w => 'endless-4/' + w, dice = () => ({ seed: floor(random() * 4e9), laws: NONE(), mode: 'normal' }); let world = null, isDeparting = false;
const keepsake = () => ({ world: toHash(world), land: LAND, ...safe, day, bag, rest, opened: [...opened], yaw: me.yaw, job: job && { ...job, met: false } });
const save = () => { if (dying || travelling || limb.mode === 'dead') return; try { const w = toHash(world); localStorage.setItem(LAST, w); localStorage.setItem(storeOf(w), JSON.stringify(keepsake())); } catch { /* fine without */ } };
/** What was kept of a world, if they have been there. */
const savedIn = w => { try { const s = JSON.parse(localStorage.getItem(storeOf(toHash(w)))); return s && Number.isFinite(s.x) && Number.isFinite(s.z) && fromHash(s.world) ? s : null; } catch { return null; } };

/* ---- Going there. Nothing of any world is made until somebody asks for it. ---- */

/** Where one starts who has not been there, and what has to be known of the land before anything else is asked. */
async function wayIn(w, from) {
  if (w.mode === 'horror') return haunt(from?.day ?? day);
  if (w.mode === 'mountain') return raiseMountain();
  if (from) return null;
  const { x, z } = (await Gen.ask('site', 0, 0)).json; return { x, z: z + 8.5, yaw: 0 };
}
/** Takes up what was kept; but where the land has changed since, somewhere near by that will do. */
async function takeUp(from) {
  if (from.land !== LAND) { delete from.y; for (const p of [from, from.rest]) { const { x, z } = await Gen.ask('landing', p.x, p.z, 60); Object.assign(p, { x, z }); } }
  day = from.day; job = from.job || null; Object.assign(bag, from.bag); restAt(from.rest.x, from.rest.z); from.opened.forEach(k => opened.add(k));
}
/** Resolves once the climber is dressed and in step with the others, which nobody need wait for. */
let together;
async function begin(w, from) {
  world = w; try { localStorage.setItem(LAST, toHash(w)); } catch { /* fine without */ } history.replaceState(null, '', '#' + toHash(w));
  const dressed = dressUp(); await Gen.start(w.seed, w.laws);
  const way = wayIn(w, from), ready = [darkroom(), dressRehearsal()], start = await way; if (from) await takeUp(from); else restAt(start.x, start.z);
  const met = (hasCompany ? dressed : Promise.resolve()).then(() => Promise.race([meetUp(toHash(w)), wait(5000)])); together = Promise.all([dressed, met]);
  if (w.mode === 'horror') { await met; if (live) { day = clockDay(); tellReach(reachStep(day)); } }
  const { x, z } = from ?? start, y = from?.y ?? groundH(x, z); Object.assign(safe, { x, y, z }); me.yaw = from?.yaw ?? start.yaw; show(); requestAnimationFrame(frame);
  // the others are waited for, but not for long: theirs is the time of day, and the sun should not jump
  travelling = true; await Promise.all([...ready, arrive(x, y + .02, z), Promise.race([met, wait(4000)])]); travelling = false; // who saved in a cave is under the ground
  together.then(() => { offerJoin(); showLine(); });
}
let journey = null;
/** Makes the world that is on the title page. */
const loadWorld = () => journey ??= begin(draft, window.goBackTo ?? savedIn(draft)); // which tests/replay.py sets
const isHere = () => !!world && toHash(draft) === toHash(world);

/** From the title page into the mist, and out of it as soon as there is ground to stand on. */
async function depart() {
  isDeparting = true; Snd.start(); lock(); $('go').disabled = true; $('title').classList.add('off'); $('title').inert = true; document.documentElement.classList.remove('going');
  $('bound').textContent = $('wname').textContent; fade(true, draft.mode === 'horror' ? '#20282b' : '#b7c8d0', .6);
  try { await loadWorld(); setOut(); if (document.hidden || !document.hasFocus()) pause(); } catch (e) { console.error(e); face('title'); $('go').textContent = 'Could not start'; }
  isDeparting = false; if (playing) $('go').disabled = false; fade(false, null, 1.2); await wait(1200); $('bound').textContent = '';
}
$('go').onclick = () => { if (world && !isHere()) goTo(draft); else if (!world) depart(); else setOut(); };
function setOut() { Snd.start(); Snd.region(moodNow.seed); resume(); }
/** A page holds one world. For another it is opened again, and goes straight there. */
const BOUND_FOR = 'endless-going', goTo = w => { try { sessionStorage.setItem(BOUND_FOR, toHash(w)); } catch { /* then one more click */ } location.hash = toHash(w); location.reload(); };
const wasGoing = () => { try { const h = sessionStorage.getItem(BOUND_FOR); sessionStorage.removeItem(BOUND_FOR); return h; } catch { return null; } };

/* Rolling a world: see what it would be like before going there. At first it is the one in the address, or else the one they last went to. */
let draft, peeks = 0; const goLabel = () => { $('go').textContent = isHere() || savedIn(draft) ? 'Continue' : 'Start'; };
async function preview() {
  const n = ++peeks, q = await Gen.peek(draft.seed, draft.laws, draft.mode); if (n !== peeks) return; $('wname').textContent = q.name;
  q.laws.forEach((v, i) => { const e = $('law' + i); e.value = round(v * 100); e.parentElement.classList.toggle('set', draft.laws[i] >= 0); });
  $(draft.mode).checked = true; $('title').dataset.mode = draft.mode; if (!$('go').disabled) goLabel(); offerJoin();
}
$('laws').innerHTML = LAWS.map(([, n], i) => `<label><b>${n}</b><input type="range" id="law${i}" min="0" max="100"></label>`).join('');
LAWS.forEach((_, i) => { $('law' + i).oninput = e => { draft = { ...draft, laws: draft.laws.map((v, k) => k === i ? e.target.value / 100 : v) }; preview(); }; });
$('new').onclick = () => { draft = { ...draft, seed: dice().seed }; preview(); }; $('mode').onchange = e => { draft = { ...draft, mode: e.target.id }; preview(); }; $('loose').onclick = () => { draft = { ...draft, laws: NONE() }; preview(); };
const lastWorld = () => { try { return fromHash(localStorage.getItem(LAST)); } catch { return null; } };
draft = fromHash(location.hash) ?? lastWorld() ?? dice(); $('go').disabled = false; const previewed = preview();
if (wasGoing() === toHash(draft)) {
  previewed.then(depart);
  for (const first of ['pointerdown', 'keydown']) addEventListener(first, () => { if (playing) Snd.hush(false); }, { once: true }); // a page nobody has touched yet may not make a sound
} else document.documentElement.classList.remove('going');
