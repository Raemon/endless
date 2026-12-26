// Every choice about how it looks, sounds and handles is a number in `Q`, and nothing else decides how much to draw. The pane in pause.js,
// the presets and Auto all go through `setTo`. What a change needs doing is done once, before the next frame is drawn.
const touch = matchMedia('(pointer:coarse)').matches, dots = window.devicePixelRatio || 1;
const pct = v => Math.round(v * 100) + '%', oneOf = (...names) => v => names[v], stepped = (v, by) => Math.round(v / by) * by;
/** This many of the page's own pixels, as a share of the screen's. */
const sharp = v => Math.max(.25, stepped(v / dots, .05));
const redraw = () => size(), KNOBS = { // name, lowest, highest, step, how it reads, what a change needs
  volume: ['Volume', 0, 1, .05, pct, () => Snd.volume(Q.volume)], turn: ['Sensitivity', .2, 3, .05, pct],
  scale: ['Resolution', .25, 2, .05, pct, redraw], aa: ['Anti-aliasing', 0, 3, 1, oneOf('Off', '2×', '4×', '8×'), redraw],
  view: ['View distance', 5, 8, 1, v => 1.5 * 2 ** (v - 5) + ' km', () => { surveyT = 0; horizon(); }], land: ['Terrain detail', .6, 2, .1, pct, () => { surveyT = 0; }],
  trees: ['Trees', .5, 2, .1, pct, () => { surveyT = 0; }], build: ['Buildings', .5, 3, .1, pct, () => { settleT = 0; }],
  grass: ['Grass', 0, 2, .05, pct, () => mow()], meadow: ['Grass distance', .5, 1.5, .05, pct, () => mow()],
  shadow: ['Shadows', 0, 3, 1, oneOf('Low', 'Medium', 'High', 'Ultra'), () => shades()], shade: ['Shadow distance', .5, 2, .1, pct, () => shades()],
  ao: ['Ambient occlusion', 0, 2, 1, oneOf('Off', 'Low', 'High'), redraw], rays: ['Light rays', 0, 2, 1, oneOf('Off', 'Low', 'High'), redraw],
  bloom: ['Bloom', 0, 2, .1, pct], haze: ['Haze', .2, 2, .1, pct], fov: ['Field of view', 45, 100, 1, v => v + '°', redraw], fps: ['Frame rate', 0, 1, 1, oneOf('Off', 'On')],
};
const GRAPHICS = Object.keys(KNOBS).slice(2, -1);
const PRESETS = {
  Low: { scale: sharp(.75), aa: 0, view: 6, land: .8, trees: .7, build: .7, grass: .4, meadow: .7, shadow: 0, shade: .8, ao: 0, rays: 0, bloom: 1 },
  Medium: { scale: sharp(1), aa: 1, view: 6, land: 1, trees: .9, build: .9, grass: .6, meadow: .9, shadow: 1, shade: 1, ao: 1, rays: 1, bloom: 1 },
  High: { scale: sharp(Math.min(dots, 1.35)), aa: 2, view: 7, land: 1, trees: 1, build: 1, grass: 1, meadow: 1, shadow: 1, shade: 1, ao: 1, rays: 1, bloom: 1 },
  Ultra: { scale: sharp(Math.max(dots, 1.25)), aa: 2, view: 8, land: 1.5, trees: 1.5, build: 2, grass: 1.5, meadow: 1.3, shadow: 3, shade: 1.3, ao: 2, rays: 2, bloom: 1 },
};
/** What Auto starts from, and what it gives up, step by step, while frames come too slowly. */
const RUNGS = [touch ? { ...PRESETS.Medium, aa: 2, grass: .25 } : PRESETS.High, { scale: Math.min(PRESETS.High.scale, sharp(1)) }, { ao: 0, shadow: 0, grass: touch ? .2 : .55 }, { scale: sharp(.75), aa: 0, rays: 0 }, { scale: sharp(.6), grass: touch ? .1 : .3, meadow: .5, trees: .7 }];
const Q = { volume: 1, turn: 1, haze: 1, fov: 58, fps: 0, auto: true, rung: 0 }, due = new Set(), KEPT = 'endless-settings';
const setTo = (k, v) => { const [, lo, hi, step, , todo] = KNOBS[k]; v = Math.min(hi, Math.max(lo, +stepped(v, step).toFixed(2))); if (Q[k] === v) return; Q[k] = v; if (todo) due.add(todo); };
const setAll = o => { for (const k in o) if (KNOBS[k] && Number.isFinite(o[k])) setTo(k, o[k]); };
const adapt = () => { if (!due.size) return; const all = [...due]; due.clear(); all.forEach(f => f()); };
const keepSettings = () => { try { localStorage.setItem(KEPT, JSON.stringify(Q)); } catch { /* fine without */ } };
const byHand = () => { Q.auto = false; Q.rung = 0; };
/** Chosen by hand. */
const choose = (k, v) => { if (GRAPHICS.includes(k)) byHand(); setTo(k, v); keepSettings(); };
const climbDown = rung => { Q.auto = true; Q.rung = Math.min(rung, RUNGS.length - 1); for (let i = 0; i <= Q.rung; i++) setAll(RUNGS[i]); keepSettings(); };
const choosePreset = name => { if (name === 'Auto') { climbDown(0); return; } byHand(); setAll(PRESETS[name]); keepSettings(); };
const presetNow = () => Q.auto ? 'Auto' : Object.keys(PRESETS).find(p => Object.entries(PRESETS[p]).every(([k, v]) => Math.abs(Q[k] - v) < .01));
setAll(RUNGS[0]);
try { const was = JSON.parse(localStorage.getItem(KEPT)) || {}; setAll(was); if (was.auto !== false) climbDown(Math.max(0, (was.rung | 0) - 1)); else byHand(); } catch { /* nothing kept */ }
due.clear(); // everything is made with these
