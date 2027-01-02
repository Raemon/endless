// The stage: what everything else stands on. The maths, the clock, the renderer and its light rig, where things are, and how they come and go.
const $ = i => document.getElementById(i), { sin, cos, abs, min, max, hypot, PI, floor, round, atan2, exp, random, sqrt, ceil } = Math;
const clamp = (x, a, b) => min(b, max(a, x)), mix = (a, b, t) => a + (b - a) * t, smooth = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const angTo = (a, b) => atan2(sin(b - a), cos(b - a)), calm = matchMedia('(prefers-reduced-motion:reduce)').matches;
document.body.classList.toggle('touch', touch);

/* ---- Time. All that happens in the walk goes by `time`, in seconds, which stands still while it is paused. Only what is about the page itself goes by the browser's clock. ---- */
let time = 0, dt = 0;
const soon = [], later = (s, f) => { soon.push({ t: time + s, f }); }, until = s => new Promise(r => later(s, r));
/** Does what has been put off until now. */
const catchUp = () => { for (let i = soon.length; i--;) if (soon[i].t <= time) soon.splice(i, 1)[0].f(); };
const timers = [];
/** For what is done now and then: call it every frame, and it says when. Made once each, never for every one of many: they are kept. `now` makes it due, and `after` puts it off for so long. */
const every = (s, first = 0) => { let t = first; timers.push(by => { t += by; }); const isDue = () => time >= t && (t = time + s, true); isDue.now = () => { t = 0; }; isDue.after = s => { t = time + s; }; return isDue; };
/** Sets the clock, and whatever waits on it along with it. */
const setTime = to => { const by = to - time; time = to; for (const one of soon) one.t += by; for (const wait of timers) wait(by); };
/** What share of the way to go this frame, to get there at so many times a second. */
const eased = k => 1 - exp(-dt * k);
/** Made the first time it is asked for. */
const once = make => { let made; return () => made ??= make(); };
/** By the browser's clock, for loading. */
const wait = ms => new Promise(r => setTimeout(r, ms));

const copy = text => navigator.clipboard ? navigator.clipboard.writeText(text).then(() => true, () => copyTheOldWay(text)) : copyTheOldWay(text);

/** For pages that are not given the clipboard. */
function copyTheOldWay(text) {
  const t = document.createElement('textarea'), had = document.activeElement;
  t.value = text;
  t.style.cssText = 'position:fixed;opacity:0;user-select:text;-webkit-user-select:text';
  document.body.append(t);
  t.select();
  const isDone = document.execCommand('copy');
  t.remove();
  had?.focus({ preventScroll: true });
  return isDone;
}

const saying = new Set();

async function copyAndSay(where, text) {
  if (saying.has(where)) return;
  saying.add(where);
  const says = where.textContent;
  where.textContent = await copy(text) ? 'Copied' : 'Could not copy';
  await wait(1500);
  where.textContent = says;
  saying.delete(where);
}

const cv = $('view'), R = new THREE.WebGLRenderer({ canvas: cv, antialias: false, powerPreference: 'high-performance' });
R.shadowMap.enabled = true; R.shadowMap.type = THREE.PCFShadowMap; R.outputColorSpace = THREE.LinearSRGBColorSpace; R.info.autoReset = false;
const scene = new THREE.Scene(), cam = new THREE.PerspectiveCamera(60, 1, .07, 9000);
cam.rotation.order = 'YXZ'; scene.add(cam);
const span = [0, 0, 0], lamps = span.map((_, i) => { const l = new THREE.DirectionalLight(0xffffff, 1); l.castShadow = true; l.shadow.autoUpdate = false; Object.assign(l.shadow.camera, { near: 1, far: i === 2 ? 3000 : 900 }); scene.add(l, l.target); return l; });
function shades() {
  const n = min([1024, 2048, 4096, 4096][Q.shadow], R.capabilities.maxTextureSize); U.uTexel.value = 1 / n; U.uSoft.value = Q.shadow > 2 ? 2 : 1;
  lamps.forEach((l, i) => { const r = span[i] = [26, 105, 620][i] * Q.shade, s = l.shadow; Object.assign(s.camera, { left: -r, right: r, top: r, bottom: -r }).updateProjectionMatrix(); if (s.mapSize.x !== n) { s.mapSize.set(n, n); s.map?.dispose(); s.map = null; } l.due = s.needsUpdate = true; });
}
shades();
/* Which of the three shadow maps a thing is drawn into. Unless told, all of them; the widest shows nothing smaller than a tree. */
const SEEN = 32, castsIn = (o, ...maps) => { o.layers.mask = maps.reduce((m, i) => m | 2 << i, SEEN); return o; }; cam.layers.mask = 1 | SEEN;
{ const draw = R.shadowMap.render; R.shadowMap.render = (lights, sc, c) => { const was = c.layers.mask; for (const l of lights) if (l.shadow.needsUpdate) { c.layers.mask = 1 | 2 << lamps.indexOf(l); draw.call(R.shadowMap, [l], sc, c); } c.layers.mask = was; }; }
/** For what never moves within its parent: three.js need not work out its place again every frame. */
const still = o => { o.updateMatrix(); o.matrixAutoUpdate = false; return o; };
scene.add(sky, Air.o);
const PLOTS = [[76000, 32, 0], [80000, 88, 11], [60000, 184, 34]], grass = [makeGrass(.5, .012), makeGrass(.56, .026), makeGrass(.62, .06)]; scene.add(...grass); // blades, metres across, and the hole for the ring inside
let PN = 96; // the grass's map of the ground is this many cells across, two metres each
const mow = () => { const d = Q.meadow; PLOTS.forEach(([n, L, hole], i) => grass[i].mow(round(n * Q.grass * d * d), L * d, hole * d)); PN = d > 1 ? 2 * ceil(d * 46 + 2) : 96; }; mow();
let lens = 58; // the field of view up and down, before running widens it
/** As sharp as asked for, short of what would fill a graphics card. */
const size = () => { const w = innerWidth, h = innerHeight, ratio = min(Q.scale * (devicePixelRatio || 1), sqrt((touch ? 6e6 : 17e6) / (w * h)), R.capabilities.maxTextureSize / max(w, h)); R.setPixelRatio(ratio); R.setSize(w, h, false); cam.aspect = w / h; cam.fov = lens = Q.fov + (w < h ? 16 : 0); cam.updateProjectionMatrix(); Film.size(w * ratio, h * ratio); const px = h * ratio * .5 / Math.tan(cam.fov * PI / 360); Air.u.uPx.value = px; puffMat.uniforms.px.value = px; };
addEventListener('resize', () => due.add(redraw)); size();
/** How far the eye can see: past the last squares. */
const horizon = () => { cam.far = 9000 * 2 ** max(-1, Q.view - 7); cam.updateProjectionMatrix(); }; horizon();

