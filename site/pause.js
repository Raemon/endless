// Stopping, and the pane that shows when it has.
let pausedAt = 0;
/** Which page is up: the title, the pane, or neither, which is the walk itself. */
function face(which) {
  for (const id of ['title', 'pane']) { $(id).classList.toggle('off', id !== which); $(id).inert = id !== which; } $('hud').classList.toggle('on', !which);
  playing = !which; paused = which === 'pane'; document.body.classList.toggle('walking', playing); frames = slow = 0; Snd.hush(!!which); comeOrGo(); showMoment();
}
function pause() { if (!playing) return; noteHeld(); release(); save(); leaveWord(); face('pane'); pausedAt = awake = performance.now(); awake += 1500; if (locked) { locked = false; document.exitPointerLock(); } refreshPane(); $('resume').focus({ preventScroll: true, focusVisible: false }); }
function resume() { if (playing) return; face(null); cv.focus(); lock(); }
$('resume').onclick = resume; $('leave').onclick = () => { face('title'); goLabel(); $('go').focus({ preventScroll: true }); }; $('pp').addEventListener('click', pause);
// a browser that takes the lock away for Escape may or may not pass the key on as well: it must not close what it has just opened
addEventListener('keydown', e => { if (e.code !== 'Escape' || e.repeat) return; if (playing) pause(); else if (paused && performance.now() - pausedAt > 300) resume(); });
addEventListener('blur', () => pause()); document.addEventListener('visibilitychange', () => { if (document.hidden) pause(); });

/* ---- The pane: a row for each of `KNOBS`, and a button for each preset ---- */
const row = k => { const [name, lo, hi, step] = KNOBS[k]; return `<label for="k-${k}"><span>${name}</span><input type="range" id="k-${k}" min="${lo}" max="${hi}" step="${step}"><output id="v-${k}"></output></label>`; };
$('basics').innerHTML = row('volume') + row('turn'); $('knobs').innerHTML = [...GRAPHICS, 'fps'].map(row).join('');
$('presets').innerHTML = ['Auto', ...Object.keys(PRESETS)].map(p => `<button class="alt" data-p="${p}">${p}</button>`).join('');
/** Shows what `Q` says, whoever changed it. */
function refreshPane() {
  for (const k in KNOBS) { const e = $('k-' + k), t = KNOBS[k][4](Q[k]); e.value = Q[k]; e.style.setProperty('--at', (Q[k] - KNOBS[k][1]) / (KNOBS[k][2] - KNOBS[k][1])); e.setAttribute('aria-valuetext', t); $('v-' + k).textContent = t; }
  const now = presetNow(); for (const b of $('presets').children) b.setAttribute('aria-pressed', b.dataset.p === now); $('meter').hidden = !Q.fps;
}
const changed = () => { awake = performance.now() + 1500; refreshPane(); };
$('pane').addEventListener('input', e => { choose(e.target.id.slice(2), +e.target.value); changed(); });
$('presets').onclick = e => { const p = e.target.dataset.p; if (p) { choosePreset(p); changed(); } };

let meterT = 0, meterN = 0;
function meter(raw) { if (!Q.fps) return; meterT += raw; meterN++; if (meterT < .5) return; $('meter').textContent = `${round(meterN / meterT)} fps  ${(meterT / meterN * 1000).toFixed(1)} ms  ${cv.width}×${cv.height}`; meterT = meterN = 0; }
refreshPane();
