/* ---- Beginning. A world is a seed, and any laws set by hand; both are in the address. ---- */
const LAWS = [['r', 'Relief', 'flat', 'towering'], ['c', 'Cliffs', 'smooth hills', 'all rock'], ['h', 'Warmth', 'cold', 'hot'], ['m', 'Rain', 'dry', 'wet'], ['s', 'Sea', 'drawn back', 'come in'], ['p', 'People', 'few', 'many'], ['a', 'Age', 'young', 'ancient'], ['x', 'Strangeness', 'plain', 'unearthly']];
const NONE = () => Array(8).fill(-1), toHash = w => 'w' + w.seed + w.laws.map((v, i) => v < 0 ? '' : '.' + LAWS[i][0] + round(v * 100)).join(''), fromHash = h => { const m = /^#?w(\d+)((?:\.[a-z]\d+)*)$/.exec(h); if (!m) return null; const laws = NONE(); for (const q of m[2].split('.').slice(1)) { const i = LAWS.findIndex(l => l[0] === q[0]); if (i >= 0) laws[i] = min(100, +q.slice(1)) / 100; } return { seed: +m[1] >>> 0, laws }; };
const LAST = 'endless-last', storeOf = w => 'endless-4/' + w, dice = () => ({ seed: floor(random() * 4e9), laws: NONE() }); let world;
const save = () => { try { const w = toHash(world); localStorage.setItem(LAST, w); localStorage.setItem(storeOf(w), JSON.stringify({ world: w, ...safe, day, bag, rest, opened: [...opened].slice(-400), taught: [...taught], yaw: me.yaw, job: job && { ...job, met: false } })); } catch { /* fine without */ } };
const asked = fromHash(location.hash), saved = (() => { try { const w = asked ? toHash(asked) : localStorage.getItem(LAST), s = JSON.parse(localStorage.getItem(storeOf(w))); return s && Number.isFinite(s.x) && Number.isFinite(s.z) && fromHash(s.world) ? s : null; } catch { return null; } })();
async function begin(w, from) {
  world = w; $('go').disabled = true; await Gen.start(w.seed, w.laws); body.figure.wear('ember'); body.body.traverse(o => { if (o.isMesh) { o.material = Array.isArray(o.material) ? o.material.map(dress) : dress(o.material); o.frustumCulled = false; skins.push(o); } }); await darkroom();
  if (from) { day = from.day; job = from.job || null; Object.assign(bag, from.bag); Object.assign(rest, from.rest); from.opened.forEach(k => opened.add(k)); from.taught.forEach(k => taught.add(k)); } let x = from?.x, z = from?.z; if (!from) { const q = (await Gen.ask('site', 0, 0)).json; x = q.x; z = q.z + 8.5; Object.assign(rest, { x, z, name: q.name }); }
  Object.assign(safe, { x, y: from?.y ?? groundH(x, z), z }); place(x, max(groundH(x, z), from?.y ?? -999) + .02, z); me.yaw = from?.yaw ?? 0; rebase(x, z); readMood(true); labels(); show(); requestAnimationFrame(frame); await ready(); for (let i = 0; i < 80 && [...sites.values()].some(s => s.wait && hypot(s.x - x, s.z - z) < 160); i++) { siteT = 0; siteStream(); await wait(25); } settle(true);
  $('go').disabled = false; $('go').textContent = from ? 'Keep walking' : 'Start walking';
}
$('go').onclick = () => { if (toHash(draft) !== toHash(world)) { goTo(draft); return; } playing = true; Snd.start(); Snd.region(moodNow.seed); $('title').classList.add('off'); $('title').inert = true; $('hud').classList.add('on'); cv.focus(); lock(); title(moodNow.name); };
const goTo = w => { location.hash = toHash(w); location.reload(); };
/* Rolling a world: see what it would be like before going there. */
let draft, peeks = 0;
async function preview() {
  const n = ++peeks, q = await Gen.peek(draft.seed, draft.laws); if (n !== peeks) return; $('wname').textContent = q.name; $('wsay').textContent = q.say;
  q.laws.forEach((v, i) => { const e = $('law' + i); e.value = round(v * 100); e.parentElement.classList.toggle('set', draft.laws[i] >= 0); });
  if (world && !$('go').disabled) $('go').textContent = toHash(draft) !== toHash(world) ? 'Go there' : saved ? 'Keep walking' : 'Start walking';
}
$('laws').innerHTML = LAWS.map(([, n, a, b], i) => `<label><b>${n}</b><input type="range" id="law${i}" min="0" max="100" aria-label="${n}, from ${a} to ${b}"></label>`).join('');
LAWS.forEach((_, i) => { $('law' + i).oninput = e => { draft = { seed: draft.seed, laws: draft.laws.map((v, k) => k === i ? e.target.value / 100 : v) }; preview(); }; });
$('new').onclick = () => { draft = { seed: dice().seed, laws: draft.laws }; preview(); }; $('loose').onclick = () => { draft = { seed: draft.seed, laws: NONE() }; preview(); };
draft = saved ? fromHash(saved.world) : asked || dice(); if (!asked) history.replaceState(null, '', '#' + toHash(draft)); preview();
begin(draft, saved).catch(e => { $('go').textContent = 'This browser could not start the walk'; console.error(e); });