const org = { x: 0, z: 0 }, placed = new Set(), slid = new Matrix4();
const me = { x: 0, y: 20, z: 13, vx: 0, vy: 0, vz: 0, yaw: 0, pitch: .02, sit: 0, ride: null, water: false }, EYE = 1.7; // and how high above their feet they look from, as near as is needed for reaching
/** On which side of them a thing is heard: -1 is left, 1 is right, and what is at their feet is neither. */
const sideOf = (x, z) => ((x - me.x) * cos(me.yaw) - (z - me.z) * sin(me.yaw)) / max(4, hypot(x - me.x, z - me.z));
const put = (o, x, y, z, parent = scene) => { o.userData.a = [x, z]; o.position.set(x - org.x, y, z - org.z); placed.add(o); parent.add(o); return o; };
const shift = (o, x, z) => { o.userData.a[0] = x; o.userData.a[1] = z; o.position.x = x - org.x; o.position.z = z - org.z; };
/** Takes a thing out of the scene for good, and lets go of its shapes, but for those marked as shared: `keep` has them. */
const drop = o => { placed.delete(o); o.removeFromParent(); o.traverse(q => { if (q.geometry && !q.geometry.userData.shared) letGo(q.geometry); if (q.isInstancedMesh) q.dispose(); }); };
const shapesOf = v => v?.isBufferGeometry ? [v] : Array.isArray(v) ? v.flatMap(shapesOf) : v?.geo ? shapesOf(v.geo) : [];
/** Remembers the last `most` things `make` was asked for, by what was asked. Their shapes are shared by all who use them. One that is forgotten while still in use is sent to the card again, and goes with its last user. */
const keep = (most, make) => {
  const kept = new Map(); return (...of) => {
    const k = of.join('|'); let v = kept.get(k); if (v) kept.delete(k); else v = make(...of).then(r => { for (const g of shapesOf(r)) g.userData.shared = true; return r; }); kept.set(k, v);
    if (kept.size > most) { const [old, p] = kept.entries().next().value; kept.delete(old); p.then(r => { for (const g of shapesOf(r)) { g.userData.shared = false; letGo(g); } }); } return v; };
};
/* Going somewhere else entirely clears the stage: whoever puts things on it says with `onLeaving` how they are taken off. */
const leavings = [], onLeaving = f => { leavings.push(f); }; let departures = 0;
const leave = () => { departures++; leavings.forEach(f => f()); };
/** An answer about where they are now. If they have left by the time it comes, it never does, and the work it was for goes no further. */
const here = answer => { const was = departures; return new Promise(ok => answer.then(r => { if (was === departures) ok(r); })); };
const wrapTo = (v, n) => ((v % n) + n) % n;
/** Moves the origin of the scene. Someone who only `walked` over the line should not notice. */
function rebase(x, z, walked) {
  const wasX = org.x, wasZ = org.z; org.x = round(x / 96) * 96; org.z = round(z / 96) * 96; const dx = wasX - org.x, dz = wasZ - org.z;
  for (const o of placed) { o.position.set(o.userData.a[0] - org.x, o.position.y, o.userData.a[1] - org.z); if (!o.matrixAutoUpdate) o.updateMatrix(); }
  U.uOrg.value.set(wrapTo(org.x, 3072 * 44), wrapTo(org.z, 3072 * 44)); patchMoved(); for (const v of groves.values()) v.due = true;
  lamps.forEach(l => { if (!walked) l.due = true; l.shadow.matrix.multiply(slid.makeTranslation(-dx, 0, -dz)); }); // the shadows already drawn are still right, only somewhere else
}
/* ---- Things that are only here for now: fallen gifts, stalks, lights, animals ---- */
const temp = []; const tempAdd = (o, x, y, z, life, tick) => { put(o, x, y, z); const t = { o, x, y, z, t: 0, life, tick }; temp.push(t); return t; };
const tempKill = t => { drop(t.o); t.dead = true; t.end?.(); };
function passing() { for (const t of temp) if (!t.dead) { t.t += dt; if (t.t > t.life) tempKill(t); else t.tick(t); } for (let i = temp.length; i--;) if (temp[i].dead) temp.splice(i, 1); }
onLeaving(() => { temp.forEach(tempKill); temp.length = 0; });
