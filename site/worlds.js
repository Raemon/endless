/* ---- Beginning. A world is a seed, and any laws set by hand; both are in the address. ---- */
const { LAWS } = SHARED; // the letter of each in an address, and its name
const WORLD_MODES = { normal: '', mountain: '.u1', horror: '.n1' }; // what follows the laws in the address of each kind of world
const NONE = () => LAWS.map(() => -1), toHash = w => 'w' + w.seed + w.laws.map((v, i) => v < 0 ? '' : '.' + LAWS[i][0] + round(v * 100)).join('') + WORLD_MODES[w.mode], fromHash = h => { const m = /^#?w(\d+)((?:\.[a-z]\d+)*)$/.exec(h); if (!m) return null; const laws = NONE(), all = m[2].split('.').slice(1); for (const q of all) { const i = LAWS.findIndex(l => l[0] === q[0]); if (i >= 0) laws[i] = min(100, +q.slice(1)) / 100; } return { seed: +m[1] >>> 0, laws, mode: Object.keys(WORLD_MODES).find(k => all.includes(WORLD_MODES[k].slice(1))) || 'normal' }; };
const LAND = 2; // goes up when the land is no longer what it was: whoever saved before that is set down on it afresh
const LAST = 'endless-last', storeOf = w => 'endless-4/' + w, dice = () => ({ seed: floor(random() * 4e9), laws: NONE(), mode: 'normal' }); let world;
const save = () => { if (dying || travelling || limb.mode === 'dead') return; try { const w = toHash(world); localStorage.setItem(LAST, w); localStorage.setItem(storeOf(w), JSON.stringify({ world: w, land: LAND, ...safe, day, bag, rest, opened: [...opened], yaw: me.yaw, job: job && { ...job, met: false } })); } catch { /* fine without */ } };
const asked = fromHash(location.hash), saved = (() => { try { const w = asked ? toHash(asked) : localStorage.getItem(LAST), s = JSON.parse(localStorage.getItem(storeOf(w))); return s && Number.isFinite(s.x) && Number.isFinite(s.z) && fromHash(s.world) ? s : null; } catch { return null; } })();
/** Puts the climber's body together. */
async function getDressed() {
  const face = await carved; if (face) Climb.takeFace(face); body.figure.wear('ember'); body.body.traverse(o => { if (o.isMesh) { o.material = Array.isArray(o.material) ? o.material.map(dress) : dress(o.material); o.frustumCulled = false; skins.push(o); } });
}
async function begin(w, from) {
  world = w; $('go').disabled = true; await Gen.start(w.seed, w.laws); const developed = darkroom(), dressed = getDressed(), coast = w.mode === 'horror' && await haunt(from?.day ?? day), start = coast || w.mode === 'mountain' && await raiseMountain(), curtain = dressed.then(() => rehearse(developed)).then(() => requestAnimationFrame(frame)); 
  if (from && from.land !== LAND) { delete from.y; for (const p of [from, from.rest]) { const { x, z } = await Gen.ask('landing', p.x, p.z, 60); Object.assign(p, { x, z }); } }
  if (from) { day = from.day; job = from.job || null; Object.assign(bag, from.bag); restAt(from.rest.x, from.rest.z); from.opened.forEach(k => opened.add(k)); } let x = from?.x, z = from?.z; if (!from && start) { x = start.x; z = start.z; restAt(x, z); } else if (!from) { const q = (await Gen.ask('site', 0, 0)).json; x = q.x; z = q.z + 8.5; restAt(x, z); }
  await Promise.all([developed, hasCompany && dressed.then(() => Promise.race([meetUp(toHash(w)), wait(5000)]))]); // others' bodies are put as one's own is made: it must be there first
  if (coast && live) { day = clockDay(); tellReach(reachStep(day)); }
  Object.assign(safe, { x, y: from?.y ?? groundH(x, z), z }); me.yaw = from?.yaw ?? (start ? start.yaw : 0); show(); await arrive(x, (from?.y ?? groundH(x, z)) + .02, z); await curtain; // who saved in a cave is under the ground
  $('go').disabled = false; goLabel(); offerJoin(); showLine();
}
$('go').onclick = () => { if (toHash(draft) !== toHash(world)) { goTo(draft); return; } setOut(); };
function setOut() { Snd.start(); Snd.region(moodNow.seed); walked = true; resume(); }
const goTo = w => { location.hash = toHash(w); location.reload(); };
/* Rolling a world: see what it would be like before going there. */
let draft, peeks = 0, walked = !!saved; const goLabel = () => { $('go').textContent = toHash(draft) !== toHash(world) ? 'Go' : walked ? 'Continue' : 'Start'; };
async function preview() {
  const n = ++peeks, q = await Gen.peek(draft.seed, draft.laws, draft.mode); if (n !== peeks) return; $('wname').textContent = q.name;
  q.laws.forEach((v, i) => { const e = $('law' + i); e.value = round(v * 100); e.parentElement.classList.toggle('set', draft.laws[i] >= 0); });
  $(draft.mode).checked = true; $('title').dataset.mode = draft.mode; if (!$('go').disabled) goLabel(); offerJoin();
}
$('laws').innerHTML = LAWS.map(([, n], i) => `<label><b>${n}</b><input type="range" id="law${i}" min="0" max="100"></label>`).join('');
LAWS.forEach((_, i) => { $('law' + i).oninput = e => { draft = { ...draft, laws: draft.laws.map((v, k) => k === i ? e.target.value / 100 : v) }; preview(); }; });
$('new').onclick = () => { draft = { ...draft, seed: dice().seed }; preview(); }; $('mode').onchange = e => { draft = { ...draft, mode: e.target.id }; preview(); }; $('loose').onclick = () => { draft = { ...draft, laws: NONE() }; preview(); };
draft = saved ? fromHash(saved.world) : asked || dice(); if (!asked) history.replaceState(null, '', '#' + toHash(draft)); preview();
begin(draft, saved).catch(e => { $('go').textContent = 'Could not start'; console.error(e); });

